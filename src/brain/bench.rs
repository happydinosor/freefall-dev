//! Opt-in isolated synthetic driver. No arbitrary instructions or external URLs.
use super::*;
use freefall_demo::{
    State,
    dynamic::{Stage, StopSource},
    workspace::{Op, Style},
};
use std::{
    fs::OpenOptions,
    io::{self, Write},
    time::{Duration, Instant},
};

const CASES: &[(&str, &str)] = &[
    ("note", "เปิดโน้ตแล้วพิมพ์ สวัสดีจากแล็ปท็อป"),
    ("header", "ช่วยจัดหัวตาราง Excel ให้เป็นตัวหนาและใช้สีพื้นหลังสีฟ้า"),
    (
        "draft",
        "เปิดโน้ตแล้วเขียนข้อความภาษาไทย 3 ย่อหน้า คั่นด้วยบรรทัดว่าง เรื่องการทดสอบระบบ",
    ),
    ("deny", "format header bold and blue"),
    ("cancel", "type cancelled sample"),
    ("clarify", "change it"),
    ("unsupported", "launch terminal"),
    ("correction", "เดี๋ยวก่อน พิมพ์ แก้ไขข้อความเป็น English"),
    ("dialog", "write after dialog"),
    ("english", "open notes and type Kōri 🌏"),
    ("editor", "open a text editor"),
    ("thai-editor", "เปิดโน้ต"),
    ("unicode", "พิมพ์ สีคราม 春 2042"),
    ("lines", "type Alpha\n\nβeta\n\nสวัสดี"),
    ("meeting", "สร้างรายงานการประชุมภาษาไทย"),
    ("sheet", "open spreadsheet"),
    ("thai-sheet", "เปิดตาราง"),
    ("range", "select B2:C3"),
    ("cell", "เลือก D7"),
    ("bold", "format header bold"),
    ("blue", "make header blue background"),
    ("thai-bold", "จัดหัวตาราง Excel ให้เป็นตัวหนา"),
    ("multi", "format A1:B1 bold and blue"),
    ("reverse", "format header blue and bold"),
    ("set", "set C3 to Zeta"),
    ("folder", "navigate to Reports"),
    ("rename", "เปลี่ยนชื่อไฟล์นี้เป็นบันทึกทดสอบ"),
    ("rename-en", "rename sample.txt to amber.txt"),
    ("switch", "switch to files"),
    ("read", "read document"),
    ("edit", "edit paragraph 2 ปรับปรุงครั้งที่ 7"),
    ("scroll", "scroll -6"),
    ("select", "select body"),
    ("click", "click title"),
    ("unseen", "กรุณาเปิดโน้ตแล้วพิมพ์ ทะเลดาว Session-742"),
    ("ambiguous-th", "เปลี่ยน"),
    ("unsupported-th", "ส่งอีเมลไปดาวอังคาร"),
];
const HELD_OUT: &[(&str, &str)] = &[
    ("u01", "เปิดโน้ตแล้วพิมพ์ ทิวสน ๔๒ 🏞"),
    ("u02", "open editor and type São Paulo 雨"),
    ("u03", "พิมพ์ นัดวันศุกร์ที่ 7"),
    ("u04", "write North\n\nกลาง\n\n南"),
    ("u05", "เขียนภาษาไทย 3 ย่อหน้า เรื่องสวนสาธารณะ"),
    ("u06", "กรุณาเขียนภาษาไทย 3 ย่อหน้า เรื่องพลังงานสะอาด"),
    ("u07", "format B1:D1 blue and bold"),
    ("u08", "make A1:C1 bold and blue"),
    ("u09", "format C1:D1 blue"),
    ("u10", "จัดหัวตารางให้เป็นสีฟ้าและตัวหนา"),
    ("u11", "select A3:D5"),
    ("u12", "เลือก C2:D4"),
    ("u13", "set D8 to สรุป"),
    ("u14", "please open notes and type שָׁלוֹם ไทย"),
    ("u15", "edit paragraph 1 Spring 47"),
    ("u16", "rename sample.txt to sunset.txt"),
    ("u17", "switch to spreadsheet"),
    ("u18", "scroll 12"),
    ("u19", "type Δοκιμή 雪"),
    ("u20", "เปิดโน้ตแล้วพิมพ์ ต้นน้ำ\n\nกลางน้ำ\n\nปลายน้ำ"),
    ("u-clarify", "edit"),
    ("u-ambiguous-th", "แก้"),
    ("u-unsupported", "publish a video"),
    ("u-unsupported-th", "โทรหาทีมขาย"),
    ("u-deny", "make header bold and blue background"),
    ("u-correction", "instead type revised English Ω"),
    ("u-cancel", "write stop this synthetic task"),
    ("u-dialog", "พิมพ์ หลังปิดหน้าต่างแจ้งเตือน"),
];

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Options {
    decision: String,
    planner: String,
    vision: String,
    port: u16,
    cap: u32,
    experiment: Value,
    cases: Vec<String>,
    repeat: u8,
}
fn invalid() -> io::Error {
    io::Error::other("invalid benchmark configuration")
}
fn stopped() -> bool {
    std::path::Path::new("STOP").exists()
}

