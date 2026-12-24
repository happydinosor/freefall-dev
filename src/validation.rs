//! Guided evidence only. This module cannot start capture, inference or execution.
use super::*;
use serde_json::{Value, json};
use std::time::Instant;

struct Step {
    name: Pair,
    probe: &'static str,
    page: usize,
    how: Pair,
    expect: Pair,
    fix: Pair,
}
macro_rules! step {
    ($name:literal,$th:literal,$probe:literal,$page:literal,$how:literal,$do:literal,$expect:literal,$ok:literal,$fix:literal,$retry:literal) => {
        Step {
            name: ($name, $th),
            probe: $probe,
            page: $page,
            how: ($how, $do),
            expect: ($expect, $ok),
            fix: ($fix, $retry),
        }
    };
}
const STEPS: &[Step] = &[
    step!(
        "Application runtime",
        "การทำงานของแอป",
        "",
        0,
        "Open Overview, change theme and return.",
        "เปิดภาพรวม เปลี่ยนธีมแล้วกลับมา",
        "Window responds and simulation is selected.",
        "หน้าต่างตอบสนองและอยู่ในโหมดจำลอง",
        "Extract the complete ZIP again.",
        "แตกไฟล์ ZIP ใหม่ทั้งชุด"
    ),
    step!(
        "Bundled Python",
        "Python ในชุดติดตั้ง",
        "python",
        6,
        "Check the interpreter location and version.",
        "ตรวจตำแหน่งและรุ่น Python",
        "Bundled Python 3.12.16 responds.",
        "Python 3.12.16 ในชุดตอบสนอง",
        "Restore the verified runtime by reinstalling.",
        "ติดตั้งใหม่จากชุดที่ตรวจสอบแล้ว"
    ),
    step!(
        "Brain communication",
        "การเชื่อมต่อ Brain",
        "brain",
        8,
        "Request an authenticated local reply.",
        "ขอคำตอบจาก Brain ในเครื่อง",
        "Reply arrives within 12 seconds.",
        "ตอบกลับภายใน 12 วินาที",
        "Retry connection in AI profiles. Check port 18765.",
        "เชื่อมต่อใหม่ในตั้งค่า AI ตรวจพอร์ต 18765"
    ),
    step!(
        "Simulated action verification",
        "ตรวจการกระทำจำลอง",
        "",
        0,
        "Run Open Notes and Browse Documents separately.",
        "จำลองเปิดโน้ตและไปที่เอกสารทีละงาน",
        "Both complete without opening real files.",
        "เสร็จทั้งสองงานโดยไม่เปิดไฟล์จริง",
        "Select Simulation in Permissions.",
        "เลือกโหมดจำลองในสิทธิ์ตัวแทน"
    ),
    step!(
        "User interruption",
        "การขัดจังหวะ",
        "",
        0,
        "Start a sample draft and stop before confirming.",
        "เริ่มข้อความตัวอย่างแล้วหยุดก่อนยืนยัน",
        "The proposal disappears and stays cancelled.",
        "ข้อเสนอหายไปและไม่ทำงานต่อ",
        "Stop all work and retry offline.",
        "หยุดทุกงานแล้วลองใหม่แบบออฟไลน์"
    ),
    step!(
        "CPU · RAM · GPU",
        "ซีพียู แรม และกราฟิก",
        "hardware",
        6,
        "Compare detected hardware with Task Manager.",
        "เทียบกับตัวจัดการงาน",
        "Core count, memory and adapters agree. Acceleration untested.",
        "จำนวนแกน แรม และกราฟิกตรงกัน ยังไม่ทดสอบการเร่ง",
        "Check Windows drivers and WMI. Use CPU first.",
        "ตรวจไดรเวอร์และ WMI เริ่มด้วย CPU"
    ),
    step!(
        "Disk space",
        "พื้นที่ดิสก์",
        "disk",
        6,
        "Compare free space on the application drive.",
        "เทียบพื้นที่ว่างของไดรฟ์แอป",
        "Free GiB agrees with Explorer.",
        "พื้นที่ว่างตรงกับ Explorer",
        "Check the installation drive and data drive separately.",
        "ตรวจไดรฟ์แอปและข้อมูลแยกกัน"
    ),
    step!(
        "Ollama",
        "Ollama",
        "ollama",
        8,
        "Check loopback 11434, then list installed models in AI profiles.",
        "ตรวจพอร์ตในเครื่อง 11434 แล้วดูโมเดลในตั้งค่า AI",
        "Your local service lists the expected IDs.",
        "บริการแสดงชื่อโมเดลที่ติดตั้ง",
        "Start Ollama manually. Do not download weights yet.",
        "เปิด Ollama เอง ยังไม่ต้องดาวน์โหลดโมเดล"
    ),
    step!(
        "LM Studio",
        "LM Studio",
        "lm_studio",
        8,
        "Check loopback 1234 and list local models in AI profiles.",
        "ตรวจพอร์ต 1234 และรายการโมเดลในเครื่อง",
        "Your local server lists the loaded model.",
        "พบโมเดลที่โหลดไว้",
        "Start the local server and verify its port.",
        "เปิดเซิร์ฟเวอร์ในเครื่องและตรวจพอร์ต"
    ),
    step!(
        "Local provider configuration",
        "ตั้งค่าผู้ให้บริการในเครื่อง",
        "",
        8,
        "Keep Local only on. Select installed decision and planner IDs and test the connection.",
        "ใช้เฉพาะในเครื่อง เลือกโมเดลตัดสินใจและวางแผนที่ติดตั้งแล้วทดสอบ",
        "The selected local endpoint responds.",
        "ปลายทางในเครื่องที่เลือกตอบกลับ",
        "Check model ID, URL and available RAM.",
        "ตรวจชื่อโมเดล URL และแรมว่าง"
    ),
    step!(
        "Credential Manager readiness",
        "ความพร้อมของตัวจัดการข้อมูลประจำตัว",
        "vault",
        6,
        "Check the Windows credential module, then open Credential Manager without viewing secrets.",
        "ตรวจโมดูลและเปิดตัวจัดการข้อมูลประจำตัวโดยไม่ดูรหัส",
        "Module and Windows panel available. No key read or write tested.",
        "พบโมดูลและเปิดหน้าต่างได้ ยังไม่ทดสอบอ่านหรือเขียนกุญแจ",
        "Repair the bundle. Never put keys in settings.",
        "ซ่อมชุดติดตั้ง ห้ามใส่กุญแจในไฟล์ตั้งค่า"
    ),
    step!(
        "Microphone devices",
        "อุปกรณ์ไมโครโฟน",
        "mic",
        2,
        "Compare input count with the Voice device list.",
        "เทียบจำนวนกับรายชื่อในหน้าเสียง",
        "At least one intended input is selectable.",
        "เลือกไมโครโฟนที่ต้องการได้",
        "Check Windows microphone privacy and reconnect.",
        "ตรวจสิทธิ์ไมโครโฟนและเสียบใหม่"
    ),
    step!(
        "Microphone capture",
        "รับเสียงไมโครโฟน",
        "",
        2,
        "In Voice choose microphone and local STT. Consent, hold to talk, release and stop.",
        "เลือกไมโครโฟนและถอดเสียงในเครื่อง อนุญาต กดพูด ปล่อยแล้วหยุด",
        "Visible indicator and meter respond, then stop.",
        "สัญลักษณ์และระดับเสียงทำงานแล้วหยุด",
        "Check the device and Windows permissions.",
        "ตรวจอุปกรณ์และสิทธิ์ Windows"
    ),
    step!(
        "Thai recognition",
        "รู้จำภาษาไทย",
        "",
        2,
        "Use local Thai STT. Say ฟรีฟอล เปิดโน้ต then stop.",
        "เลือกภาษาไทยในเครื่อง พูด ฟรีฟอล เปิดโน้ต แล้วหยุด",
        "Final text preserves the Thai intent.",
        "ข้อความสุดท้ายตรงความหมาย",
        "Verify a multilingual model and Thai selection.",
        "ตรวจโมเดลหลายภาษาและการเลือกภาษาไทย"
    ),
    step!(
        "English recognition",
        "รู้จำภาษาอังกฤษ",
        "",
        2,
        "Use local English STT. Say Freefall open Notes then stop.",
        "เลือกอังกฤษในเครื่อง พูด Freefall open Notes แล้วหยุด",
        "Final text matches the English request.",
        "ข้อความตรงกับคำขอภาษาอังกฤษ",
        "Check English selection and input level.",
        "ตรวจภาษาและระดับเสียง"
    ),
    step!(
        "Mixed speech",
        "เสียงสองภาษา",
        "",
        2,
        "Use Auto with local STT. Say Freefall เปิด Notes then stop.",
        "เลือกภาษาอัตโนมัติในเครื่อง พูด Freefall เปิด Notes แล้วหยุด",
        "Both languages remain intelligible.",
        "เข้าใจข้อความทั้งสองภาษา",
        "Check multilingual support or skip.",
        "ตรวจการรองรับหลายภาษาหรือข้าม"
    ),
    step!(
        "Text-to-speech",
        "อ่านออกเสียง",
        "",
        2,
        "Stop the microphone. Play a sample with an installed voice and interrupt it.",
        "ปิดไมค์ เล่นเสียงตัวอย่างที่ติดตั้งแล้วกดหยุด",
        "Playback stops without new input.",
        "เสียงหยุดและไม่เกิดคำสั่งใหม่",
        "Check Windows speech packs and output volume.",
        "ตรวจชุดเสียง Windows และระดับเสียง"
    ),
    step!(
        "Displays and DPI",
        "จอภาพและ DPI",
        "displays",
        3,
        "Compare monitor count and app scale with Windows Display settings.",
        "เทียบจำนวนจอและสเกลกับการตั้งค่าจอ Windows",
        "Text and preview align on each display.",
        "ตัวอักษรและภาพตรงกันทุกจอ",
        "Reselect after a display change.",
        "เลือกจอใหม่หลังเปลี่ยนการตั้งค่า"
    ),
    step!(
        "Screen capture",
        "จับภาพหน้าจอ",
        "",
        3,
        "Open only docs/samples/card.txt. Consent to that window, pause and stop.",
        "เปิดเฉพาะ docs/samples/card.txt อนุญาตหน้าต่างนี้ พักแล้วหยุด",
        "Indicator and preview match only the selected window.",
        "สัญลักษณ์ทำงานและเห็นเฉพาะหน้าต่างที่เลือก",
        "Check window selection. Never elevate.",
        "ตรวจหน้าต่างที่เลือก ห้ามเพิ่มสิทธิ์"
    ),
    step!(
        "Privacy masking",
        "ปิดบังภาพ",
        "",
        3,
        "Mask the ORANGE row of the sample card before capture. Inspect preview locally.",
        "ปิดบังแถว ORANGE ก่อนจับภาพ ตรวจภาพในเครื่อง",
        "ORANGE is unreadable. Stop before changing masks.",
        "อ่าน ORANGE ไม่ได้ หยุดก่อนเปลี่ยนหน้ากาก",
        "Stop immediately if visible. Never transmit.",
        "ถ้ายังเห็นให้หยุดทันที ห้ามส่งภาพ"
    ),
    step!(
        "Local vision",
        "วิเคราะห์ภาพในเครื่อง",
        "",
        7,
        "Select a local vision model. Review the masked sample frame and approve only that local request.",
        "เลือกโมเดลภาพในเครื่อง ตรวจภาพที่ปิดบังแล้วอนุญาตเฉพาะคำขอในเครื่อง",
        "Observation identifies BLUE 42 without hidden text.",
        "ระบุ BLUE 42 โดยไม่เห็นข้อความที่ปิดบัง",
        "Check vision support and refresh the frame.",
        "ตรวจการรองรับภาพแล้วจับภาพใหม่"
    ),
    step!(
        "Read-only UI Automation",
        "อ่าน UI Automation",
        "",
        9,
        "Freeze only the public sample window without masks. Select Observe only and consent to one UIA read.",
        "พักภาพหน้าต่างตัวอย่างสาธารณะที่ไม่มีหน้ากาก เลือกสังเกตเท่านั้นและอนุญาตอ่านครั้งเดียว",
        "Roles and focus appear without input. Restore Simulation.",
        "พบชนิดและโฟกัสโดยไม่มีการควบคุม กลับสู่โหมดจำลอง",
        "Use an accessible editor at normal privilege.",
        "ใช้โปรแกรมแก้ไขข้อความสิทธิ์ปกติ"
    ),
    step!(
        "Emergency readiness",
        "ความพร้อมหยุดฉุกเฉิน",
        "",
        0,
        "Run the Emergency drill. Test Esc during a second demo before recording the result.",
        "จำลองหยุดฉุกเฉิน แล้วลอง Esc ในงานที่สองก่อนบันทึกผล",
        "Work remains stopped. Global controls require separate testing.",
        "งานหยุดถาวร ต้องทดสอบปุ่มทั่วระบบแยก",
        "Quit if work continues. Do not proceed.",
        "ถ้างานยังดำเนินอยู่ให้ออกจากแอปและหยุดทดสอบ"
    ),
    step!(
        "Optional cloud check",
        "ทดสอบคลาวด์ตามสมัครใจ",
        "",
        8,
        "Only with separate approval and spend caps, manually test one provider with synthetic text. Restore Local only.",
        "เมื่ออนุมัติแยกและจำกัดงบแล้ว ทดสอบผู้ให้บริการด้วยข้อความจำลอง จากนั้นกลับสู่โหมดในเครื่อง",
        "Only approved destination used. No audio or images.",
        "ใช้เฉพาะปลายทางที่อนุญาต ไม่ส่งเสียงหรือภาพ",
        "Skip without budget or approval.",
        "ข้ามหากไม่มีงบหรือไม่ได้อนุมัติ"
    ),
];

