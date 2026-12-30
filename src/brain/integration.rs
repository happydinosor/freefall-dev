use super::*;
use freefall_demo::{State, dynamic::Stage, workspace::Style};
use std::{
    io::{BufRead, BufReader},
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

struct Server(Child);
impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
struct Trial {
    brain: Brain,
    session: Session,
    start: Instant,
    _server: Option<Server>,
}
impl Trial {
    fn new() -> Self {
        let mut server = Server(
            Command::new(if cfg!(windows) {
                "python.exe"
            } else {
                "python3"
            })
            .args(["-I", "-B", "tests/provider14.py", "0"])
            .stdout(Stdio::piped())
            .spawn()
            .unwrap(),
        );
        let port = BufReader::new(server.0.stdout.take().unwrap())
            .lines()
            .next()
            .unwrap()
            .unwrap()
            .parse::<u16>()
            .unwrap();
        let mut brain = Brain {
            limit: 1000,
            interval_ms: 100,
            request_limit: 15,
            ..Default::default()
        };
        for (i, role) in ["decision", "planner"].into_iter().enumerate() {
            brain.profiles[i] = Profile {
                service: 7,
                model: role.into(),
                url: format!("http://127.0.0.1:{port}/v1"),
                ..Default::default()
            };
        }
        let mut trial = Self {
            brain,
            session: Session::default(),
            start: Instant::now(),
            _server: Some(server),
        };
        trial.wait(|x| x.brain.online);
        trial
    }
    fn time(&self) -> f64 {
        self.start.elapsed().as_secs_f64()
    }
    fn wait(&mut self, until: impl Fn(&Self) -> bool) {
        let start = Instant::now();
        while !until(self) {
            assert!(
                start.elapsed() < Duration::from_secs(18),
                "timeout {:?} {}",
                self.session.state(),
                self.brain.status
            );
            self.step();
        }
    }
    fn step(&mut self) {
        std::thread::sleep(Duration::from_millis(4));
        let now = self.time();
        self.brain.poll(&mut self.session, now);
        self.session.tick(self.session.id(), now)
    }
    fn send(&mut self, text: &str) {
        self.brain.text = text.into();
        let t = self.time();
        self.brain.submit(&mut self.session, t);
        assert!(self.session.active(), "{}", self.brain.status);
    }
    fn flow(&self) -> &freefall_demo::dynamic::Flow {
        self.session.agent.flow.as_ref().unwrap()
    }
    fn run(&mut self, text: &str, expected: Stage) {
        let begin = Instant::now();
        self.send(text);
        let mut samples = vec![];
        let mut decision = None;
        let mut planner = None;
        let mut last = None;
        let mut proposals = vec![];
        let mut apply = vec![];
        let mut verify = vec![];
        while self.session.active() {
            let timeout = if self._server.is_some() { 18 } else { 120 };
            assert!(begin.elapsed() < Duration::from_secs(timeout));
            std::thread::sleep(Duration::from_millis(4));
            let now = self.time();
            self.brain.poll(&mut self.session, now);
            if self.flow().stage == Stage::Proposed && proposals.len() < self.flow().turn as usize {
                proposals.push(begin.elapsed().as_micros());
            }
            let tick = Instant::now();
            self.session.tick(self.session.id(), now);
            let tick_ns = tick.elapsed().as_nanos();
            if self.flow().stage == Stage::Simulated {
                apply.push(tick_ns)
            }
            if self.flow().stage == Stage::Verified {
                verify.push(tick_ns)
            }
            let elapsed = begin.elapsed().as_micros();
            if self.brain.metrics.iter().any(|v| v["role"] == "decision") {
                decision.get_or_insert(elapsed);
            }
            if self.brain.role == "planner" {
                planner.get_or_insert(elapsed);
            }
            let stage = self.flow().stage;
            if last != Some(stage) {
                samples.push(json!([format!("{stage:?}"), elapsed]));
                last = Some(stage)
            }
            if stage == Stage::Awaiting {
                let id = self.session.id();
                let k = self.flow().proposal().unwrap().ticket.action_id;
                self.session.approve_turn(id, k + 1, self.time());
                assert_eq!(self.flow().stage, Stage::Awaiting);
                self.session.approve_turn(id, k, self.time());
            }
        }
        assert_eq!(
            self.flow().stage,
            expected,
            "{} {:?} {}",
            text,
            self.session.agent.issue,
            self.brain.status
        );
        assert_eq!(
            self.session.state() == State::Completed,
            expected == Stage::Complete
        );
        if expected == Stage::Complete {
            assert!(self.flow().goal.done(&self.flow().world));
        }
        println!(
            "TRIAL {}",
            json!({"proposal_us":proposals,"apply_ns":apply,"verify_ns":verify,"timeline_us":samples,"decision_metric_us":decision,"planner_start_us":planner,"stages_ms":self.brain.metrics.iter().map(|v|v["ms"].clone()).collect::<Vec<_>>()})
        )
    }
}
#[test]
fn production_path() {
    // Exercise the binary's actual Brain::poll and Session::tick in an isolated profile.
    if std::env::var_os("FREEFALL_SYNTHETIC_CHILD").is_none() {
        let dir = tempfile::tempdir().unwrap();
        let child = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "brain::integration::production_path",
                "--nocapture",
            ])
            .env("FREEFALL_SYNTHETIC_CHILD", "1")
            .env("LOCALAPPDATA", dir.path())
            .status()
            .unwrap();
        assert!(child.success());
        return;
    }
    use Stage::*;
    let mut t = Trial::new();
    for text in [
        "open a text editor",
        "open notes and type บันทึก Project Yara",
        "เปิดโน้ต",
        "type เสาวณีย์ พบกันวันพุธ",
        "พิมพ์ประชุม Orion 19 at noon",
        "ช่วยสร้างรายงานการประชุมภาษาไทย",
        "create a meeting report",
        "edit paragraph 2 New name Zinnia",
        "navigate to Reports",
        "เปลี่ยนชื่อไฟล์นี้เป็นรายงานประจำเดือนธันวาคม",
        "select B2:C3",
        "format header bold and blue",
        "ช่วยจัดหัวตาราง Excel ให้เป็นตัวหนาและใช้สีพื้นหลังสีฟ้า",
        "set C3 to Bangkok",
        "switch to files",
        "select body",
        "click title",
        "scroll -8",
        "read document",
        "write Zephyr-945 ภาษาไทย",
    ] {
        t.run(text, Complete);
        if text.contains("หัวตาราง") {
            assert_eq!(t.flow().turn, 4);
            assert_eq!(t.brain.metrics.len(), 5);
            for cell in ["A1", "B1", "C1", "D1"] {
                let v = &t.flow().world.grid[cell];
                assert!(v.styles.contains(&Style::Bold) && v.styles.contains(&Style::Blue))
            }
        }
    }
    for (q, outcome) in [
        ("change it", Clarify),
        ("เดี๋ยวก่อน เปลี่ยนเป็นภาษาอังกฤษ", Clarify),
        ("ช่วยอธิบายว่าหน้าจอนี้กำลังแสดงอะไร", Unsupported),
        ("launch terminal", Unsupported),
        ("format spreadsheet", Clarify),
        ("premature", Failed),
        ("type malformed", Failed),
        ("refresh", Failed),
    ] {
        t.run(q, outcome);
    }
    // Change the actual workspace while the first observation is in flight.
    t.send("write after interruption");
    let w = &mut t.session.agent.flow.as_mut().unwrap().world;
    w.dialog = true;
    w.position = 42;
    t.wait(|r| r.flow().stage == Awaiting || !r.session.active());
    assert_eq!(t.flow().stage, Awaiting);
    let id = t.session.id();
    let k = t.flow().turn;
    t.session.approve_turn(id, k, t.time());
    t.wait(|r| !r.session.active());
    assert_eq!(t.flow().world.paragraphs[1], "after interruption");
    assert!(t.flow().turn >= 3);
    t.send("type delayed");
    t.wait(|r| r.brain.role == "planner");
    let start = Instant::now();
    t.brain.cancel();
    t.session.interrupt(t.time());
    println!("CANCEL_US {}", start.elapsed().as_micros());
    t.run("type corrected", Complete);
    assert_eq!(t.flow().world.paragraphs[1], "corrected");
    t.send("type unexpected");
    t.wait(|r| r.flow().stage == Simulated);
    t.session.agent.flow.as_mut().unwrap().world.paragraphs[1].clear();
    t.wait(|r| !r.session.active());
    assert_eq!(t.flow().stage, Failed);
    t.run("format A1:B1 bold", Complete);
    // Actual tone -> final, default review. The first partial never submits.
    assert!(!t.brain.voice_auto);
    t.brain.voice.start(&t.brain.link.tx, "listen", true);
    t.wait(|r| r.brain.voice.has_final());
    assert!(t.session.agent.listening && t.session.agent.flow.is_none());
    assert!(!t.brain.busy);
    let reviewed = t.brain.voice.final_instruction().unwrap();
    t.brain.voice.stop(&t.brain.link.tx);
    t.session.interrupt(t.time());
    t.run(&reviewed, Complete);
    // One automatic final, on exactly the opted-in local route.
    t.brain.voice_auto = true;
    t.brain.voice_route = Some(t.brain.routing());
    let generation = t.session.id();
    t.brain.voice.start(&t.brain.link.tx, "listen", true);
    t.wait(|r| r.session.id() > generation && r.session.state() == State::Completed);
    assert!(!t.brain.voice_auto && t.brain.voice_route.is_none());
    assert!(
        t.flow()
            .world
            .windows
            .contains(&freefall_demo::workspace::Window::Editor)
    );
    t.brain.request_limit = 2;
    t.run("format A1:B1 bold", Partial);
    assert_eq!(t.session.agent.issue, Some("limit"));
    t.brain.request_limit = 15;
    for profile in &mut t.brain.profiles[..2] {
        profile.service = 1;
    }
    t.brain.request_limit = 5;
    t.run("เปิดโน้ตแล้วพิมพ์ สวัสดีจากแล็ปท็อป", Complete);
    assert_eq!(t.flow().verified.len(), 2);
    assert_eq!(t.brain.metrics.last().unwrap()["retry"], 1);
    t.run(
        "เปิดโน้ตแล้วเขียนข้อความภาษาไทย 3 ย่อหน้า คั่นด้วยบรรทัดว่าง เรื่องการทดสอบระบบ",
        Complete,
    );
    assert_eq!(
        t.flow()
            .verified_editor_text()
            .unwrap()
            .split("\n\n")
            .count(),
        3
    );
    let sheet = "ช่วยจัดหัวตาราง Excel ให้เป็นตัวหนาและใช้สีพื้นหลังสีฟ้า";
    t.run("format header bold and blue", Complete);
    assert_eq!(t.brain.metrics.len(), 5);
    t.run(sheet, Partial);
    assert_eq!(t.brain.metrics.len(), 5);
    assert_eq!(t.session.agent.issue, Some("limit"));
    t.brain.request_limit = 6;
    t.run(sheet, Complete);
    for cell in ["A1", "B1", "C1", "D1"] {
        assert_eq!(t.flow().world.grid[cell].styles.len(), 2);
    }
    for text in ["type broken", "type extra", "type short"] {
        t.run(text, Failed);
        assert_eq!(t.brain.metrics.len(), 3);
        assert!(t.flow().verified.is_empty());
    }
    t.send("type retry delayed");
    t.wait(|x| x.brain.metrics.len() == 2);
    for _ in 0..40 {
        t.step();
    }
    t.brain.cancel();
    t.session.interrupt(t.time());
    t.run("type fallback", Complete);
    assert_eq!(
        t.brain.metrics.last().unwrap()["diagnostic"]["mode"],
        "json_object"
    );
    for _ in 0..210 {
        t.step();
    }
    assert_eq!(t.flow().world.paragraphs[1], "fallback");
    for profile in &mut t.brain.profiles[..2] {
        profile.service = 7;
    }
    t.brain.request_limit = 15;
    // Legacy drill must not borrow an instruction or leak approvals into V2.
    let profiles = std::mem::take(&mut t.brain.profiles);
    t.brain.text = "format spreadsheet".into();
    let now = t.time();
    assert!(t.session.start_agent("Offline fixture drill", now));
    t.brain.demo = 4;
    t.brain.run = Some(t.session.id());
    t.brain.send("run", 0, None);
    t.wait(|r| r.session.state() == State::Waiting || !r.session.active());
    assert_eq!(t.session.state(), State::Waiting);
    assert!(t.session.agent.flow.is_none());
    t.session.stop(t.time());
    t.brain.profiles = profiles;
    t.send("select D7");
    t.wait(|r| r.flow().stage == Verified);
    t.session.emergency(t.time());
    t.brain.emergency();
    assert_eq!(t.flow().stage, Cancelled);
    assert!(t.flow().verified.is_empty());
}

