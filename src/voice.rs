use eframe::egui::*;
use serde_json::{Value, json};
use std::time::UNIX_EPOCH;

use freefall_demo::link::Outbox as Tx;
fn now() -> f64 {
    UNIX_EPOCH.elapsed().unwrap_or_default().as_secs_f64()
}

#[derive(Default)]
pub struct Voice {
    pub(super) serial: bool,
    pub(super) capacity: usize,
    id: u64,
    segment: u64,
    pub(super) busy: String,
    error: String,
    partial: String,
    draft: String,
    final_at: f64,
    devices: Vec<Value>,
    voices: Vec<Value>,
    device: usize,
    voice: usize,
    source: usize,
    engine: usize,
    language: usize,
    rate: usize,
    pub(super) interval: f32,
    mic: bool,
    consent: bool,
    cloud: bool,
    hands: bool,
    holding: bool,
    pulse: f64,
    tts: bool,
    path: String,
    model: String,
    url: String,
    sample: String,
    volume: i32,
    speed: i32,
    db: i64,
    pub(super) depth: u64,
    pub(super) ms: u64,
    pub(super) report: Value,
    exported: Option<bool>,
}
fn suggestion(text: &str) -> Option<&'static str> {
    let s = text.to_lowercase();
    if s.contains("notes") || s.contains("โน้ต") {
        Some("open:notes")
    } else if s.contains("hello") || s.contains("สวัสดี") {
        Some("type:hello")
    } else if s.contains("documents") || s.contains("เอกสาร") {
        Some("go:documents")
    } else {
        None
    }
}
pub(super) fn complete(text: &str) -> bool {
    let s = text.trim().to_lowercase();
    let Some(body) = s
        .strip_prefix("freefall ")
        .or_else(|| s.strip_prefix("ฟรีฟอล "))
    else {
        return false;
    };
    let body = body.trim();
    body.chars().count() >= 4
        && ![
            "open",
            "type",
            "send",
            "เปิด",
            "ส่ง",
            "พิมพ์",
            "and",
            "แล้ว",
            "...",
            "…",
        ]
        .iter()
        .any(|w| body.ends_with(w))
}
impl Voice {
    pub fn has_final(&self) -> bool {
        self.final_at > 0.
    }
    pub fn final_instruction(&self) -> Option<String> {
        (self.has_final() && now() - self.final_at < 30. && complete(&self.draft))
            .then(|| self.draft.clone())
    }
    pub fn label(&self, th: bool) -> Option<&'static str> {
        let pair = if self.has_final() && now() - self.final_at >= 30. {
            ("Review expired · record again", "หมดเวลาตรวจ · เริ่มใหม่")
        } else if self.has_final() {
            (
                "Final received · awaiting review",
                "ข้อความสุดท้าย · รอตรวจสอบ",
            )
        } else if !self.partial.is_empty() {
            ("Partial transcript", "ข้อความชั่วคราว")
        } else if self.busy == "listen" {
            ("Listening", "กำลังฟัง")
        } else {
            return None;
        };
        Some(if th { pair.1 } else { pair.0 })
    }
    pub fn current(&self, v: &Value) -> bool {
        !self.busy.is_empty() && v["id"] == self.id
    }
    pub fn has_input(&self) -> bool {
        self.busy == "listen" || self.final_at > 0.
    }
    pub fn can_speak(&self) -> bool {
        self.tts && !self.voices.is_empty() && self.busy.is_empty()
    }
    pub fn speak_result(&mut self, tx: &Tx, text: &str) {
        if !self.can_speak() {
            return;
        }
        let sample = std::mem::replace(&mut self.sample, text.to_owned());
        self.start(tx, "speak", true);
        self.sample = sample;
    }
    pub fn speaking(&self) -> bool {
        self.busy == "speak"
    }
    pub fn hint(&self) -> Option<freefall_demo::Preview> {
        use freefall_demo::Preview::*;
        match suggestion(if self.draft.is_empty() {
            &self.partial
        } else {
            &self.draft
        }) {
            Some("open:notes") => Some(Notes),
            Some("type:hello") => Some(Greeting),
            Some("go:documents") => Some(Documents),
            _ => None,
        }
    }
    pub fn new() -> Self {
        Self {
            interval: 0.6,
            capacity: 25,
            volume: 50,
            model: "whisper-1".into(),
            sample: "Hello · สวัสดี".into(),
            url: "http://127.0.0.1:8080/v1".into(),
            ..Default::default()
        }
    }
    fn clear(&mut self) {
        self.partial.clear();
        self.draft.clear();
        self.final_at = 0.;
        self.ms = 0;
    }
    pub fn stop(&mut self, tx: &Tx) {
        if self.id != 0 {
            let _ = tx.send(json!({"type":"voice.stop","id":self.id,"data":{}}));
        }
        self.reset();
    }
    pub fn reset(&mut self) {
        self.id += 1;
        self.busy.clear();
        self.clear();
        self.holding = false;
        self.cloud = false;
        self.consent = false;
    }
    pub(super) fn probe(&mut self, tx: &Tx, probe: &str) -> Option<u64> {
        if !self.busy.is_empty() {
            return None;
        }
        self.id += 1;
        self.report = Value::Null;
        self.error.clear();
        self.exported = None;
        tx.send(json!({"type":"voice.start","id":self.id,"data":{"op":"diagnostics","probe":probe,"serial":true}})).ok()?;
        self.busy = "diagnostics".into();
        Some(self.id)
    }
    pub(super) fn generation(&self) -> u64 {
        self.id
    }
    pub(super) fn start(&mut self, tx: &Tx, op: &str, local: bool) {
        if !self.busy.is_empty() {
            return;
        }
        self.id += 1;
        self.segment = 0;
        self.busy = op.into();
        self.error.clear();
        let mut c = json!({"op":op});
        match op {
            "listen" => {
                self.clear();
                self.db = -96;
                self.depth = 0;
                self.holding = self.source == 2 && !self.hands;
                c = json!({"op":op,"source":(["tone","file","mic"][self.source]),"path":self.path,"local":local,
 "engine":(["fixture","local","faster","cloud"][self.engine]),"mic":self.mic,"device":self.devices.get(self.device),"rate":([16000,24000,44100,48000][self.rate]),
 "capacity":self.capacity,"interval":self.interval,"model":self.model,"url":self.url,"language":(["auto","th","en"][self.language]),
 "consent":self.consent,"cloudConsent":self.cloud,"hands":self.source==2&&self.hands});
                self.consent = false;
                self.cloud = false;
            }
            "voices" | "speak" => {
                c = json!({"op":op,"tts":self.tts,"voice":self.voice,"volume":self.volume,"speed":self.speed,"sample":self.sample})
            }
            "diagnostics" => {
                self.report = Value::Null;
                self.exported = None;
            }
            "devices" => self.devices.clear(),
            _ => return,
        }
        c["serial"] = json!(self.serial);
        let _ = tx.send(json!({"type":"voice.start","id":self.id,"data":c}));
    }
    pub fn event(&mut self, v: &Value, tx: &Tx) -> bool {
        if self.busy.is_empty() || v["id"] != self.id {
            return false;
        }
        let kind = v["type"].as_str().unwrap_or_default();
        if (now() - v["ts"].as_f64().unwrap_or_default()).abs() > 3. {
            self.stop(tx);
            self.error = "stale".into();
            return true;
        }
        let d = &v["data"];
        let seq = d["segment"].as_u64().unwrap_or_default();
        match kind {
            "voice.error" => {
                self.stop(tx);
                self.error = d["code"].as_str().unwrap_or("provider").into();
            }
            "voice.done" => {
                self.busy.clear();
                self.holding = false;
                self.partial.clear();
            }
            "voice.devices" => {
                self.devices = d["items"].as_array().cloned().unwrap_or_default();
                self.device = 0;
                if self.devices.is_empty() {
                    self.error = "device".into();
                }
            }
            "voice.voices" => {
                self.voices = d["items"].as_array().cloned().unwrap_or_default();
                self.voice = 0;
            }
            "voice.report" => self.report = d["report"].clone(),
            "voice.level" => {
                self.db = d["db"].as_i64().unwrap_or(-96);
                self.depth = d["depth"].as_u64().unwrap_or_default();
            }
            "voice.speech" if seq > self.segment => {
                self.segment = seq;
                self.clear();
                return true;
            }
            "voice.partial" | "voice.final"
                if seq > 0 && seq == self.segment && self.final_at == 0. =>
            {
                self.ms = d["ms"].as_u64().unwrap_or_default();
                let text = d["text"].as_str().unwrap_or_default().to_owned();
                if kind == "voice.final" {
                    self.partial.clear();
                    self.draft = text;
                    self.final_at = now()
                } else {
                    self.partial = text
                }
            }
            _ => {}
        }
        false
    }
    pub fn banner(&mut self, ui: &mut Ui, tx: &Tx, th: bool) {
        if self.busy.is_empty() {
            return;
        }
        if self.busy == "listen" && self.source == 2 && !ui.input(|i| i.focused) {
            self.stop(tx);
            return;
        }
        if self.busy == "listen" && self.source == 2 && now() - self.pulse > 0.35 {
            self.pulse = now();
            let _ = tx.send(json!({"type":"voice.visible","id":self.id,"data":{}}));
        }
        if self.holding && !ui.input(|i| i.pointer.primary_down() && i.focused) {
            self.holding = false;
            let _ = tx.send(json!({"type":"voice.release","id":self.id,"data":{}}));
        }
        let status = match self.busy.as_str() {
            "listen" if self.source == 2 => {
                if th {
                    "ไมค์ · กำลังฟังหรือถอดเสียง"
                } else {
                    "MIC · Listening / transcribing"
                }
            }
            "listen" => {
                if th {
                    "ถอดเสียง · ปิดไมค์"
                } else {
                    "Transcribing · Mic off"
                }
            }
            "speak" => {
                if th {
                    "กำลังพูด"
                } else {
                    "Speaking"
                }
            }
            _ => {
                if th {
                    "กำลังตรวจสอบ"
                } else {
                    "Checking devices / runtime"
                }
            }
        };
        let scope = if self.busy == "listen" && self.engine == 3 {
            "OpenAI CLOUD"
        } else {
            "LOCAL"
        };
        if ui
            .add(
                Button::new(
                    RichText::new(format!(
                        "{status}   /   {scope}   ·   {}",
                        if th { "หยุด" } else { "Stop" }
                    ))
                    .color(Color32::WHITE),
                )
                .fill(Color32::from_rgb(174, 43, 68)),
            )
            .clicked()
        {
            self.stop(tx)
        }
    }
    pub fn panel(
        &mut self,
        ui: &mut Ui,
        tx: &Tx,
        th: bool,
        local: bool,
        online: bool,
    ) -> (bool, Option<String>) {
        let l = |a, b| if th { b } else { a };
        let mut interrupt = false;
        let mut use_text = None;
        if !online {
            ui.label(l(
                "Brain offline. Restore the runtime folder and restart.",
                "ตรวจสอบโฟลเดอร์ runtime แล้วเปิดใหม่",
            ));
        }
        if self.final_at > 0. && !(0.0..120.).contains(&(now() - self.final_at)) {
            self.clear();
            self.error = "stale".into()
        }
        ui.horizontal_wrapped(|ui| {
            ui.strong(l("Input level", "ระดับเสียง"));
            ui.add(
                ProgressBar::new(((self.db + 90) as f32 / 90.).clamp(0., 1.))
                    .desired_width(140.)
                    .text(if self.busy == "listen" {
                        format!("{} dBFS", self.db)
                    } else {
                        "—".into()
                    }),
            );
            ui.monospace(format!(
                "{} / {}   ·   STT {} ms",
                self.depth, self.capacity, self.ms
            ));
        });
        if !self.error.is_empty() {
            ui.colored_label(Color32::LIGHT_RED,format!("{} · {}",self.error,match self.error.as_str(){
 "device"|"permission"=>l("Check Windows microphone privacy, reconnect, refresh and try 48000 Hz.","ตรวจสอบสิทธิ์ไมค์ เชื่อมใหม่ ค้นหาอีกครั้ง ลอง 48000 Hz"),
 "file"|"silence"=>l("Use a short mono PCM16 WAV with audible speech.","ใช้ WAV โมโน PCM16 สั้นที่มีเสียงพูด"),
 "stale"|"overflow"|"timeout"=>l("Expired or overloaded. Retry a shorter phrase.","หมดเวลาหรืองานเกิน ลองพูดให้สั้นลง"),
 _=>l("Check setup, consent, model, endpoint and credentials. Try Fixture.","ตรวจสอบการติดตั้ง สิทธิ์ โมเดล และคีย์ ลอง Fixture")
 }));
        }
        ui.label(format!("{}   {}", l("Partial", "ชั่วคราว"), self.partial));
        if let Some(hint) = suggestion(&self.partial) {
            ui.weak(format!("{}  {hint}", l("Tentative only", "คาดการณ์เท่านั้น")));
        }
        ui.horizontal_wrapped(|ui| {
            ui.label(l("Final", "ข้อความสุดท้าย"));
            ui.add_enabled(self.final_at > 0., TextEdit::singleline(&mut self.draft));
            if ui
                .add_enabled(
                    self.final_instruction().is_some(),
                    Button::new(l("Submit reviewed final", "ส่งข้อความที่ตรวจแล้ว")),
                )
                .clicked()
            {
                use_text = Some(self.draft.clone());
                self.stop(tx);
                interrupt = true;
            }
        });
        ui.small(l("Correct the final text first. Start with Freefall or ฟรีฟอล and a complete request. Review expires in 30 s.","แก้ข้อความก่อน เริ่มด้วย Freefall หรือ ฟรีฟอล ตามด้วยคำสั่งครบถ้วน ตรวจภายใน 30 วินาที"));
        ui.separator();
        ui.add_enabled_ui(self.busy.is_empty() && online, |ui| {
            ui.horizontal_wrapped(|ui| {
                for (i, name) in [
                    l("Synthetic tone", "เสียงจำลอง"),
                    "WAV",
                    l("Microphone", "ไมโครโฟน"),
                ]
                .iter()
                .enumerate()
                {
                    if ui.selectable_value(&mut self.source, i, *name).changed() {
                        self.consent = false;
                        self.cloud = false;
                    }
                }
                ui.separator();
                for (i, name) in ["Auto", "ไทย", "English"].iter().enumerate() {
                    ui.selectable_value(&mut self.language, i, *name);
                }
            });
            if self.source == 1 {
                ui.label(l(
                    "Local WAV path · mono PCM16 ≤ 20 s",
                    "ไฟล์ WAV ในเครื่อง · โมโน PCM16 ไม่เกิน 20 วินาที",
                ));
                ui.text_edit_singleline(&mut self.path);
            }
            if self.source == 2 {
                ui.checkbox(
                    &mut self.mic,
                    l("Enable WASAPI for this launch", "เปิด WASAPI ครั้งนี้"),
                );
                ui.add_enabled_ui(self.mic, |ui| {
                    if ui.button(l("Refresh inputs", "ค้นหาไมค์")).clicked() {
                        self.start(tx, "devices", local)
                    }
                    for (i, d) in self.devices.iter().enumerate() {
                        ui.radio_value(&mut self.device, i, d["name"].as_str().unwrap_or_default());
                    }
                    ui.horizontal_wrapped(|ui| {
                        for (i, hz) in [16000, 24000, 44100, 48000].iter().enumerate() {
                            ui.selectable_value(&mut self.rate, i, format!("{hz} Hz"));
                        }
                    });
                    ui.checkbox(
                        &mut self.hands,
                        l(
                            "Hands-free · up to 5 minutes, local only",
                            "ฟังต่อเนื่องไม่เกิน 5 นาที ในเครื่องเท่านั้น",
                        ),
                    );
                    ui.checkbox(
                        &mut self.consent,
                        l("Allow recording for this session", "อนุญาตบันทึกครั้งนี้"),
                    );
                });
            }
            ui.horizontal_wrapped(|ui| {
                for (i, name) in ["Fixture", "Whisper HTTP", "faster-whisper", "OpenAI cloud"]
                    .iter()
                    .enumerate()
                {
                    if ui.selectable_value(&mut self.engine, i, *name).changed() {
                        self.cloud = false;
                    }
                }
            });
            if self.engine == 0 {
                ui.small(l(
                    "Scripted transcript · no recognition",
                    "ข้อความจำลอง ไม่ได้รู้จำเสียง",
                ));
            }
            if self.engine == 1 {
                ui.text_edit_singleline(&mut self.url);
            }
            if self.engine != 0 {
                ui.horizontal_wrapped(|ui| {
                    ui.label(if self.engine == 2 {
                        l("Local model folder", "โฟลเดอร์โมเดล")
                    } else {
                        l("Model ID", "ชื่อโมเดล")
                    });
                    ui.text_edit_singleline(&mut self.model);
                });
            }
            if self.engine < 2 {
                ui.add(
                    Slider::new(&mut self.interval, 0.3..=3.)
                        .text(l("Partial interval (s)", "ช่วงเวลา (วินาที)")),
                );
            }
            let cloud = self.engine == 3;
            if cloud {
                if local || self.source == 2 && self.hands {
                    ui.label(l(
                        "Blocked by local-only or hands-free",
                        "ปิดกั้นโดยโหมดในเครื่องหรือฟังต่อเนื่อง",
                    ));
                }
                ui.checkbox(
                    &mut self.cloud,
                    l(
                        "Send this audio to api.openai.com · separate charges, outside text limits",
                        "ส่งเสียงครั้งนี้ไป api.openai.com มีค่าใช้จ่ายแยก",
                    ),
                );
            }
            let push = self.source == 2 && !self.hands;
            let enabled = (self.source != 2
                || self.mic && self.consent && !self.devices.is_empty())
                && (!cloud || self.cloud && !local && !(self.source == 2 && self.hands));
            let b = ui.add_enabled(
                enabled,
                Button::new(if push {
                    l("Hold to talk", "กดค้างเพื่อพูด")
                } else {
                    l("Start transcription", "เริ่มถอดเสียง")
                }),
            );
            if enabled
                && if push {
                    b.is_pointer_button_down_on()
                } else {
                    b.clicked()
                }
            {
                self.start(tx, "listen", local);
                interrupt = true;
            }
            ui.separator();
            ui.checkbox(
                &mut self.tts,
                l(
                    "Enable Windows speech · microphone locked during playback",
                    "เปิดเสียงพูด Windows ปิดไมค์ขณะพูด",
                ),
            );
            if self.tts {
                if ui.button(l("Find voices", "ค้นหาเสียง")).clicked() {
                    self.start(tx, "voices", local)
                }
                for (i, v) in self.voices.iter().enumerate() {
                    ui.radio_value(&mut self.voice, i, v.as_str().unwrap_or_default());
                }
                ui.add(Slider::new(&mut self.volume, 0..=100).text(l("Volume", "ความดัง")));
                ui.add(Slider::new(&mut self.speed, -10..=10).text(l("Speed", "ความเร็ว")));
                ui.text_edit_singleline(&mut self.sample);
                if ui
                    .add_enabled(
                        !self.voices.is_empty(),
                        Button::new(l("Speak sample", "พูดตัวอย่าง")),
                    )
                    .clicked()
                {
                    self.start(tx, "speak", local)
                }
            }
        });
        (interrupt, use_text)
    }
    pub fn debug(&mut self, ui: &mut Ui, tx: &Tx, th: bool) {
        if ui
            .add_enabled(
                self.busy.is_empty(),
                Button::new(if th {
                    "ตรวจระบบในเครื่อง"
                } else {
                    "Detect local capabilities"
                }),
            )
            .clicked()
        {
            self.start(tx, "diagnostics", true)
        }
        if !self.report.is_null() {
            ui.label(if th {
                "ตรวจพบเท่านั้น · เชื่อมต่อ Brain แล้ว"
            } else {
                "Detection only · Brain connection tested"
            });
            let data = serde_json::to_string_pretty(&self.report).unwrap();
            ui.monospace(&data);
            if ui
                .button(if th {
                    "ส่งออกรายงาน"
                } else {
                    "Export diagnostics.json to data folder"
                })
                .clicked()
            {
                self.exported = Some(
                    std::fs::write(
                        freefall_demo::link::data_root().join("diagnostics.json"),
                        data,
                    )
                    .is_ok(),
                );
            }
            if let Some(done) = self.exported {
                ui.label(if done { "OK" } else { "Error" });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn address_and_completion() {
        for t in [
            "open Notes",
            "Freefall open",
            "ฟรีฟอล เปิด",
            "Freefall send draft and",
        ] {
            assert!(!complete(t));
        }
        for t in ["Freefall open Notes", "ฟรีฟอล เปิดโน้ต", "Freefall เปิด Notes"]
        {
            assert!(complete(t));
            assert_eq!(suggestion(t), Some("open:notes"));
        }
    }
    #[test]
    fn interrupt_and_emergency() {
        let (tx, rx) = Tx::channel(16);
        let mut v = Voice::new();
        v.start(&tx, "listen", true);
        assert_eq!(rx.recv().unwrap()["data"]["consent"], false);
        let evt = |kind, segment| json!({"type":kind,"ts":now(),"id":1,"data":{"segment":segment,"text":"Freefall send draft"}});
        assert!(v.event(&evt("voice.speech", 1), &tx));
        v.event(&evt("voice.partial", 1), &tx);
        assert!(v.draft.is_empty());
        v.event(&evt("voice.final", 1), &tx);
        assert!(complete(&v.draft));
        assert!(v.event(&evt("voice.speech", 2), &tx));
        v.event(&evt("voice.final", 1), &tx);
        assert!(v.draft.is_empty());
        v.stop(&tx);
        v.event(&evt("voice.final", 2), &tx);
        assert!(v.draft.is_empty());
        assert_eq!(rx.recv().unwrap()["type"], "voice.stop");
    }
    #[test]
    fn playback_blocks_listening() {
        let (tx, rx) = Tx::channel(16);
        let mut v = Voice::new();
        v.start(&tx, "speak", true);
        v.start(&tx, "listen", true);
        assert_eq!(rx.recv().unwrap()["data"]["op"], "speak");
        assert!(rx.try_recv().is_err());
    }
}