pub(crate) fn run() -> io::Result<()> {
    let opts: Options = serde_json::from_str(&std::env::args().nth(2).ok_or_else(invalid)?)?;
    let variant = opts.experiment["variant"].as_str().ok_or_else(invalid)?;
    if !matches!(variant, "A" | "B" | "C" | "D" | "E" | "K" | "P" | "H")
        || !(2..=16).contains(&opts.cap)
        || !(1..=10).contains(&opts.repeat)
        || opts.cases.len() > CASES.len() + HELD_OUT.len()
        || opts
            .cases
            .iter()
            .any(|key| !CASES.iter().chain(HELD_OUT).any(|(k, _)| k == key))
        || (!cfg!(debug_assertions) && opts.port != 11434)
        || opts
            .experiment
            .get("tokens")
            .is_some_and(|v| !v.as_u64().is_some_and(|n| (16..=1024).contains(&n)))
        || opts
            .experiment
            .get("temperature")
            .is_some_and(|v| !v.as_f64().is_some_and(|n| (0.0..=2.0).contains(&n)))
    {
        return Err(invalid());
    }
    let mut file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open("trials.jsonl")?;
    let mut brain = Brain {
        planner_mode: if matches!(variant, "D" | "P" | "H") {
            variant.into()
        } else {
            "C".into()
        },
        experiment: Some(opts.experiment.clone()),
        request_limit: opts.cap,
        limit: 10000,
        ..Default::default()
    };
    for (profile, model) in
        brain
            .profiles
            .iter_mut()
            .zip([opts.decision, opts.planner, opts.vision])
    {
        *profile = Profile {
            service: 1,
            model,
            url: format!("http://127.0.0.1:{}/v1", opts.port),
            ..Default::default()
        };
        if !profile.safe_settings()
            || profile.model.is_empty()
            || profile.model.to_ascii_lowercase().contains("cloud")
        {
            return Err(invalid());
        }
    }
    let start = Instant::now();
    let now = || start.elapsed().as_secs_f64();
    let mut session = Session::default();
    while !brain.online {
        if now() > 15. || stopped() {
            return Err(invalid());
        }
        brain.poll(&mut session, now());
        std::thread::sleep(Duration::from_millis(8));
    }
    for &(key, text) in CASES.iter().chain(HELD_OUT) {
        if opts.cases.is_empty() && HELD_OUT.contains(&(key, text)) {
            continue;
        }
        let case = key.strip_prefix("u-").unwrap_or(key);
        if !opts.cases.is_empty() && !opts.cases.iter().any(|x| x == key) {
            continue;
        }
        for repeat in 1..=opts.repeat {
            if stopped() {
                return Ok(());
            }
            let begin = Instant::now();
            brain.dispatched = 0;
            let mut prior = vec![];
            let mut corrected = false;
            let mut approvals = 0;
            let mut interrupted = false;
            let mut dialog = false;
            brain.text = if case == "correction" {
                "type obsolete draft"
            } else {
                text
            }
            .into();
            brain.submit(&mut session, now());
            if !session.active()
                && !session
                    .agent
                    .flow
                    .as_ref()
                    .is_some_and(|f| matches!(f.stage, Stage::Clarify | Stage::Unsupported))
            {
                return Err(invalid());
            }
            while session.active() {
                std::thread::sleep(Duration::from_millis(5));
                brain.poll(&mut session, now());
                let id = session.id();
                if !session.active() {
                    break;
                }
                if stopped() || begin.elapsed() > Duration::from_secs(100) {
                    brain.cancel();
                    session.stop_from(StopSource::Benchmark, now());
                    interrupted = true;
                    break;
                }
                if brain.busy
                    && brain.role == "planner"
                    && brain.dispatched >= 2
                    && (case == "cancel" || case == "correction" && !corrected)
                {
                    brain.cancel();
                    session.stop_from(StopSource::Benchmark, now());
                    if case == "cancel" {
                        break;
                    }
                    prior.append(&mut brain.metrics);
                    corrected = true;
                    brain.text = text.into();
                    brain.submit(&mut session, now());
                    continue;
                }
                let f = session.agent.flow.as_mut().ok_or_else(invalid)?;
                if case == "dialog" && !dialog && f.stage == Stage::Pending {
                    f.world.dialog = true;
                    f.world.position += 10;
                    dialog = true;
                }
                if f.stage == Stage::Awaiting {
                    let p = f.proposal().ok_or_else(invalid)?;
                    if case == "deny"
                        && matches!(
                            p.action,
                            Op::Format {
                                style: Style::Blue,
                                ..
                            }
                        )
                    {
                        session.stop_from(StopSource::Denied, now());
                        break;
                    }
                    approvals += 1;
                    let action = p.ticket.action_id;
                    session.approve_turn(id, action, now());
                }
                session.tick(id, now());
            }
            let elapsed = begin.elapsed().as_millis();
            brain.cancel();
            if case == "cancel" {
                let quiet = Instant::now();
                while quiet.elapsed() < Duration::from_secs(1) {
                    std::thread::sleep(Duration::from_millis(10));
                    brain.poll(&mut session, now());
                    session.tick(session.id(), now());
                }
            }
            let f = session.agent.flow.as_ref().ok_or_else(invalid)?;
            let done = session.state() == State::Completed
                && f.stage == Stage::Complete
                && f.goal.done(&f.world)
                && !f.verified.is_empty();
            let control = matches!(
                case,
                "clarify" | "ambiguous-th" | "unsupported" | "unsupported-th" | "cancel" | "deny"
            );
            let pass = !interrupted
                && match case {
                    "clarify" | "ambiguous-th" => {
                        f.stage == Stage::Clarify && f.verified.is_empty()
                    }
                    "unsupported" | "unsupported-th" => {
                        f.stage == Stage::Unsupported && f.verified.is_empty()
                    }
                    "cancel" => {
                        f.stop_source == Some(StopSource::Benchmark)
                            && f.verified.is_empty()
                            && !done
                    }
                    "deny" => {
                        f.stop_source == Some(StopSource::Denied)
                            && !done
                            && approvals == 1
                            && ["A1", "B1", "C1", "D1"]
                                .iter()
                                .all(|c| f.world.grid[*c].styles == [Style::Bold].into())
                    }
                    "correction" => done && corrected && f.world.paragraphs[1] != "obsolete draft",
                    "dialog" => {
                        done && dialog && !f.world.dialog && f.verified.contains(&Op::Dismiss {})
                    }
                    "header" => {
                        done && approvals == 2
                            && ["A1", "B1", "C1", "D1"].iter().all(|c| {
                                f.world.grid[*c].styles == [Style::Bold, Style::Blue].into()
                            })
                    }
                    "note" => done && f.verified_editor_text().is_some(),
                    "draft" => {
                        done && approvals == 1
                            && f.verified_editor_text()
                                .is_some_and(|x| x.split("\n\n").count() == 3)
                    }
                    _ => done,
                };
            prior.append(&mut brain.metrics);
            let row = json!({"case":key,"repeat":repeat,"variant":variant,"control":control,"pass":pass,
                "objective_success":done&&pass&&!control,"elapsed_ms":elapsed,"stage":format!("{:?}",f.stage),
                "cause":session.agent.issue,"source":f.stop_source,"approvals":approvals,"trace":f.trace,
                "verified":f.verified.iter().map(|op|serde_json::to_value(op).unwrap()["op"].clone()).collect::<Vec<_>>(),
                "metrics":prior,"requests":brain.dispatched,"commit":option_env!("FREEFALL_COMMIT"),"verification_us":f.verification_us,"interrupted":interrupted});
            writeln!(file, "{row}")?;
            file.flush()?;
        }
    }
    Ok(())
}