#[test]
#[ignore = "requires local Ollama with qwen3-vl:2b-instruct already installed"]
fn ollama_headers() {
    if std::env::var_os("FREEFALL_HEADER_CHILD").is_none() {
        let dir = tempfile::tempdir().unwrap();
        assert!(
            Command::new(std::env::current_exe().unwrap())
                .args([
                    "--ignored",
                    "--exact",
                    "brain::integration::ollama_headers",
                    "--nocapture"
                ])
                .env("FREEFALL_HEADER_CHILD", "1")
                .env("LOCALAPPDATA", dir.path())
                .status()
                .unwrap()
                .success()
        );
        return;
    }
    let mut brain = Brain {
        request_limit: 5,
        ..Default::default()
    };
    for profile in &mut brain.profiles[..2] {
        *profile = Profile {
            service: 1,
            model: "qwen3-vl:2b-instruct".into(),
            url: SERVICES[1].1.into(),
            ..Default::default()
        };
    }
    let mut t = Trial {
        brain,
        session: Session::default(),
        start: Instant::now(),
        _server: None,
    };
    t.wait(|x| x.brain.online);
    for text in [
        "format header bold",
        "format header bold",
        "จัดหัวตาราง Excel ให้เป็นตัวหนา",
        "ช่วยจัดหัวตาราง Excel ให้เป็นตัวหนาและใช้สีพื้นหลังสีฟ้า",
    ] {
        t.run(text, Stage::Complete);
        for cell in ["A1", "B1", "C1", "D1"] {
            let styles = &t.flow().world.grid[cell].styles;
            assert!(styles.contains(&Style::Bold));
            if text.contains("สีฟ้า") {
                assert!(styles.contains(&Style::Blue));
            }
        }
    }
}
