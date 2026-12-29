use super::*;
use serde_json::json;

#[derive(PartialEq, Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Tuning {
    fps: u32,
    edge: u32,
    partial: f32,
    capacity: usize,
    context: usize,
    idle: u64,
    serial: bool,
}
const PRESETS: [Tuning; 3] = [
    Tuning {
        fps: 1,
        edge: 640,
        partial: 1.2,
        capacity: 16,
        context: 4096,
        idle: 800,
        serial: true,
    },
    Tuning {
        fps: 2,
        edge: 960,
        partial: 0.6,
        capacity: 25,
        context: 8000,
        idle: 500,
        serial: false,
    },
    Tuning {
        fps: 5,
        edge: 1280,
        partial: 0.35,
        capacity: 25,
        context: 8000,
        idle: 200,
        serial: false,
    },
];
pub struct Performance {
    pub idle: u64,
    exported: Option<bool>,
    custom: Option<Tuning>,
}
impl Default for Performance {
    fn default() -> Self {
        Self {
            idle: PRESETS[1].idle,
            exported: None,
            custom: None,
        }
    }
}
impl Performance {
    pub(super) fn restore(&mut self, cfg: Tuning, b: &mut brain::Brain) {
        b.voice.interval = cfg.partial;
        b.voice.capacity = cfg.capacity;
        b.context = cfg.context;
        self.idle = cfg.idle;
        b.serial = cfg.serial;
        b.voice.serial = cfg.serial;
        if !PRESETS.contains(&cfg) {
            self.custom = Some(cfg);
        }
    }
    pub(super) fn current(&self, b: &brain::Brain, screen: &screen::Screen) -> Tuning {
        Tuning {
            fps: screen.options.fps,
            edge: screen.options.edge,
            partial: b.voice.interval,
            capacity: b.voice.capacity,
            context: b.context,
            idle: self.idle,
            serial: b.serial,
        }
    }
    pub fn profile(&self, b: &brain::Brain, screen: &screen::Screen) -> &'static str {
        let cfg = self.current(b, screen);
        ["Eco", "Balanced", "Performance", "Custom"]
            [PRESETS.iter().position(|x| *x == cfg).unwrap_or(3)]
    }
    pub fn panel(
        &mut self,
        ui: &mut Ui,
        s: &Session,
        b: &mut brain::Brain,
        screen: &mut screen::Screen,
        th: bool,
    ) {
        let l = |en, thai| if th { thai } else { en };
        let mut cfg = self.current(b, screen);
        let ready = !s.active() && !b.busy && !screen.live() && b.voice.busy.is_empty();
        if !ready {
            ui.label(l(
                "Stop active work to tune resources.",
                "หยุดงานก่อนปรับทรัพยากร",
            ));
        }
        ui.add_enabled_ui(ready, |ui| {
            let names = ["Eco", "Balanced", "Performance", l("Custom", "กำหนดเอง")];
            let current = PRESETS.iter().position(|x| *x == cfg).unwrap_or(3);
            ui.horizontal(|ui| {
                for (i, p) in PRESETS.iter().enumerate() {
                    if ui.selectable_label(current == i, names[i]).clicked() {
                        cfg = *p
                    }
                }
                if ui.selectable_label(current == 3, names[3]).clicked() {
                    cfg = self.custom.unwrap_or(Tuning { idle: 600, ..cfg });
                }
            });
            Grid::new("tune").show(ui, |ui| {
                for (name, v, min, max) in [
                    ("FPS", &mut cfg.fps, 1, 5),
                    ("px", &mut cfg.edge, 320, 1280),
                ] {
                    ui.label(name);
                    ui.add(Slider::new(v, min..=max));
                    ui.end_row();
                }
                ui.label(l("Partial interval · s", "ช่วงถอดเสียง · วินาที"));
                ui.add(Slider::new(&mut cfg.partial, 0.3..=3.));
                ui.end_row();
                ui.label(l("Audio blocks", "บล็อกเสียง"));
                ui.add(Slider::new(&mut cfg.capacity, 8..=25));
                ui.end_row();
                ui.label(l("Task + layout · characters", "คำสั่งและภาพ · อักขระ"));
                ui.add(Slider::new(&mut cfg.context, 512..=8000));
                ui.end_row();
                ui.label(l("Idle repaint · ms", "วาดหน้าจอเมื่อว่าง · ms"));
                ui.add(Slider::new(&mut cfg.idle, 150..=1000));
                ui.end_row();
                ui.label(l("Request spacing · ms", "ช่วงคำขอ · ms"));
                ui.add(Slider::new(&mut b.interval_ms, 100..=5000));
                ui.end_row();
                ui.label(l("Stages per task", "จำนวนขั้นต่องาน"));
                ui.add(Slider::new(&mut b.request_limit, 0..=16));
                ui.end_row();
            });
            ui.checkbox(
                &mut cfg.serial,
                l(
                    "One workflow at a time · voice or AI",
                    "ทีละงาน · เสียงหรือ AI",
                ),
            );
            cfg.screen(&mut screen.options);
            self.restore(cfg, b);
        });
        ui.separator();
        let (depth, peak, delay, merged) = s.agent.stats();
        let data = json!({"version":env!("CARGO_PKG_VERSION"),"queue":depth,"peak":peak,"last_queue_ms":delay,"merged":merged,"reducer_stop_us":s.stop_us,"first_pong_ms":b.ready_ms,"frame_hz":screen.rate,"duplicate_frames":screen.duplicates,"backpressure":screen.pressure,"audio_depth":b.voice.depth,"busy":b.busy,"role":if b.busy{b.role}else{""},"brain_mib":b.voice.report["process_mib"].as_u64(),"cpu_percent":b.voice.report["cpu_load_percent"].as_f64(),"role_ms":b.metrics.iter().filter_map(|v|v["ms"].as_u64()).take(3).collect::<Vec<_>>()});
        ui.strong(l("Measured · simulation only", "ค่าที่วัด · จำลองเท่านั้น"));
        ui.label(format!(
            "{} {depth}/32 · {} {peak} · {delay} ms · {} {merged}",
            l("Queue", "คิว"),
            l("peak", "สูงสุด"),
            l("merged", "รวม")
        ));
        ui.label(format!(
            "{} {} ms   •   {} {} µs",
            l("First heartbeat", "เชื่อมต่อครั้งแรก"),
            data["first_pong_ms"],
            l("Reducer stop", "หยุดภายใน"),
            data["reducer_stop_us"]
        ));
        ui.label(format!(
            "{} {} Hz · {} ms · {} {} · {} {}/{}",
            l("Screen", "ภาพ"),
            screen
                .rate
                .map(|r| format!("{r:.1}"))
                .unwrap_or_else(|| "—".into()),
            screen.ms,
            l("duplicates", "ซ้ำ"),
            screen.duplicates,
            l("Audio queue", "คิวเสียง"),
            b.voice.depth,
            b.voice.capacity
        ));
        ui.label(format!(
            "{} {} · AI {} · {}",
            l("Voice", "เสียง"),
            if b.voice.busy.is_empty() {
                l("idle", "ว่าง")
            } else {
                &b.voice.busy
            },
            if b.busy {
                match b.role {
                    "decision" => l("deciding", "ตัดสินใจ"),
                    "vision" => l("vision", "วิเคราะห์ภาพ"),
                    "planner" => l("planning", "วางแผน"),
                    _ => l("busy", "กำลังทำงาน"),
                }
            } else {
                l("idle", "ว่าง")
            },
            b.measured()
        ));
        if !b.voice.report.is_null() {
            ui.label(format!(
                "{} CPU {}% · {} {} MiB",
                l("Last sample · system", "ตัวอย่างล่าสุด · ระบบ"),
                b.voice.report["cpu_load_percent"],
                l("brain", "สมอง"),
                b.voice.report["process_mib"]
            ));
        }
        if screen.pressure > 0 || depth >= 24 || b.voice.depth * 4 >= 3 * b.voice.capacity as u64 {
            ui.colored_label(
                Color32::ORANGE,
                l(
                    "Queue pressure observed · lower FPS or increase audio capacity",
                    "คิวหนาแน่น ลด FPS หรือเพิ่มคิวเสียง",
                ),
            );
        }
        ui.label(l(
            "Stress tests run separately. Open stress.html from the CI archive for synthetic results.",
            "ทดสอบภาระแยกจากแอป เปิด stress.html ในไฟล์ CI เพื่อดูผลจำลอง",
        ));
        ui.label(l(
            "Reported tokens / estimated USD · null or — = unavailable",
            "โทเคนที่รายงาน / USD โดยประมาณ · null หรือ — = ไม่ทราบ",
        ));
        ui.monospace(format!(
            "{} / {}",
            b.totals["session"]["tokens"], b.totals["session"]["usd"]
        ));
        if ui
            .button(l("Export timing snapshot", "ส่งออกข้อมูลเวลา"))
            .clicked()
        {
            self.exported = Some(
                std::fs::write(
                    freefall_demo::link::data_root().join("performance.json"),
                    data.to_string(),
                )
                .is_ok(),
            )
        }
        if let Some(ok) = self.exported {
            ui.label(if ok {
                "OK"
            } else {
                l("Write failed", "บันทึกไม่ได้")
            });
        }
        ui.collapsing(
            l(
                "CPU and memory · manual sample",
                "CPU และหน่วยความจำ · วัดเมื่อเลือก",
            ),
            |ui| b.voice.debug(ui, &b.link.tx, th),
        );
    }
}

impl Tuning {
    pub(super) fn valid(self, screen: &screen::Options) -> bool {
        self.fps == screen.fps
            && self.edge == screen.edge
            && (0.3..=3.).contains(&self.partial)
            && (8..=25).contains(&self.capacity)
            && (512..=8000).contains(&self.context)
            && (150..=1000).contains(&self.idle)
    }
    fn screen(self, o: &mut screen::Options) {
        o.fps = self.fps;
        o.edge = self.edge;
    }
}
#[test]
fn profiles_keep_privacy_boundaries() {
    let mut options = screen::Options {
        masks: vec![[10, 20, 30, 40]],
        interval: 60,
        ..Default::default()
    };
    let original = options.clone();
    for cfg in PRESETS.into_iter().chain([Tuning {
        fps: 3,
        edge: 824,
        ..PRESETS[1]
    }]) {
        cfg.screen(&mut options);
        assert!(options.valid());
        assert_eq!(options.masks, original.masks);
        assert_eq!(options.interval, original.interval);
        assert_eq!(options.exclude, original.exclude);
        assert!((8..=25).contains(&cfg.capacity));
        assert!(cfg.context <= 8000);
    }
}
