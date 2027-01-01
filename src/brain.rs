pub(crate) mod bench;
use base64::Engine;
use eframe::egui::*;
use freefall_demo::realtime::Event;
use freefall_demo::{Session, link::Link};
use serde_json::{Value, json};

pub(crate) const SERVICES: [(&str, &str); 8] = [
    ("Fixture", ""),
    ("Ollama", "http://127.0.0.1:11434/v1"),
    ("LM Studio", "http://127.0.0.1:1234/v1"),
    ("OpenAI", "https://api.openai.com/v1"),
    ("Anthropic", "https://api.anthropic.com/v1"),
    ("Gemini", "https://generativelanguage.googleapis.com/v1beta"),
    ("OpenRouter", "https://openrouter.ai/api/v1"),
    ("Custom", ""),
];
#[derive(Default, serde::Serialize, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct Profile {
    pub service: usize,
    pub url: String,
    model: String,
    #[serde(skip)]
    key: String,
    #[serde(skip)]
    caps: Value,
    #[serde(skip)]
    verified: bool,
    #[serde(skip)]
    ids: Vec<String>,
    input: f64,
    output: f64,
}
impl Profile {
    pub(super) fn safe_settings(&self) -> bool {
        self.input.is_finite()
            && self.output.is_finite()
            && (0.0..=100000.).contains(&self.input)
            && (0.0..=100000.).contains(&self.output)
            && self.model.len() <= 150
            && self
                .model
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"_./:@+-".contains(&b))
            && !self.model.contains("..")
            && !self.model.starts_with("sk-")
            && !self.model.starts_with("AIza")
            && self
                .url
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b":/._-".contains(&b))
            && !self.url.contains("..")
    }
    fn wire(&self) -> Value {
        json!({"name":SERVICES[self.service].0,"url":self.url,"model":self.model,"in":self.input,"out":self.output})
    }
}
pub struct Brain {
    planner_mode: String,
    dispatched: u32,
    experiment: Option<Value>,
    pub context: usize,

    pub serial: bool,
    started: std::time::Instant,
    pub ready_ms: Option<u128>,
    pub role: &'static str,
    pub link: Link,
    pub voice: crate::voice::Voice,
    pub online: bool,
    pub starting: bool,
    pub busy: bool,
    seq: u64,
    run: Option<u64>,
    pub profiles: [Profile; 3],
    pub frame: Option<u64>,
    pub observation: String,
    pub(super) voice_auto: bool,
    pub(super) voice_route: Option<String>,

    image: Option<Value>,
    pub local: bool,
    pub text: String,
    demo: usize,

