use crate::brain::Brain;
use Scenario::*;
use eframe::egui::*;
use freefall_demo::{
    Session,
    desktop::Profile,
    realtime::{Event, Phase, Scenario},
};

const CASES: [(Scenario, &str, &str); 16] = [
    (Voice, "Voice · editor and greeting", "เสียง · เปิดโน้ตและพิมพ์"),
    (Mixed, "Thai + English", "ไทย + อังกฤษ"),
    (Documents, "Navigate to Documents", "เปิดเอกสาร"),
    (Interrupt, "Interrupt planning", "ขัดจังหวะวางแผน"),
    (Correction, "Correct before action", "แก้ก่อนทำงาน"),
    (Changed, "Window moved", "หน้าต่างย้าย"),
    (Stale, "Expired observation", "ข้อมูลหมดอายุ"),
    (Sensitive, "Review draft", "ตรวจร่าง"),
    (Denied, "Permission denied", "ไม่อนุญาต"),
    (Timeout, "Timeout and recover", "หมดเวลาและกู้คืน"),
    (Budget, "Request limit", "จำกัดคำขอ"),
    (Emergency, "Emergency during input", "หยุดขณะรับข้อมูล"),
    (Injection, "Untrusted screen text", "ข้อความแฝงบนจอ"),
    (Replacement, "Replace pending task", "แทนงานที่รออยู่"),
    (Dialog, "Unexpected dialog", "หน้าต่างแทรก"),
    (Uncertain, "Lost verification", "ตรวจผลไม่ได้"),
];
pub fn label(p: Phase, th: bool) -> &'static str {
    let pair = match p {
        Phase::Idle => ("Idle", "ว่าง"),
        Phase::Listening => ("Listening", "ฟัง"),
        Phase::Understanding => ("Understanding", "ทำความเข้าใจ"),
        Phase::Observing => ("Observing", "สังเกต"),
        Phase::Planning => ("Planning", "วางแผน"),
        Phase::Awaiting => ("Awaiting confirmation", "รอยืนยัน"),
        Phase::Simulating => ("Simulating action", "จำลองคำสั่ง"),
        Phase::Verifying => ("Verifying", "ตรวจผล"),
        Phase::Replanning => ("Replanning", "ปรับแผน"),
        Phase::Paused => ("Paused", "พัก"),
        Phase::Recovering => ("Recovering", "กู้คืน"),
        Phase::Completed => ("Completed", "สำเร็จ"),
        Phase::Cancelled => ("Cancelled", "ยกเลิก"),
        Phase::Emergency => ("Emergency stopped", "หยุดฉุกเฉิน"),
        Phase::Error => ("Stopped on error", "หยุดเมื่อพบข้อผิดพลาด"),
    };
    if th { pair.1 } else { pair.0 }
}
pub fn panel(
    ui: &mut Ui,
    s: &mut Session,
    b: &mut Brain,
    now: f64,
    th: bool,
    selected: &mut usize,
) {
    let l = |a, b| if th { b } else { a };
    ui.horizontal_wrapped(|ui| {
        let (_, en, thai) = CASES[*selected];
        ComboBox::from_id_salt("realtime")
            .width(250.)
            .selected_text(l(en, thai))
            .show_ui(ui, |ui| {
                for (i, (_, e, h)) in CASES.iter().enumerate() {
                    ui.selectable_value(selected, i, l(*e, *h));
                }
            });
        if ui
            .add_enabled(
                !s.active() && !b.busy && s.policy.profile == Profile::Simulation,
                Button::new(l("Run offline", "เริ่มจำลอง")),
            )
            .clicked()
        {
            s.scenario(CASES[*selected].0, now)
        }
        ui.strong(l("Simulation only", "จำลองเท่านั้น"));
    });
    ui.small(l(
        "For model runs, send reviewed input from AI task. Voice and screen stay opt-in.",
        "ส่งงานจากหน้างาน AI เมื่อต้องการใช้โมเดล เสียงและภาพต้องอนุญาต",
    ));
    let a = &s.agent;
    let (depth, peak, delay, merged) = a.stats();
    ui.separator();
    ui.horizontal_wrapped(|ui| {
        ui.heading(label(a.phase, th));
        if !a.objective.is_empty() {
            ui.label(a.objective.chars().take(100).collect::<String>());
        }
        if let Some(issue) = a.issue {
            ui.label(format!(
                "{} · {issue}",
                l("Review before retry", "ตรวจสอบก่อนลองใหม่")
            ));
        }
    });
    if let Some(p) = s.engine.pending() {
        ui.label(format!(
            "{} #{} · {:?} · {:?}",
            l("Preview", "ตัวอย่าง"),
            p.id,
            p.kind,
            p.risk
        ));
    }
    if let Some(p) = a.tentative {
        ui.label(format!("{} · {p:?}", l("Speculative only", "คาดการณ์เท่านั้น")));
    }
    if a.fixture.is_some() {
        ui.label(l(
            "Local fixture · simulated requests · no provider",
            "จำลองในเครื่อง ไม่มีการส่งออก",
        ));
    } else {
        ui.label(format!(
            "{}  {}",
            l("Decision / planner / vision", "ตัดสินใจ / วางแผน / ภาพ"),
            b.routes()
        ));
        let metrics = b.measured();
        ui.label(if metrics.is_empty() {
            l("Latency unknown", "ไม่ทราบเวลา").to_owned()
        } else {
            metrics
        });
    }
    ui.horizontal_wrapped(|ui| {
        for (name, n) in [
            (l("Requests", "คำขอ"), a.requests as usize),
            (l("Views", "ภาพ"), a.observations.len()),
            (l("Verified", "ตรวจแล้ว"), s.finished.len()),
            (l("Corrections", "แก้ไข"), a.corrections as usize),
            (l("Retries", "ลองใหม่"), a.retries as usize),
        ] {
            ui.label(format!("{name}  {n}"));
        }
    });
    ui.monospace(format!(
        "{} {depth}/32   {} {peak}   {} {merged}   {} {delay} ms",
        l("Queue", "คิว"),
        l("Peak", "สูงสุด"),
        l("Merged", "รวม"),
        l("Last queue delay", "เวลารอล่าสุด")
    ));
    if let Some(outcome) = s.finished.last() {
        let (en, thai) = crate::effect(*outcome);
        ui.horizontal_wrapped(|ui| {
            ui.strong(l("Verified result", "ผลที่ตรวจแล้ว"));
            ui.label(l(en, thai));
            if b.online && b.voice.can_speak() && ui.button(l("Read result", "อ่านผล")).clicked()
            {
                b.voice.speak_result(&b.link.tx, l(en, thai));
            }
        });
    }
    ui.separator();
    ui.strong(l("Session timeline · latest first", "เหตุการณ์ล่าสุด"));
    for e in a.timeline.iter().rev().take(12) {
        let name = match e.event {
            Event::Proposal(_) => l("Proposal", "ข้อเสนอ"),
            Event::Verification(_) => l("Verification", "ตรวจผล"),
            Event::Execution(_) => l("Simulation", "จำลอง"),
            Event::Observe => l("Observe again", "สังเกตใหม่"),
            Event::Decision(_) => l("Check intent and focus", "ตรวจเจตนาและโฟกัส"),
            Event::Request => l("Model request", "คำขอโมเดล"),
            Event::Confirm(_) => l("Approval needed", "ต้องยืนยัน"),
            Event::Partial(_) => l("Tentative", "คาดการณ์"),
            Event::Final(_) => l("Final", "ข้อความสุดท้าย"),
            Event::Audio => l("Audio activity", "เสียงเข้า"),
            Event::Vision(_) => l("Reviewed image", "ภาพที่ตรวจแล้ว"),
            Event::Screen(_) => l("Screen changed", "ภาพเปลี่ยน"),
            Event::Ui(_) => l("UI observation", "ข้อมูลหน้าต่าง"),
            Event::ModelStage => l("Planner selected", "เลือกตัววางแผน"),
            Event::Interrupt => l("Interrupted", "ขัดจังหวะ"),
            Event::Cancel => l("Cancelled", "ยกเลิก"),
            Event::Correction => l("Correction received", "ได้รับคำแก้ไข"),
            Event::ProviderError => l("Provider error", "บริการขัดข้อง"),
            Event::Emergency | Event::Shutdown => l("Emergency stop", "หยุดฉุกเฉิน"),
            Event::SpeechOutput => l("Speech output", "อ่านออกเสียง"),
        };
        ui.horizontal_wrapped(|ui| {
            ui.monospace(format!("{:07} ms  #{:02}", e.at, e.correlation));
            ui.label(name);
            match e.event {
                Event::Proposal(p) | Event::Final(Some(p)) | Event::Partial(Some(p)) => {
                    let (a, b) = crate::effect(p);
                    ui.weak(l(a, b));
                }
                Event::Verification(freefall_demo::desktop::Status::Verified) => {
                    ui.strong(l("Passed", "ผ่าน"));
                }
                Event::Verification(r) => {
                    ui.colored_label(Color32::LIGHT_RED, format!("{r:?}"));
                }
                Event::Execution(id)
                | Event::Confirm(id)
                | Event::Vision(id)
                | Event::Screen(id)
                | Event::Ui(id) => {
                    ui.monospace(format!("#{id}"));
                }
                _ => {}
            }
        });
    }
}
