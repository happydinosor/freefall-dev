use crate::screen::Screen;
use eframe::egui::*;
#[cfg(windows)]
use freefall_demo::desktop::windows::SafetyMonitor;
use freefall_demo::{Session, desktop::*};

#[derive(Default)]
pub struct Center {
    selected: usize,
    observation: Option<u64>,
    armed: bool,
    failed: bool,
    stopped: bool,
    #[cfg(windows)]
    monitor: Option<SafetyMonitor>,
    #[cfg(windows)]
    read: Option<std::sync::mpsc::Receiver<Option<Vec<String>>>>,
    #[cfg(windows)]
    cancel: std::sync::Arc<std::sync::atomic::AtomicBool>,
    #[cfg(windows)]
    stamp: Option<(u64, f64)>,
    #[cfg(windows)]
    rows: Vec<String>,
}
const CASES: [(&str, &str, Drill); 19] = [
    ("Open editor", "เปิดโน้ต", Drill::Action(Kind::Open)),
    (
        "Type สวัสดี Hello",
        "พิมพ์ สวัสดี Hello",
        Drill::Action(Kind::Type),
    ),
    ("Documents", "เอกสาร", Drill::Action(Kind::Folder)),
    ("Switch apps", "สลับแอป", Drill::Action(Kind::Switch)),
    ("Scroll", "เลื่อนหน้า", Drill::Action(Kind::Scroll)),
    (
        "Left display · 150%",
        "จอซ้าย · 150%",
        Drill::Action(Kind::Move),
    ),
    ("Window moved", "หน้าต่างย้าย", Drill::Moved),
    ("Dialog appeared", "กล่องโต้ตอบ", Drill::Dialog),
    ("Stale view", "ภาพเก่า", Drill::Stale),
    ("User takeover", "ผู้ใช้แทรก", Drill::Interrupt),
    ("Deny draft", "ปฏิเสธร่าง", Drill::Deny),
    ("Emergency stop", "หยุดฉุกเฉิน", Drill::Emergency),
    ("Lost result", "ผลไม่แน่ชัด", Drill::Uncertain),
    ("Click", "คลิก", Drill::Action(Kind::Click)),
    ("Double click", "ดับเบิลคลิก", Drill::Action(Kind::DoubleClick)),
    ("Right click", "คลิกขวา", Drill::Action(Kind::RightClick)),
    ("Drag", "ลาก", Drill::Action(Kind::Drag)),
    ("Home key", "ปุ่ม Home", Drill::Action(Kind::Key)),
    ("Select all", "เลือกทั้งหมด", Drill::Action(Kind::Shortcut)),
];
fn action(k: Kind, th: bool) -> &'static str {
    let label = match k {
        Kind::Format => Some(("Format", "จัดรูปแบบ")),
        Kind::Rename => Some(("Rename", "เปลี่ยนชื่อ")),
        Kind::Read => Some(("Read", "อ่าน")),
        Kind::Open => Some(("Open", "เปิด")),
        Kind::Type => Some(("Write", "เขียน")),
        _ => None,
    };
    if let Some((en, thai)) = label {
        return if th { thai } else { en };
    }
    CASES
        .iter()
        .find(|r| r.2 == Drill::Action(k))
        .map(|r| if th { r.1 } else { r.0 })
        .unwrap_or(if th {
            "ร่างตัวอย่าง"
        } else {
            "Sample draft"
        })
}
fn result(s: Status, th: bool) -> &'static str {
    let (en, thai) = match s {
        Status::Verified => ("Verified", "ตรวจแล้ว"),
        Status::Blocked => ("Blocked", "ถูกบล็อก"),
        Status::Expired => ("Expired", "หมดเวลา"),
        Status::Failed => ("Failed", "ไม่สำเร็จ"),
        Status::Uncertain => ("Uncertain", "ไม่แน่ชัด"),
        Status::Locked => ("Locked", "ล็อก"),
        Status::Limit => ("Limit reached", "ถึงขีดจำกัด"),
        Status::Cancelled => ("Cancelled", "ยกเลิก"),
        Status::Stale => ("Stale target", "เป้าหมายเปลี่ยน"),
    };
    if th { thai } else { en }
}
impl Center {
    pub fn monitoring(&self) -> bool {
        #[cfg(windows)]
        {
            self.monitor.is_some() || self.read.is_some()
        }
        #[cfg(not(windows))]
        {
            false
        }
    }
    pub fn observed(&mut self) -> Option<u64> {
        self.observation.take()
    }
    pub fn stop(&mut self) {
        self.observation = None;
        self.armed = false;
        self.stopped = true;
        #[cfg(windows)]
        {
            self.cancel
                .store(true, std::sync::atomic::Ordering::Release);
            self.read = None;
            self.rows.clear();
            self.stamp = None;
            self.monitor = None;
        }
    }
    pub fn poll(&mut self, _screen: &Screen, _now: f64) -> bool {
        #[cfg(windows)]
        {
            if self
                .monitor
                .as_mut()
                .is_some_and(|m| m.stop_requested(self.armed))
            {
                return true;
            }
            if let Some((id, t)) = self.stamp {
                if _screen.frame.as_ref().map(|f| f.id) != Some(id) || _now - t > 15. {
                    self.cancel
                        .store(true, std::sync::atomic::Ordering::Release);
                    self.read = None;
                    self.rows.clear();
                    self.stamp = None;
                } else if let Some(rx) = &self.read
                    && let Ok(rows) = rx.try_recv()
                {
                    self.failed = rows.is_none();
                    self.rows = rows.unwrap_or_default();
                    if !self.rows.is_empty() {
                        self.observation = Some(id)
                    }
                    self.read = None
                }
            }
        }
        false
    }
    pub fn banner(&self, ui: &mut Ui, th: bool) {
        if self.armed {
            ui.colored_label(
                Color32::LIGHT_RED,
                if th {
                    "พร้อมหยุดเมื่อผู้ใช้แทรก"
                } else {
                    "Manual takeover armed"
                },
            );
        }
        #[cfg(windows)]
        {
            if self.monitor.is_some() {
                ui.label("Ctrl+Shift+F11 · Esc ×2");
            }
            if self.read.is_some() {
                ui.colored_label(
                    Color32::LIGHT_RED,
                    if th {
                        "กำลังอ่าน UIA"
                    } else {
                        "UIA read pending · switch to selected window"
                    },
                );
            }
        }
    }
    pub fn panel(
        &mut self,
        ui: &mut Ui,
        s: &mut Session,
        now: f64,
        th: bool,
        _screen: &Screen,
        _vision: &str,
    ) {
        let l = |a, b| if th { b } else { a };
        ui.strong(l(
            "Native control locked · hardware validation and approval required",
            "ล็อกการควบคุมจริง · รอทดสอบเครื่องและอนุมัติ",
        ));
        let sim = s.policy.profile == Profile::Simulation;
        ui.horizontal_wrapped(|ui| {
            ui.add_enabled_ui(!s.active(), |ui| {
                ui.selectable_value(
                    &mut s.policy.profile,
                    Profile::Simulation,
                    l("Simulation", "จำลอง"),
                );
                ui.selectable_value(
                    &mut s.policy.profile,
                    Profile::ObserveOnly,
                    l("Observe only", "สังเกตเท่านั้น"),
                );
            });
            ui.add_enabled(false, Button::new(l("Supervised · locked", "กำกับ · ล็อก")));
            ui.add_enabled(false, Button::new(l("Autonomous · locked", "อัตโนมัติ · ล็อก")));
        });
        #[cfg(windows)]
        if s.policy.profile != Profile::ObserveOnly && self.stamp.is_some() {
            self.cancel
                .store(true, std::sync::atomic::Ordering::Release);
            self.read = None;
            self.stamp = None;
            self.rows.clear();
        }
        ui.horizontal_wrapped(|ui| {
            ui.label(l("Allowed apps", "แอปที่อนุญาต"));
            for (app, name) in [
                (App::Editor, l("Editor", "โน้ต")),
                (App::Sheet, l("Virtual sheet", "ตารางจำลอง")),
                (App::Files, l("Files", "ไฟล์")),
            ] {
                let mut on = s.policy.apps.contains(&app);
                if ui
                    .add_enabled(!s.active(), Checkbox::new(&mut on, name))
                    .changed()
                {
                    if on {
                        s.policy.apps.insert(app);
                    } else {
                        s.policy.apps.remove(&app);
                    }
                }
            }
            ui.label(l(
                "8 actions · 3 min · 300 ms minimum",
                "8 คำสั่ง · 3 นาที · ห่างกัน 300 ms",
            ));
        });
        ui.collapsing(
            l("Action permissions", "สิทธิ์คำสั่ง"),
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    for k in KINDS
                        .into_iter()
                        .chain([Kind::Format, Kind::Rename, Kind::Read])
                    {
                        let mut on = s.policy.kinds.contains(&k);
                        if ui
                            .add_enabled(!s.active(), Checkbox::new(&mut on, action(k, th)))
                            .changed()
                        {
                            if on {
                                s.policy.kinds.insert(k);
                            } else {
                                s.policy.kinds.remove(&k);
                            }
                        }
                    }
                });
            },
        );
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            let (en, thai, _) = CASES[self.selected];
            ComboBox::from_id_salt("drill")
                .selected_text(l(en, thai))
                .width(224.)
                .show_ui(ui, |ui| {
                    for (i, (a, b, _)) in CASES.iter().enumerate() {
                        ui.selectable_value(&mut self.selected, i, l(*a, *b));
                    }
                });
            if ui
                .add_enabled(
                    sim && !s.active(),
                    Button::new(l("Run virtual test", "ทดสอบจำลอง")),
                )
                .clicked()
            {
                self.stopped = false;
                s.drill(CASES[self.selected].2, now)
            }
            if self.stopped {
                ui.label(l("Emergency stop applied", "หยุดฉุกเฉินแล้ว"));
            }
        });
        let v = &s.engine.backend.view;
        ui.horizontal_wrapped(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(212., 98.), Sense::hover());
            let painter = ui.painter();
            painter.rect_filled(r, 6., Color32::from_rgb(22, 45, 64));
            let t = v.target;
            let scale = 90. / t.window.h as f32;
            let pos = r.min
                + vec2(
                    6. + (t.bounds.x - t.window.x) as f32 * scale,
                    4. + (t.bounds.y - t.window.y) as f32 * scale,
                );
            painter.rect_filled(
                eframe::egui::Rect::from_min_size(
                    pos,
                    vec2(t.bounds.w as f32, t.bounds.h as f32) * scale,
                ),
                3.,
                Color32::from_rgb(9, 131, 125),
            );
            painter.text(
                pos + vec2(6., 5.),
                Align2::LEFT_TOP,
                format!("{:?} #{}", t.app, t.element),
                FontId::proportional(14.),
                Color32::WHITE,
            );
            ui.vertical(|ui| {
                ui.monospace(format!(
                    "HWND {} · ({}, {}) · {} DPI · #{}",
                    t.hwnd, t.bounds.x, t.bounds.y, t.dpi, v.id
                ));
                if let Some(a) = s.engine.pending() {
                    ui.strong(format!(
                        "{} · {}",
                        action(a.kind, th),
                        if a.risk == Risk::Sensitive {
                            l("Sensitive", "สำคัญ")
                        } else {
                            l("Routine", "ทั่วไป")
                        }
                    ));
                    ui.label(if a.confirmation {
                        l("One approval required", "ต้องอนุมัติครั้งเดียว")
                    } else {
                        l("Routine simulation", "จำลองทั่วไป")
                    });
                } else {
                    ui.label(format!(
                        "{}   ·   {} {}",
                        if s.engine.backend.text.is_empty() {
                            l("Virtual desktop", "เดสก์ท็อปจำลอง")
                        } else {
                            &s.engine.backend.text
                        },
                        l("Scroll", "เลื่อน"),
                        s.engine.backend.scroll
                    ));
                }
            });
        });
        ui.horizontal_wrapped(|ui| {
            ui.strong(l("Verification", "ตรวจผล"));
            for (k, status) in &s.engine.timeline {
                ui.label(format!("{} · {}", action(*k, th), result(*status, th)));
            }
            if s.state() == freefall_demo::State::Stopped {
                ui.label(l("Cancelled · queue cleared", "ยกเลิกและล้างคิว"));
            }
        });
        ui.separator();
        ui.label(l(
            "Emergency stop always available inside Freefall",
            "หยุดฉุกเฉินได้ใน Freefall เสมอ",
        ));
        #[cfg(windows)]
        {
            let mut enabled = self.monitor.is_some();
            if ui
                .checkbox(
                    &mut enabled,
                    l(
                        "Enable global stop and input monitor · Ctrl+Shift+F11 / Esc twice",
                        "เปิดตรวจการแทรกและหยุดทั่วระบบ",
                    ),
                )
                .changed()
            {
                self.monitor = if enabled {
                    SafetyMonitor::start()
                } else {
                    None
                };
                self.armed = false;
                self.failed = enabled && self.monitor.is_none();
            }
            if self.monitor.is_some() {
                ui.checkbox(
                    &mut self.armed,
                    l(
                        "Arm takeover · next user input stops all sessions",
                        "หยุดทุกงานเมื่อผู้ใช้แทรก",
                    ),
                );
            }
            if s.policy.profile == Profile::ObserveOnly {
                ui.label(l("Freeze one unmasked test window first. Names stay local. Switch to that window within 3 seconds.","พักภาพหน้าต่างทดสอบที่ไม่มีหน้ากาก ชื่ออยู่ในเครื่อง สลับไปหน้าต่างนั้นใน 3 วินาที"));
                if ui
                    .add_enabled(
                        self.read.is_none(),
                        Button::new(l("Consent to one UIA read", "อนุญาตอ่าน UIA ครั้งเดียว")),
                    )
                    .clicked()
                {
                    self.cancel = Default::default();
                    self.rows.clear();
                    self.read = _screen.inspect(self.cancel.clone());
                    self.failed = self.read.is_none();
                    self.stamp = _screen.frame.as_ref().map(|f| (f.id, now));
                }
                if let Some((id, _)) = self.stamp
                    && !self.rows.is_empty()
                {
                    ui.label(format!("UIA · #{id} · * focus"));
                    ui.label(_vision);
                    for row in &self.rows {
                        ui.label(row);
                    }
                }
            }
        }
        if self.failed {
            ui.colored_label(
                Color32::LIGHT_RED,
                l(
                    "Unavailable. Check hotkey conflicts, foreground window and consent.",
                    "ตรวจปุ่มลัด หน้าต่าง และสิทธิ์",
                ),
            );
        }
    }
}