    pub limit: u32,
    pub interval_ms: u32,
    pub request_limit: u32,
    pub cap: f64,
    status: String,
    http_status: Option<u64>,
    pub stream: String,
    pub(super) metrics: Vec<Value>,
    pub(super) totals: Value,
}
impl Default for Brain {
    fn default() -> Self {
        Self {
            planner_mode: "C".into(),
            dispatched: 0,
            experiment: None,
            context: 8000,

            serial: false,
            started: std::time::Instant::now(),
            ready_ms: None,
            role: "",
            link: Link::default(),
            voice: crate::voice::Voice::new(),
            online: false,
            starting: true,
            busy: false,
            seq: 0,
            run: None,
            profiles: Default::default(),
            frame: None,
            observation: String::new(),
            voice_auto: false,
            voice_route: None,
            image: None,
            local: true,
            text: String::new(),
            demo: 0,

            limit: 50,
            interval_ms: 500,
            request_limit: 3,
            cap: 0.,
            status: String::new(),
            http_status: None,
            stream: String::new(),
            metrics: vec![],
            totals: Value::Null,
        }
    }
}
fn value(v: &Value) -> String {
    if v.is_null() {
        "Unknown".into()
    } else {
        v.to_string()
    }
}
impl Brain {
    fn send(&mut self, op: &str, index: usize, turn: Option<Value>) {
        self.seq += 1;
        self.busy = true;
        self.role = "";
        self.status.clear();
        let mut data = json!({"op":op,"local":self.local,"profiles":self.profiles.each_ref().map(Profile::wire),"index":index});
        if op == "save" {
            data["key"] = json!(std::mem::take(&mut self.profiles[index].key))
        }
        if op == "run" {
            data["profiles"] = json!([self.profiles[0].wire(), self.profiles[1].wire()]);

            data["serial"] = json!(self.serial);

            if let Some(img) = self.image.take() {
                data["image"] = img;
                let p = &self.profiles[2];
                let mut vision = p.wire();
                vision["capability"] = if p.caps[&p.model] == "text" {
                    json!("text")
                } else if p.verified {
                    json!("vision")
                } else {
                    p.caps[&p.model].clone()
                };
                data["vision"] = vision;
            }
            self.stream.clear();
            if let Some(turn) = turn {
                if turn["ticket"]["action_id"] == 1 {
                    self.metrics.clear()
                }
                if let Some(opts) = &self.experiment {
                    data["experiment"] = opts.clone();
                }
                if self.profiles[1].service == 1 {
                    data["planner_mode"] = json!(self.planner_mode);
                }
                data["turn"] = turn;
                data["text"] = json!(self.text);
            } else {
                // Isolated v1: no user objective, image recipient or cloud fallback.
                debug_assert!(self.profiles.iter().all(|p| p.service == 0));
                self.metrics.clear();
                data["text"] = json!("Offline fixture drill");
                data["fixture"] = json!(self.demo.min(3));
                data["multi"] = json!(self.demo == 4);
            }

            data["limits"] = json!({"context":self.context,"requests":self.limit,"usd":self.cap,"interval":self.interval_ms,"session":self.request_limit});
        }
        if op == "run" && data.get("turn").is_none() {
            data["limits"]["session"] = json!(self.request_limit.min(3));
        }
        let _ = self
            .link
            .tx
            .send(json!({"type":"input.text.append","id":self.seq,"data":data}));
    }
    pub fn configured(&self) -> bool {
        self.profiles[..2]
            .iter()
            .all(|p| p.service != 0 && !p.model.trim().is_empty())
    }
    pub fn routing(&self) -> String {
        json!([
            self.local,
            self.planner_mode,
            self.profiles[0].wire(),
            self.profiles[1].wire()
        ])
        .to_string()
    }
    pub fn submit(&mut self, s: &mut Session, t: f64) {
        self.clear_frame();
        self.observation.clear();
        self.stream.clear();
        if !self.configured()
            || !self.online
            || self.busy
            || (self.profiles[1].service == 1 && self.planner_mode == "H" && !self.local)
        {
            self.status = "profiles".into();
            return;
        }
        if !s.start_dynamic(&self.text, t) {
            self.status = "invalid".into();
            return;
        }
        if self.profiles[1].service == 1
            && matches!(self.planner_mode.as_str(), "P" | "H")
            && s.resolve_unbound(t)
        {
            self.metrics.clear();
            self.status.clear();
            self.http_status = None;
            return;
        }
        self.dispatch(s, t)
    }
    fn dispatch(&mut self, s: &mut Session, t: f64) {
        if !self.busy
            && self.online
            && let Some(turn) = s.next_turn(t, self.request_limit)
        {
            self.text.clone_from(&s.agent.objective);
            self.run = Some(s.id());
            self.send("run", 0, Some(turn))
        }
    }
    pub fn emergency(&mut self) {
        self.voice_auto = false;
        self.voice_route = None;
        self.link.emergency();
        self.online = false;
        self.seq += 1;
        self.busy = false;
        self.run = None;
        self.voice.reset();
        self.clear_frame();
        self.text.clear();
        self.observation.clear();
        self.stream.clear();
    }
    pub fn cancel(&mut self) {
        if self.busy {
            let _ = self
                .link
                .tx
                .send(json!({"type":"cancel","id":self.seq,"data":{}}));
            self.seq += 1;
            self.busy = false;
            self.run = None;
            self.stream.clear();
        }
    }
    pub fn clear_frame(&mut self) {
        self.image = None;
        if self.frame.take().is_some() {
            self.cancel();
            self.observation.clear();
            self.stream.clear();
        }
    }
    pub fn poll(&mut self, s: &mut Session, t: f64) {
        if self.run.is_some_and(|id| id != s.id() || !s.active()) {
            self.cancel()
        }
        while let Ok(msg) = self.link.rx.try_recv() {
            let kind = msg["type"].as_str().unwrap_or("");
            if kind == "pong" {
                self.starting = false;
                self.ready_ms
                    .get_or_insert_with(|| self.started.elapsed().as_millis());
                self.online = true;
                continue;
            }
            if kind == "starting" {
                self.starting = true;
                continue;
            }
            if kind == "offline" {
                self.starting = false;
                self.voice.reset();
                self.voice_auto = false;
                self.voice_route = None;
                if s.agent.flow.is_some() && s.active() {
                    s.agent.error(t);
                    s.stop_from(freefall_demo::dynamic::StopSource::Offline, t)
                }
                self.online = false;
                if let Some(id) = self.run {
                    s.agent.error(t);
                    s.reply(id, None, t)
                }
                self.cancel();
                continue;
            }
            if kind.starts_with("voice.") {
                if !self.voice.current(&msg) {
                    continue;
                }
                let final_before = self.voice.has_final();
                if self.voice.event(&msg, &self.link.tx) {
                    if kind != "voice.speech" {
                        self.voice_auto = false;
                        self.voice_route = None;
                    }
                    self.cancel();
                    if kind == "voice.speech" && self.voice.has_input() {
                        s.listen(t)
                    } else {
                        s.interrupt(t)
                    }
                } else if kind == "voice.error" && s.agent.listening {
                    s.interrupt(t)
                } else if kind == "voice.level" {
                    s.agent.signal(Event::Audio, t)
                } else if kind == "voice.partial" {
                    s.agent.signal(Event::Partial(self.voice.hint()), t)
                } else if kind == "voice.final" && !final_before && self.voice.has_final() {
                    s.agent.signal(Event::Final(self.voice.hint()), t);
                    let auto = self.voice_auto
                        && self.voice_route.as_deref() == Some(&self.routing())
                        && self.configured();
                    self.voice_auto = false;
                    self.voice_route = None;
                    if auto && let Some(text) = self.voice.final_instruction() {
                        self.voice.stop(&self.link.tx);
                        self.cancel();
                        s.interrupt(t);
                        self.text = text;
                        self.submit(s, t);
                    }
                } else if kind == "voice.done" || kind == "voice.error" {
                    self.voice_auto = false;
                    self.voice_route = None;
                }
                continue;
            }
            if !self.busy || msg["id"] != self.seq {
                continue;
            }
            let data = &msg["data"];
            if data.get("day").is_some() {
                self.totals = json!({"day":data["day"],"session":data["session"]});
            }
            match kind {
                "stage" => {
                    self.role = match data["role"].as_str() {
                        Some("planner") => "planner",
                        Some("decision") => "decision",
                        Some("vision") => "vision",
                        Some("literal") => "literal",
                        _ => "",
                    };
                    if data["role"] != "literal" {
                        s.agent.signal(Event::Request, t);
                    }
                    if data["role"] == "planner" || data["role"] == "literal" {
                        s.agent.signal(Event::ModelStage, t)
                    }
                    if (data["role"] == "planner" || data["role"] == "literal")
                        && s.agent.flow.is_none()
                        && let Some(id) = self.run
                    {
                        s.reply(id, Some("planning"), t)
                    }
                    continue;
                }
                "observation" => {
                    if self.frame.is_some() && data["frame"].as_u64() == self.frame {
                        s.agent
                            .signal(Event::Vision(self.frame.unwrap_or_default()), t);
                        self.observation = format!(
                            "#{} · {} · {}",
                            data["frame"], data["summary"], data["elements"]
                        );
                    }
                    continue;
                }
                "dispatch" if self.experiment.is_some() => {
                    self.dispatched += 1;
                    continue;
                }
                "metric" => {
                    if data["retry"] == 1
                        && let Some(id) = self.run
                    {
                        s.charge_correction(id);
                    }
                    self.metrics.push(data.clone());
                    continue;
                }
                "delta" => {
                    self.stream.push_str(data["text"].as_str().unwrap_or(""));
                    continue;
                }
                "models" => {
                    if let Some(i) = data["index"].as_u64().filter(|i| *i < 3) {
                        self.profiles[i as usize].caps = data["capabilities"].clone();
                        self.profiles[i as usize].ids =
                            serde_json::from_value(data["models"].clone()).unwrap_or_default();
                        self.status = "connected".into();
                    }
                }
                "saved" => self.status = "saved".into(),
                "proposal" => {
                    if let Some(id) = self.run {
                        s.provider_reply(id, data.clone(), t);
                    }
                }
                "preview" if s.agent.flow.is_none() => {
                    if let Some(id) = self.run {
                        if data["actions"].is_array() {
                            let actions: Vec<String> =
                                serde_json::from_value(data["actions"].clone()).unwrap_or_default();
                            s.plan(id, data["frame"].as_u64(), &actions, t);
                        } else {
                            s.reply(id, data["action"].as_str(), t)
                        }
                    }
                }
                _ => {
                    self.status = data["code"].as_str().unwrap_or("invalid").into();
                    self.http_status = data["http_status"]
                        .as_u64()
                        .filter(|code| (400..=599).contains(code));
                    if let Some(id) = self.run {
                        if s.agent.flow.is_some() {
                            s.dynamic_provider_error(id, &self.status, t);
                        } else {
                            s.agent.error(t);
                            s.reply(id, None, t);
                        }
                    }
                }
            }
            self.busy = false;
            self.run = None;
        }
        self.dispatch(s, t);
    }
    pub fn text_routes(&self) -> String {
        self.profiles[..2]
            .iter()
            .map(|p| format!("{} {} {}", SERVICES[p.service].0, p.model, p.url))
            .collect::<Vec<_>>()
            .join(" / ")
    }
    pub fn routes(&self) -> String {
        self.profiles
            .iter()
            .map(|p| format!("{} {}", SERVICES[p.service].0, p.model))
            .collect::<Vec<_>>()
            .join("  /  ")
    }
    pub fn measured(&self) -> String {
        self.metrics
            .iter()
            .map(|m| format!("{} {} ms", m["role"], value(&m["ms"])))
            .collect::<Vec<_>>()
            .join(" · ")
    }
    pub fn notice(&self, th: bool) -> &'static str {
        let pair = match self.status.as_str() {
            "profiles" => (
                "Select two AI profiles. Fixture is for demos only.",
                "เลือกโมเดลสองตัวในหน้าโปรไฟล์ AI ตัวอย่างใช้สำหรับเดโมเท่านั้น",
            ),
            "context" => (
                "Context limit reached. Shorten the task or increase the limit.",
                "ข้อมูลเกินขีดจำกัด ลดความยาวหรือเพิ่มเพดาน",
            ),
            "duplicate" => (
                "Duplicate request. Wait before sending again.",
                "คำขอซ้ำ รอก่อนส่งใหม่",
            ),
            "auth" => ("Key rejected. Check credentials.", "ตรวจสอบคีย์อีกครั้ง"),
            "vision" => (
                "Vision support missing. Verify the vision profile.",
                "ตรวจสอบว่าโมเดลรองรับภาพ",
            ),
            "local" => (
                "Local only blocks this destination.",
                "โหมดในเครื่องปิดกั้นปลายทางนี้",
            ),
            "endpoint" => ("Use HTTPS or numeric loopback.", "ใช้ HTTPS หรือ 127.0.0.1"),
            "connected" => ("Model list received.", "ได้รับรายการโมเดลแล้ว"),
            "saved" => ("Windows vault updated.", "บันทึกใน Windows แล้ว"),
            "vault" => ("Windows vault unavailable.", "ไม่พบที่เก็บคีย์ Windows"),
            "model" => ("Check model ID and API path.", "ตรวจสอบชื่อโมเดลและที่อยู่"),
            "rate" => ("Rate limited. Wait before retrying.", "คำขอมากเกินไป กรุณารอ"),
            "pricing" => (
                "Budget needs known prices and usage.",
                "ต้องทราบราคาและการใช้งาน",
            ),
            "limit" => ("Daily limit reached.", "ถึงขีดจำกัดรายวัน"),
            "denied" => ("Decision rejected the task.", "โมเดลปฏิเสธงาน"),
            "transport" => ("Connection to provider failed.", "เชื่อมต่อผู้ให้บริการไม่ได้"),
            "http" => (
                "Provider returned an HTTP error.",
                "ผู้ให้บริการตอบข้อผิดพลาด HTTP",
            ),
            "json" => (
                "Model reply was not valid JSON.",
                "คำตอบของโมเดลไม่ใช่ JSON ที่ถูกต้อง",
            ),
            "schema" => (
                "Model reply did not match the action schema.",
                "คำตอบไม่ตรงโครงสร้างคำสั่ง",
            ),
            "truncated" => ("Model reply was cut short.", "คำตอบของโมเดลถูกตัดก่อนจบ"),
            "timeout" => ("Timed out. Check the server.", "หมดเวลา ตรวจสอบเซิร์ฟเวอร์"),
            "invalid" => (
                "Invalid output. Simulation blocked.",
                "ข้อมูลไม่ถูกต้อง หยุดการจำลอง",
            ),
            "" => ("", ""),
            _ => (
                "Request failed. Check endpoint and model support.",
                "ตรวจสอบปลายทางและโมเดล",
            ),
        };
        if th { pair.1 } else { pair.0 }
    }
    pub fn panel(
        &mut self,
        ui: &mut Ui,
        s: &mut Session,
        t: f64,
        th: bool,
        settings: bool,
        screen: &mut crate::screen::Screen,
    ) {
        let l = |en, thai| if th { thai } else { en };
        ui.label(self.notice(th));
        if !self.online {
            ui.label(l(
                "Brain offline. Check port 18765 and restore the complete runtime folder.",
                "ตรวจสอบโฟลเดอร์ runtime และพอร์ต 18765",
            ));
            if ui.button(l("Retry connection", "ลองเชื่อมต่ออีกครั้ง")).clicked()
            {
                let _ = self.link.tx.send(json!({"type":"retry"}));
            }
        }
        if self.busy && ui.button(l("Cancel request", "ยกเลิกคำขอ")).clicked() {
            self.cancel();
            s.stop_from(freefall_demo::dynamic::StopSource::StopButton, t)
        }
        if settings {
            ui.add_enabled_ui(!self.busy && !s.active(), |ui| {
                if ui
                    .checkbox(
                        &mut self.local,
                        l("Local only · block remote endpoints", "เฉพาะในเครื่อง"),
                    )
                    .changed()
                {
                    self.voice_auto = false;
                    self.voice_route = None;
                    self.voice.stop(&self.link.tx)
                }
                for i in 0..3 {
                    ui.separator();
                    let p = &mut self.profiles[i];
                    ui.strong(if i == 2 {
                        l("Vision · reviewed image only", "ภาพที่ตรวจแล้ว")
                    } else if i == 0 {
                        l("Decision", "ตัดสินใจ")
                    } else {
                        l("Planner", "วางแผน")
                    });
                    let old = p.service;
                    ComboBox::from_id_salt(i)
                        .selected_text(SERVICES[old].0)
                        .show_ui(ui, |ui| {
                            for (j, (name, _)) in SERVICES.iter().enumerate() {
                                ui.selectable_value(&mut p.service, j, *name);
                            }
                        });
                    if p.service != old {
                        *p = Profile {
                            service: p.service,
                            url: SERVICES[p.service].1.into(),
                            ..Default::default()
                        }
                    }
                    if p.service == 0 {
                        continue;
                    }
                    ui.horizontal(|ui| {
                        ui.label("API URL");
                        if ui.text_edit_singleline(&mut p.url).changed() {
                            p.key.clear();
                            p.ids.clear();
                            p.caps = Value::Null;
                            p.verified = false;
                        }
                    });
                    let old_model = p.model.clone();
                    ui.horizontal(|ui| {
                        ui.label(l("Model ID", "ชื่อโมเดล"));
                        ui.text_edit_singleline(&mut p.model);
                        ComboBox::from_id_salt(("ids", i))
                            .selected_text(l("Models", "โมเดล"))
                            .show_ui(ui, |ui| {
                                for id in &p.ids {
                                    ui.selectable_value(&mut p.model, id.clone(), id);
                                }
                            });
                    });
                    ui.horizontal(|ui| {
                        ui.label(l(
                            "USD / 1M tokens · in / out (0 = Unknown)",
                            "ราคา USD ต่อล้านโทเคน เข้า / ออก",
                        ));
                        for rate in [&mut p.input, &mut p.output] {
                            ui.add(DragValue::new(rate).range(0.0..=100000.).speed(0.01));
                        }
                    });
                    if p.model != old_model {
                        p.verified = false
                    }
                    if i == 2 {
                        match p.caps[&p.model].as_str() {
                            Some("vision") => {
                                ui.label(l("Image input advertised", "รองรับภาพ"));
                            }
                            Some("text") => {
                                ui.label(l("Text only · blocked", "เฉพาะข้อความ"));
                            }
                            _ => {
                                ui.checkbox(
                                    &mut p.verified,
                                    l(
                                        "Metadata unknown · I verified image support",
                                        "ยืนยันว่าโมเดลรับภาพได้",
                                    ),
                                );
                            }
                        }
                    }
                    let mut op = None;
                    ui.horizontal_wrapped(|ui| {
                        ui.add(
                            TextEdit::singleline(&mut p.key)
                                .password(true)
                                .hint_text("API key"),
                        );
                        if ui
                            .add_enabled(
                                self.online && !p.key.is_empty(),
                                Button::new(l("Save key", "บันทึกคีย์")),
                            )
                            .clicked()
                        {
                            op = Some("save")
                        }
                        if ui
                            .add_enabled(self.online, Button::new(l("Remove key", "ลบคีย์")))
                            .clicked()
                        {
                            p.key.clear();
                            op = Some("save")
                        }
                        if ui
                            .add_enabled(
                                self.online,
                                Button::new(l("Test connection", "ทดสอบการเชื่อมต่อ")),
                            )
                            .clicked()
                        {
                            op = Some("test")
                        }
                    });
                    if let Some(op) = op {
                        self.send(op, i, None);
                        break;
                    }
                }
                ui.horizontal_wrapped(|ui| {
                    ui.label(l(
                        "Daily model requests / estimated USD (0 = no cost cap)",
                        "คำขอต่อวัน / งบ USD (0 ไม่จำกัดงบ)",
                    ));
                    ui.add(DragValue::new(&mut self.limit).range(0..=100000));
                    ui.add(
                        DragValue::new(&mut self.cap)
                            .range(0.0..=100000.)
                            .speed(0.01),
                    );
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label(l("Requests per task", "คำขอต่องาน"));
                    ui.add(DragValue::new(&mut self.request_limit).range(0..=16));
                    ui.label(l("Minimum interval (ms)", "ช่วงต่ำสุด (ms)"));
                    ui.add(DragValue::new(&mut self.interval_ms).range(100..=5000));
                });
            });
            return;
        }
        ui.label(l(
            "Instruction recipients · decision then planner",
            "ผู้รับคำสั่ง · ตัดสินใจแล้ววางแผน",
        ));
        for p in &self.profiles[..2] {
            ui.monospace(format!("{}  {}  {}", SERVICES[p.service].0, p.url, p.model));
        }
        if s.active()
            && s.agent.flow.is_some()
            && ui
                .button(l("Cancel and revise instruction", "ยกเลิกและแก้คำสั่ง"))
                .clicked()
        {
            self.cancel();
            s.interrupt(t);
        }
        ui.add_enabled_ui(
            !s.active()
                && !self.busy
                && s.policy.profile == freefall_demo::desktop::Profile::Simulation,
            |ui| {
                ui.add(
                    TextEdit::multiline(&mut self.text)
                        .desired_rows(2)
                        .desired_width(f32::INFINITY)
                        .hint_text(l(
                            "Enter a task in Thai or English",
                            "ป้อนคำสั่งภาษาไทยหรืออังกฤษ",
                        )),
                );
                ui.horizontal_wrapped(|ui|{
                      ui.label(l("Request cap · from Editor use 4+ for one header style, 5+ for two","เพดานคำขอ · จาก Editor จัดหัวตารางหนึ่งรูปแบบใช้ 4 ขึ้นไป สองรูปแบบใช้ 5 ขึ้นไป"));
                    ui.add(DragValue::new(&mut self.request_limit).range(0..=16));
                });
                if self.profiles[1].service==1{
                    if self.planner_mode=="H" && !self.local {
                        ui.label(l("Hybrid requires Local only in AI profiles","โหมดผสมต้องเปิดเฉพาะในเครื่องในโปรไฟล์ AI"));
                    }
                    ui.horizontal_wrapped(|ui|{
                        ui.label(l("Ollama planner · this session","Ollama Planner · รอบนี้"));
                        for (code,label) in [("C","C · Standard"),("D","D · Flat"),("P","P · Draft & controls (test)"),("H",l("H · Hybrid (test)","H · ผสม (ทดสอบ)"))]{
                            ui.selectable_value(&mut self.planner_mode,code.to_owned(),label);
                        }
                    });
                }
                if !self.configured(){
                    ui.label(l("Choose a decision and planner model in AI profiles. Scripted demos stay in Overview and Real-time agent.","เลือกสองโมเดลในโปรไฟล์ AI เดโมตามบทอยู่ที่ภาพรวมและเอเจนต์"));
                }
                if ui
                    .add_enabled(
                        self.configured() && self.online && !self.text.trim().is_empty(),
                        Button::new(l("Send text only", "ส่งข้อความเท่านั้น")),
                    )
                    .clicked()
                {
                    self.submit(s,t);
                }
            },
        );
        let demo_only = self.profiles.iter().all(|p| p.service == 0);
        if demo_only {
            ui.separator();
            ui.label(l(
                "Offline drill · ignores the text box",
                "เดโมตามบท · ไม่ใช้ข้อความที่ป้อน",
            ));
            ui.add_enabled_ui(
                self.online
                    && !s.active()
                    && !self.busy
                    && s.policy.profile == freefall_demo::desktop::Profile::Simulation,
                |ui| {
                    ui.horizontal_wrapped(|ui| {
                        for (i, name) in [
                            "Notes",
                            "Hello",
                            "Documents",
                            "Draft",
                            l("Four steps", "สี่ขั้น"),
                        ]
                        .iter()
                        .enumerate()
                        {
                            ui.selectable_value(&mut self.demo, i, *name);
                        }
                        if ui.button(l("Run drill", "เริ่มเดโม")).clicked() {
                            self.clear_frame();
                            if s.start_agent("Offline fixture drill", t) {
                                self.run = Some(s.id());
                                self.send("run", 0, None);
                            }
                        }
                    });
                },
            );
        }
        if screen.frozen
            && let Some(f) = &screen.frame
        {
            let p = &self.profiles[2];
            ui.separator();
            ui.label(l(
                "Image recipient · layout also goes to both text profiles above",
                "ผู้รับภาพ · ข้อมูลที่อ่านได้จะส่งไปทั้งสองโมเดลด้านบน",
            ));
            ui.monospace(format!("{} {} {}", SERVICES[p.service].0, p.url, p.model));
            ui.add(Image::new(&f.texture).max_size(vec2(ui.available_width(), 250.)));
            let allow = s.policy.profile == freefall_demo::desktop::Profile::Simulation
                && self.online
                && !self.busy
                && !s.active()
                && (demo_only
                    || self.configured() && p.service != 0 && !self.text.trim().is_empty())
                && screen.ready();
            if ui
                .add_enabled(
                    allow,
                    Button::new(format!(
                        "{} #{}",
                        if demo_only {
                            l(
                                "Run local drill with this JPEG once",
                                "เดโมในเครื่องด้วยภาพนี้ครั้งเดียว",
                            )
                        } else {
                            l("Approve & send this JPEG once", "อนุญาตส่งภาพนี้ครั้งเดียว")
                        },
                        f.id
                    )),
                )
                .clicked()
            {
                if !(if demo_only {
                    s.start_agent("Offline fixture drill", t)
                } else {
                    s.start_dynamic(&self.text, t)
                }) {
                    self.status = "invalid".into();
                    return;
                }
                self.observation.clear();
                self.frame = Some(f.id);
                self.image = Some(
                    json!({"id":f.id,"size":f.size,"jpeg":base64::engine::general_purpose::STANDARD.encode(&f.jpeg)}),
                );
                s.bind_frame(f.id);
                if demo_only {
                    self.run = Some(s.id());
                    self.send("run", 0, None)
                } else {
                    self.dispatch(s, t);
                }
                screen.sent();
            }
        }
        if let Some(flow) = &s.agent.flow {
            ui.separator();
            ui.strong(l(
                "Virtual workspace · this objective only",
                "พื้นที่จำลองเฉพาะงานนี้",
            ));
            ui.label(format!(
                "{} · {}   |   {:?} · #{}",
                l("Verified actions", "ขั้นที่ตรวจแล้ว"),
                flow.verified.len(),
                flow.world.focus,
                flow.world.revision
            ));
            if let Some(source) = flow.stop_source {
                ui.label(format!("{} · {source:?}", l("Stop source", "ที่มาของการหยุด")));
            }
            for event in &flow.trace {
                if let Some(cause) = event["reobserve"].as_str() {
                    ui.small(format!("{} · {cause}", l("Re-observe", "ตรวจสถานะซ้ำ")));
                }
            }
            if let Some(issue) = s.agent.issue {
                let reason = match (issue, flow.rejected_operation) {
                    ("unrelated", Some(_)) => l(
                        "Proposal does not match the objective",
                        "ข้อเสนอไม่ตรงกับเป้าหมาย",
                    ),
                    ("prerequisite", _) => l(
                        "Operation requires a different workspace state",
                        "สถานะพื้นที่จำลองยังไม่พร้อมสำหรับคำสั่งนี้",
                    ),
                    ("approval_timeout", _) => l("Approval expired", "หมดเวลาอนุมัติ"),
                    ("unverified", _) => l("Verification failed", "ตรวจสอบผลไม่ผ่าน"),
                    ("schema", _) => l("Invalid action schema", "โครงสร้างคำสั่งไม่ถูกต้อง"),
                    ("unrelated", None) => l(
                        "Objective unsupported or unclear",
                        "ยังไม่รองรับหรือเป้าหมายไม่ชัดเจน",
                    ),
                    ("no_progress", _) => l(
                        "Operation repeats an already verified result",
                        "คำสั่งซ้ำผลที่ตรวจสอบแล้ว",
                    ),
                    _ => issue,
                };
                let stopped = l("Stopped safely", "หยุดเพื่อความปลอดภัย");
                let message = match flow.rejected_operation {
                    Some(op) => format!("{stopped} · {reason} ({op})"),
                    None => format!("{stopped} · {reason}"),
                };
                ui.colored_label(Color32::ORANGE, message);
            }
            if flow.stage == freefall_demo::dynamic::Stage::Unsupported {
                ui.label(l(
                    "Unsupported or declined by model",
                    "โมเดลไม่รองรับหรือปฏิเสธงาน",
                ));
            }
            if let Some(code) = self.http_status.filter(|_| s.agent.issue == Some("http")) {
                ui.label(format!("HTTP {code}"));
            }
            ui.monospace(format!(
                "{} {} ms · {} {} μs · {} {} μs",
                l("Approved wait", "เวลารออนุมัติ"),
                flow.approval_ms,
                l("Apply", "จำลองคำสั่ง"),
                flow.apply_us,
                l("Verify", "ตรวจผล"),
                flow.verification_us
            ));
            let w = &flow.world;
            ui.label(format!("{}  /  {}", w.paragraphs[0], w.paragraphs[1]));
            ui.label(format!("{}   {:?}   ·   {:?}", w.folder, w.files, w.range));
            ui.horizontal_wrapped(|ui| {
                for (id, c) in &w.grid {
                    let mut label = RichText::new(format!("{id}  {}", c.value));
                    if c.styles.contains(&freefall_demo::workspace::Style::Bold) {
                        label = label.strong()
                    }
                    if c.styles.contains(&freefall_demo::workspace::Style::Blue) {
                        label = label
                            .background_color(Color32::DARK_BLUE)
                            .color(Color32::WHITE)
                    }
                    ui.label(label);
                }
            });
            if flow.goal.goals.len() == 2
                && matches!(
                    flow.goal.goals.first(),
                    Some(freefall_demo::workspace::Op::Edit { .. })
                )
            {
                ui.label(l(
                    "Blank report template only · no meeting details supplied",
                    "โครงรายงานเปล่าเท่านั้น ยังไม่มีรายละเอียดประชุม",
                ));
            }
            if let Some(text) = flow.verified_editor_text()
                && ui
                    .button(l("Copy verified editor text", "คัดลอกข้อความที่ตรวจสอบแล้ว"))
                    .clicked()
            {
                ui.ctx().copy_text(text);
            }
            for item in &flow.verified {
                use freefall_demo::workspace::Op;
                let description = match item {
                    Op::Write { text } => format!("Write · {text}"),
                    Op::Edit { paragraph, text } => format!("Edit {paragraph} · {text}"),
                    _ => format!("{item:?}"),
                };
                ui.label(format!("{} · {description}", l("Verified", "ตรวจแล้ว")));
            }
        }
        if !self.observation.is_empty() {
            ui.label(l("Untrusted observation", "ข้อมูลจากภาพที่ยังไม่ยืนยัน"));
            ui.label(&self.observation);
        }
        for (i, p) in s.finished.iter().enumerate() {
            let pair = super::effect(*p);
            ui.label(format!("{}  {}", i + 1, l(pair.0, pair.1)));
        }
        ui.separator();
        ui.label(l(
            "Simulation · only complete validated proposals are shown",
            "จำลองเฉพาะข้อเสนอที่ตรวจแล้ว",
        ));
        ui.monospace(&self.stream);
        ui.label(l(
            "Measured · headers / first token / total ms   |   reported tokens   |   estimated USD",
            "เวลา ms · เริ่ม / โทเคนแรก / รวม | โทเคน | ราคาโดยประมาณ",
        ));
        for m in &self.metrics {
            if let Some(diag) = m.get("diagnostic") {
                ui.small(format!("{} · retry {}", diag, m["retry"]));
            }
            ui.monospace(format!(
                "{}  {} / {} / {}   |   {} + {}   |   ${}",
                m["role"],
                value(&m["headers"]),
                value(&m["first"]),
                value(&m["ms"]),
                value(&m["input"]),
                value(&m["output"]),
                value(&m["usd"])
            ));
        }
        for k in ["session", "day"] {
            let m = &self.totals[k];
            ui.monospace(format!(
                "{}  {} requests  /  {} tokens  /  ${}",
                k,
                value(&m["requests"]),
                value(&m["tokens"]),
                value(&m["usd"])
            ));
        }
        if let Some(p) = s.desktop() {
            ui.strong(if th {
                super::effect(p).1
            } else {
                super::effect(p).0
            });
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn never_serialize_secrets() {
        let p = Profile {
            key: "private-test-value".into(),
            ..Default::default()
        };
        assert!(
            !serde_json::to_string(&p)
                .unwrap()
                .contains("private-test-value")
        );
    }
}

#[cfg(test)]
mod integration;
