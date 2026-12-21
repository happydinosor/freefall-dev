use eframe::egui::*;
use freefall_demo::{Session, link::Link};
use serde_json::{Value, json};

const SERVICES: [(&str, &str); 8] = [
    ("Fixture", ""),
    ("Ollama", "http://127.0.0.1:11434/v1"),
    ("LM Studio", "http://127.0.0.1:1234/v1"),
    ("OpenAI", "https://api.openai.com/v1"),
    ("Anthropic", "https://api.anthropic.com/v1"),
    ("Gemini", "https://generativelanguage.googleapis.com/v1beta"),
    ("OpenRouter", "https://openrouter.ai/api/v1"),
    ("Custom", ""),
];
#[derive(Default)]
struct Profile {
    service: usize,
    url: String,
    model: String,
    key: String,
    ids: Vec<String>,
    input: f64,
    output: f64,
}
impl Profile {
    fn wire(&self) -> Value {
        json!({"name":SERVICES[self.service].0,"url":self.url,"model":self.model,"in":self.input,"out":self.output})
    }
}
pub struct Brain {
    link: Link,
    pub online: bool,
    pub busy: bool,
    seq: u64,
    run: Option<u64>,
    profiles: [Profile; 2],
    local: bool,
    text: String,
    fixture: usize,
    limit: u32,
    cap: f64,
    status: String,
    pub stream: String,
    metrics: Vec<Value>,
    totals: Value,
}
impl Default for Brain {
    fn default() -> Self {
        Self {
            link: Link::default(),
            online: false,
            busy: false,
            seq: 0,
            run: None,
            profiles: Default::default(),
            local: true,
            text: String::new(),
            fixture: 0,
            limit: 50,
            cap: 0.,
            status: String::new(),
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
    fn send(&mut self, op: &str, index: usize) {
        self.seq += 1;
        self.busy = true;
        self.status.clear();
        let mut data = json!({"op":op,"local":self.local,"profiles":self.profiles.each_ref().map(Profile::wire),"index":index});
        if op == "save" {
            data["key"] = json!(std::mem::take(&mut self.profiles[index].key))
        }
        if op == "run" {
            self.stream.clear();
            self.metrics.clear();
            data["text"] = json!(self.text);
            data["fixture"] = json!(self.fixture);
            data["limits"] = json!({"requests":self.limit,"usd":self.cap});
        }
        let _ = self
            .link
            .tx
            .send(json!({"type":"input.text.append","id":self.seq,"data":data}));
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
    pub fn poll(&mut self, s: &mut Session, t: f64) {
        if self.run.is_some() && !s.active() {
            self.cancel()
        }
        while let Ok(msg) = self.link.rx.try_recv() {
            let kind = msg["type"].as_str().unwrap_or("");
            if kind == "pong" {
                self.online = true;
                continue;
            }
            if kind == "starting" {
                continue;
            }
            if kind == "offline" {
                self.online = false;
                if let Some(id) = self.run {
                    s.reply(id, None, t)
                }
                self.cancel();
                continue;
            }
            if !self.busy || msg["id"] != self.seq {
                continue;
            }
            let data = &msg["data"];
            self.totals = data.clone();
            match kind {
                "stage" => {
                    if data["role"] == "planner"
                        && let Some(id) = self.run
                    {
                        s.reply(id, Some("planning"), t)
                    }
                    continue;
                }
                "metric" => {
                    self.metrics.push(data.clone());
                    continue;
                }
                "delta" => {
                    self.stream.push_str(data["text"].as_str().unwrap_or(""));
                    continue;
                }
                "models" => {
                    if let Some(i) = data["index"].as_u64() {
                        self.profiles[i as usize].ids =
                            serde_json::from_value(data["models"].clone()).unwrap_or_default();
                        self.status = "connected".into();
                    }
                }
                "saved" => self.status = "saved".into(),
                "preview" => {
                    if let Some(id) = self.run {
                        s.reply(id, data["action"].as_str(), t)
                    }
                }
                _ => {
                    self.status = data["code"].as_str().unwrap_or("invalid").into();
                    if let Some(id) = self.run {
                        s.reply(id, None, t)
                    }
                }
            }
            self.busy = false;
            self.run = None;
        }
    }
    pub fn notice(&self, th: bool) -> &'static str {
        let pair = match self.status.as_str() {
            "auth" => ("Key rejected. Check credentials.", "ตรวจสอบคีย์อีกครั้ง"),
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
    pub fn panel(&mut self, ui: &mut Ui, s: &mut Session, t: f64, th: bool, settings: bool) {
        let l = |en, thai| if th { thai } else { en };
        ui.label(self.notice(th));
        if !self.online {
            ui.label(l(
                "Waiting for Python. Check setup and port 18765. Retrying automatically.",
                "รอ Python ตรวจสอบการติดตั้งและพอร์ต 18765",
            ));
        }
        if self.busy && ui.button(l("Cancel request", "ยกเลิกคำขอ")).clicked() {
            self.cancel();
            s.stop(t)
        }
        if settings {
            ui.add_enabled_ui(!self.busy && !s.active(), |ui| {
                ui.checkbox(
                    &mut self.local,
                    l("Local only · block remote endpoints", "เฉพาะในเครื่อง"),
                );
                for i in 0..2 {
                    ui.separator();
                    let p = &mut self.profiles[i];
                    ui.strong(if i == 0 {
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
                        }
                    });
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
                        self.send(op, i);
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
            });
            return;
        }
        ui.label(l(
            "Instruction recipients · decision then planner",
            "ผู้รับคำสั่ง · ตัดสินใจแล้ววางแผน",
        ));
        for p in &self.profiles {
            ui.monospace(format!("{}  {}  {}", SERVICES[p.service].0, p.url, p.model));
        }
        ui.add_enabled_ui(!s.active() && !self.busy, |ui| {
            ui.add(
                TextEdit::multiline(&mut self.text)
                    .desired_rows(2)
                    .desired_width(f32::INFINITY)
                    .hint_text(l(
                        "Enter a task in Thai or English",
                        "ป้อนคำสั่งภาษาไทยหรืออังกฤษ",
                    )),
            );
            if self.profiles[1].service == 0 {
                ui.label(l("Fixture output (scripted)", "ผลจำลองที่กำหนดไว้"));
                ui.horizontal_wrapped(|ui| {
                    for (i, name) in ["Notes", "Hello", "Documents", "Draft"].iter().enumerate() {
                        ui.selectable_value(&mut self.fixture, i, *name);
                    }
                });
            }
            if ui
                .add_enabled(
                    self.online && !self.text.trim().is_empty(),
                    Button::new(l("Send to listed profiles", "ส่งไปยังโมเดลข้างต้น")),
                )
                .clicked()
            {
                s.start_ai(t);
                self.run = Some(s.id());
                self.send("run", 0);
            }
        });
        ui.separator();
        ui.label(l(
            "Planner stream · validated prefixes",
            "ผลลัพธ์จากโมเดลวางแผน",
        ));
        ui.monospace(&self.stream);
        ui.label(l(
            "Measured · headers / first token / total ms   |   reported tokens   |   estimated USD",
            "เวลา ms · เริ่ม / โทเคนแรก / รวม | โทเคน | ราคาโดยประมาณ",
        ));
        for m in &self.metrics {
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