#[derive(Clone, Copy, Default, PartialEq, Debug)]
enum ResultState {
    #[default]
    Untested,
    Consent,
    Running,
    Physical,
    Passed,
    Failed,
    Unavailable,
    Skipped,
    Cancelled,
}
use ResultState::*;
impl ResultState {
    fn label(self) -> Pair {
        match self {
            Untested => ("Not tested", "ยังไม่ทดสอบ"),
            Consent => ("Requires user confirmation", "รอยืนยัน"),
            Running => ("Running", "กำลังทดสอบ"),
            Physical => ("Requires physical validation", "ต้องตรวจที่เครื่องจริง"),
            Passed => ("Passed", "ผ่าน"),
            Failed => ("Failed", "ไม่ผ่าน"),
            Unavailable => ("Unavailable", "ไม่พร้อมใช้งาน"),
            Skipped => ("Skipped", "ข้าม"),
            Cancelled => ("Cancelled", "ยกเลิกแล้ว"),
        }
    }
}
#[derive(Default, Clone)]
struct Check {
    state: ResultState,
    evidence: Value,
    ms: Option<u128>,
    error: Option<&'static str>,
}
#[derive(Default)]
pub struct Wizard {
    checks: [Check; STEPS.len()],
    index: usize,
    pending: Option<(u64, Instant)>,
    preview: Option<(String, String)>,
    saved: Option<bool>,
    markdown: bool,
}
fn number_version(v: &Value) -> Option<String> {
    let s = v.as_str()?;
    (s.len() <= 20
        && (2..=4).contains(&s.split('.').count())
        && s.split('.').all(|p| p.parse::<u32>().is_ok()))
    .then(|| s.to_owned())
}
fn sanitize(scope: &str, v: &Value) -> Value {
    let mut safe = json!({"windows":number_version(&v["os_version"])});
    for k in [
        "cores",
        "available_ram_gib",
        "ram_gib",
        "process_mib",
        "cpu_load_percent",
        "free_app_disk_gib",
        "mic_count",
        "display_count",
    ] {
        if v[k].is_number() {
            safe[k] = v[k].clone()
        }
    }
    for k in ["cpu", "gpu"] {
        if matches!(
            v[k].as_str(),
            Some("Ryzen AI 7 350" | "Radeon 860M" | "other")
        ) {
            safe[k] = v[k].clone()
        }
    }
    safe["detected"] = json!(match scope {
        "brain" => v["authenticated"] == true,
        "python" => {
            safe["python"] = json!(number_version(&v["python"]));
            v["bundled"] == true && v["python"] == "3.12.16"
        }
        "hardware" =>
            safe["cores"].as_u64().is_some_and(|n| n > 0)
                && safe["ram_gib"].is_number()
                && safe["available_ram_gib"].is_number()
                && safe["cpu"].is_string()
                && safe["gpu"].is_string(),
        "disk" => safe["free_app_disk_gib"].as_f64().is_some_and(|n| n > 0.),
        "mic" => safe["mic_count"].as_u64().is_some_and(|n| n > 0),
        "displays" => safe["display_count"].as_u64().is_some_and(|n| n > 0),
        "vault" => v["credential_module"] == true,
        "ollama" | "lm_studio" => v[scope] == "TCP listener detected",
        _ => false,
    });
    safe
}
impl Wizard {
    fn current(&mut self) -> &mut Check {
        &mut self.checks[self.index]
    }
    fn begin(&mut self) {
        self.preview = None;
        self.saved = None;
        *self.current() = Check {
            state: Consent,
            ..Default::default()
        };
    }
    fn record(&mut self, state: ResultState, error: Option<&'static str>) {
        self.preview = None;
        self.saved = None;
        self.pending = None;
        let c = self.current();
        c.state = state;
        c.error = error;
    }
    pub fn cancel(&mut self) {
        if matches!(self.current().state, Running | Consent | Physical) {
            self.record(Cancelled, Some("interrupted"));
        }
    }
    fn confirm(&mut self, local: bool, online: bool) -> bool {
        if self.current().state != Consent {
            return false;
        }
        if !local && self.index != STEPS.len() - 1 {
            self.record(Failed, Some("local-only-required"));
            return false;
        }
        if STEPS[self.index].probe.is_empty() {
            self.record(if self.index < 5 { Running } else { Physical }, None);
            return false;
        }
        if !online {
            self.record(Unavailable, Some("brain-offline"));
            return false;
        }
        self.record(Running, None);
        true
    }
    fn received(&mut self, data: &Value, ms: u128) {
        let scope = STEPS[self.index].probe;
        if self.current().state != Running || scope.is_empty() || data["probe"] != scope {
            return;
        }
        let safe = sanitize(scope, data);
        if safe["detected"] != true {
            self.record(Unavailable, Some("missing-capability"))
        } else if matches!(scope, "brain" | "python") {
            self.record(Passed, None)
        } else {
            self.record(Physical, None)
        }
        self.current().ms = Some(ms);
        self.current().evidence = safe;
    }
    pub fn poll(&mut self, b: &mut brain::Brain) {
        let Some((id, start)) = self.pending else {
            return;
        };
        if b.voice.generation() != id || !b.online {
            self.record(Failed, Some("connection-or-probe"));
            return;
        }
        if start.elapsed() > Duration::from_secs(12) {
            b.voice.stop(&b.link.tx);
            self.record(Failed, Some("timeout"));
            return;
        }
        if b.voice.busy.is_empty() {
            self.received(&b.voice.report, start.elapsed().as_millis());
            if self.pending.is_some() {
                self.record(Failed, Some("invalid-response"))
            }
        }
    }
    fn report(&self, profile: &str, ready: Option<u128>, online: bool) -> (String, String) {
        let hash = option_env!("FREEFALL_COMMIT")
            .filter(|s| s.len() == 40 && s.bytes().all(|v| v.is_ascii_hexdigit()))
            .unwrap_or("dev");
        let version = env!("CARGO_PKG_VERSION");
        let mut md = format!(
            "# Freefall {version} · hardware validation candidate\n\nBuild {hash} · {profile} · Brain online {online} · startup ms {ready:?}\n\nSimulation only. Manual results are self-reported. Native execution locked. Global stop and acceleration unverified.\n"
        );
        let mut rows = vec![];
        let mut remaining = vec![];
        for (s, c) in STEPS.iter().zip(&self.checks) {
            let state = c.state.label().0;
            if c.state != Passed {
                remaining.push(s.name.0)
            }
            let method = if matches!(s.probe, "brain" | "python") {
                "probe"
            } else {
                "manual"
            };
            md += &format!(
                "\n## {} — {} ({method})\n\n{} Expected: {}\n\nProbe ms {:?} · {} · {}\n",
                s.name.0,
                state,
                s.how.0,
                s.expect.0,
                c.ms,
                c.error.unwrap_or("—"),
                c.evidence
            );
            rows.push(json!({"test":s.name.0,"result":state,"method":method,"steps":s.how.0,"expected":s.expect.0,"error":c.error,"probe_ms":c.ms,"evidence":c.evidence}));
        }
        md += &format!("\n## Pending\n\n{}\n", remaining.join(", "));
        let data = json!({"schema":1,"version":version,"commit":hash,"profile":profile,"brain_online":online,"brain_startup_ms":ready,"native_locked":true,"remaining":remaining,"tests":rows,"always_unverified":["global stop","acceleration","native control"]});
        (md, serde_json::to_string_pretty(&data).unwrap())
    }
    pub fn panel(
        &mut self,
        ui: &mut Ui,
        b: &mut brain::Brain,
        th: bool,
        profile: &str,
        idle: bool,
    ) -> Option<usize> {
        let t = |(en, thai): Pair| if th { thai } else { en };
        let mut jump = None;
        let count = self.checks.iter().filter(|c| c.state == Passed).count();
        let ready = idle && !b.busy && b.voice.busy.is_empty();
        let n = STEPS.len();
        ui.label(t((
            "Hardware validation candidate · Native input locked",
            "รุ่นตรวจเครื่องจริง · ล็อกการควบคุมจริง",
        )));
        ui.horizontal(|ui| {
            ui.strong(format!("{count} / {n}   {}", t(Passed.label())));
            ui.add(ProgressBar::new(count as f32 / n as f32).desired_height(9.));
        });
        ui.add_space(6.);
        let mut next = self.index;
        ui.add_enabled_ui(self.pending.is_none(), |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.button(t(("Previous", "ย้อนกลับ"))).clicked() {
                    next = next.saturating_sub(1)
                }
                ComboBox::from_id_salt("validation-steps")
                    .width(330.)
                    .selected_text(format!("{:02}   {}", next + 1, t(STEPS[next].name)))
                    .show_ui(ui, |ui| {
                        for (i, s) in STEPS.iter().enumerate() {
                            ui.selectable_value(
                                &mut next,
                                i,
                                format!(
                                    "{:02}  {}  ·  {}",
                                    i + 1,
                                    t(s.name),
                                    t(self.checks[i].state.label())
                                ),
                            );
                        }
                    });
                if ui.button(t(("Next", "ถัดไป"))).clicked() {
                    next = (next + 1).min(n - 1)
                }
            });
        });
        if next != self.index {
            self.cancel();
            self.index = next;
            self.preview = None;
        }
        let step = &STEPS[self.index];
        let c = self.checks[self.index].clone();
        let cloud = self.index == n - 1;
        let permission = if cloud {
            (
                "Optional cloud · separate approval and limits required",
                "คลาวด์เสริม · ต้องอนุมัติแยกและจำกัดงบ",
            )
        } else if self.index < 5 {
            (
                "Offline · simulation and local runtime only",
                "ออฟไลน์ · จำลองและตรวจระบบในเครื่อง",
            )
        } else {
            (
                "Local hardware · permission for this check only",
                "ฮาร์ดแวร์ในเครื่อง · อนุญาตเฉพาะรายการนี้",
            )
        };
        card(ui, |ui| {
            ui.small(t(permission));
            ui.heading(t(step.name));
            ui.label(t(step.how));
            ui.label(format!("{}  {}", t(("Expected", "ผลที่คาด")), t(step.expect)));
            ui.separator();
            ui.strong(format!(
                "{}   {}",
                t(("Actual", "ผลจริง")),
                t(c.state.label())
            ));
            if let Some(ms) = c.ms {
                ui.monospace(format!("{ms} ms · {}", c.evidence));
            }
            if let Some(error) = c.error {
                ui.label(error);
            }
            ui.label(format!("{}  {}", t(("Help", "วิธีแก้")), t(step.fix)));
            if !ready && self.pending.is_none() {
                ui.label(t((
                    "Stop active work and monitoring before recording results.",
                    "หยุดงานและการเฝ้าดูก่อนบันทึกผล",
                )));
            }
            if !b.local && !cloud {
                ui.label(t((
                    "Restore Local only in AI profiles.",
                    "เปิดใช้เฉพาะในเครื่องที่หน้าตั้งค่า AI",
                )));
            }
            ui.horizontal_wrapped(|ui| {
                let permitted = ready && (b.local || cloud);
                match c.state {
                    Consent => {
                        ui.label(t((
                            "This step only. Capture and sending require separate controls.",
                            "เฉพาะขั้นนี้ การจับภาพ เสียง และส่งข้อมูลต้องอนุญาตแยก",
                        )));
                        if ui
                            .add_enabled(
                                permitted,
                                Button::new(t(("Confirm this check", "ยืนยันการตรวจนี้"))),
                            )
                            .clicked()
                            && self.confirm(b.local, b.online)
                        {
                            let start = Instant::now();
                            self.pending =
                                b.voice.probe(&b.link.tx, step.probe).map(|id| (id, start));
                            if self.pending.is_none() {
                                self.record(Failed, Some("busy"))
                            }
                        }
                    }
                    Running if self.pending.is_some() => {
                        ui.spinner();
                    }
                    Physical | Running => {
                        if ui.button(format!("{}  ›", t(PAGES[step.page]))).clicked() {
                            jump = Some(step.page)
                        }
                        if ui
                            .add_enabled(
                                permitted,
                                Button::new(t((
                                    "I verified the expected result",
                                    "ตรวจแล้วตรงตามที่คาด",
                                ))),
                            )
                            .clicked()
                        {
                            self.record(Passed, None)
                        }
                        if ui.button(t(Failed.label())).clicked() {
                            self.record(Failed, Some("unexpected-result"))
                        }
                        if ui.button(t(Unavailable.label())).clicked() {
                            self.record(Unavailable, Some("user-unavailable"))
                        }
                    }
                    _ => {
                        if ui
                            .add_enabled(
                                permitted,
                                Button::new(if c.state == Untested {
                                    t(("Start check", "เริ่มตรวจ"))
                                } else {
                                    t(("Retry", "ลองใหม่"))
                                }),
                            )
                            .clicked()
                        {
                            self.begin()
                        }
                        if ui.button(t(PAGES[step.page])).clicked() {
                            jump = Some(step.page)
                        }
                    }
                }
                if self.pending.is_none()
                    && c.state != Passed
                    && ui.button(t(("Skip", "ข้าม"))).clicked()
                {
                    self.record(Skipped, None);
                    self.index = (self.index + 1).min(n - 1);
                }
            });
        });
        if let Some(ram) = self.checks[5].evidence["available_ram_gib"].as_f64() {
            ui.label(format!("{ram} GiB · {}",t(("Available at probe. Start with one small installed CPU model. Check memory before vision.","ว่างขณะตรวจ เริ่มจากโมเดล CPU เล็กที่ติดตั้งแล้วหนึ่งตัว ตรวจแรมก่อนใช้ภาพ"))));
        }
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(
                    self.pending.is_none(),
                    Button::new(t(("Preview redacted report", "ดูรายงานที่ตัดข้อมูลส่วนตัว"))),
                )
                .clicked()
            {
                self.preview = Some(self.report(profile, b.ready_ms, b.online));
                self.saved = None;
            }
            if self.preview.is_some() {
                ui.selectable_value(&mut self.markdown, true, "Markdown");
                ui.selectable_value(&mut self.markdown, false, "JSON");
            }
        });
        if let Some((md, json)) = &self.preview {
            let (file, body) = if self.markdown {
                ("validation.md", md)
            } else {
                ("validation.json", json)
            };
            ui.small(t((
                "Frozen preview · refresh after changes. Review before sharing.",
                "ตัวอย่างคงที่ เปิดใหม่หลังเปลี่ยนแปลง ตรวจสอบก่อนแชร์",
            )));
            ScrollArea::vertical()
                .id_salt("report")
                .max_height(180.)
                .show(ui, |ui| {
                    ui.add(Label::new(RichText::new(body).monospace()).wrap());
                });
            if ui
                .button(format!(
                    "{} {file}",
                    t(("Save to app data", "บันทึกในข้อมูลแอป"))
                ))
                .clicked()
            {
                self.saved = Some(
                    config::write(
                        &freefall_demo::link::data_root().join(file),
                        body.as_bytes(),
                    )
                    .is_ok(),
                );
            }
            if let Some(ok) = self.saved {
                ui.label(if ok {
                    t(("Saved", "บันทึกแล้ว"))
                } else {
                    t((
                        "Write failed. Check space and permissions.",
                        "บันทึกไม่ได้ ตรวจพื้นที่และสิทธิ์",
                    ))
                });
            }
        }
        jump
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn explicit_consent_detection_retry_and_skip() {
        let mut w = Wizard {
            index: 11,
            ..Default::default()
        };
        assert!(!w.confirm(true, true));
        w.begin();
        assert!(!w.confirm(false, true));
        assert_eq!(w.current().state, Failed);
        w.begin();
        assert!(w.confirm(true, true));
        w.received(&json!({"probe":"mic","mic_count":0}), 10);
        assert_eq!(w.current().state, Unavailable);
        w.begin();
        assert!(w.confirm(true, true));
        w.received(&json!({"probe":"mic","mic_count":1}), 12);
        assert_eq!(w.current().state, Physical);
        w.record(Skipped, None);
        assert_eq!(w.current().state, Skipped);
        assert!(w.current().error.is_none());
    }
    #[test]
    fn missing_runtime_and_late_emergency_reply() {
        let mut w = Wizard {
            index: 1,
            ..Default::default()
        };
        w.begin();
        assert!(!w.confirm(true, false));
        assert_eq!(w.current().state, Unavailable);
        w.begin();
        assert!(w.confirm(true, true));
        w.received(
            &json!({"probe":"python","bundled":false,"python":"3.12.16"}),
            3,
        );
        assert_eq!(w.current().state, Unavailable);
        w.begin();
        assert!(w.confirm(true, true));
        w.pending = Some((4, Instant::now()));
        w.cancel();
        w.received(
            &json!({"probe":"python","bundled":true,"python":"3.12.16"}),
            4,
        );
        assert!(w.pending.is_none());
        assert_eq!(w.current().state, Cancelled);
    }
    #[test]
    fn only_allowlisted_fields_reach_preview() {
        let mut w = Wizard {
            index: 5,
            ..Default::default()
        };
        w.begin();
        assert!(w.confirm(true, true));
        w.received(&json!({"probe":"hardware","cpu":"C:/Users/private","gpu":"private","cores":8,"os_version":"private","ram_gib":"private","text":"private","token":"private","audio":"private","process_mib":32}),15);
        assert_eq!(w.current().state, Unavailable);
        let (md, raw) = w.report("Balanced", Some(80), true);
        assert!(!md.contains("private") && !raw.contains("private"));
        let data: Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(data["tests"][5]["evidence"]["process_mib"], 32);
        assert_eq!(data["remaining"].as_array().unwrap().len(), STEPS.len());
        assert_eq!(data["native_locked"], true);
    }
    #[test]
    fn no_step_can_authorize_control() {
        use freefall_demo::desktop::{Engine, Kind, Policy, Profile, Status};
        let mut w = Wizard::default();
        for i in 0..STEPS.len() {
            w.index = i;
            w.begin();
            w.record(Passed, None);
        }
        for profile in [Profile::Supervised, Profile::Restricted] {
            let mut engine: Engine = Engine::default();
            engine.begin(
                1,
                0,
                &Policy {
                    profile,
                    ..Default::default()
                },
            );
            let proposal = engine.propose(Kind::Open, 1).unwrap();
            assert_eq!(engine.execute(&proposal, true, 2), Status::Locked);
        }
    }
}
