#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
mod brain;
mod config;
mod dashboard;
mod performance;
mod permissions;
mod screen;
mod setup;
mod validation;
mod voice;
use eframe::egui::*;
use freefall_demo::{Preview, Session, State};
use std::time::Duration;
type Pair = (&'static str, &'static str);
const PAGES: [Pair; 13] = [
    ("Overview", "ภาพรวม"),
    ("Models", "โมเดล"),
    ("Voice", "เสียง"),
    ("Screen", "หน้าจอ"),
    ("Privacy & safety", "ความปลอดภัย"),
    ("Activity history", "ประวัติ"),
    ("Debug console", "คอนโซล"),
    ("AI task", "งาน AI"),
    ("AI profiles", "ตั้งค่า AI"),
    ("Permissions", "สิทธิ์ตัวแทน"),
    ("Real-time agent", "ตัวแทนเรียลไทม์"),
    ("Performance", "ประสิทธิภาพ"),
    ("Hardware validation", "ตรวจสอบฮาร์ดแวร์"),
];
const TASKS: [Pair; 6] = [
    ("Open Notes", "เปิดโน้ต"),
    ("Type a greeting", "พิมพ์คำทักทาย"),
    ("Browse Documents", "ไปที่เอกสาร"),
    ("Send sample draft", "ส่งข้อความตัวอย่าง"),
    ("Reject elevation", "ปฏิเสธสิทธิ์ผู้ดูแล"),
    ("Emergency drill", "จำลองหยุดฉุกเฉิน"),
];
fn status(s: State) -> Pair {
    use State::*;
    match s {
        Idle => ("Idle", "พร้อม"),
        Listening => ("Listening", "กำลังฟัง"),
        Screen => ("Analyzing screen", "วิเคราะห์หน้าจอ"),
        Deciding => ("Making decisions", "กำลังตัดสินใจ"),
        Planning => ("Planning", "วางแผน"),
        Waiting => ("Waiting for confirmation", "รอการยืนยัน"),
        Executing => ("Simulating execution", "จำลองการทำงาน"),
        Completed => ("Completed", "สำเร็จ"),
        Paused => ("Paused", "พักชั่วคราว"),
        Stopped => ("Stopped", "หยุดแล้ว"),
        Error => ("Error", "ผิดพลาด"),
    }
}
fn effect(p: Preview) -> Pair {
    match p {
        Preview::Notes => ("Notes  /  Untitled", "โน้ต  /  ไม่มีชื่อ"),
        Preview::Greeting => ("Notes  /  Hello, สวัสดี", "โน้ต  /  Hello, สวัสดี"),
        Preview::Documents => ("Home  /  Documents", "หน้าแรก  /  เอกสาร"),
        Preview::Draft => (
            "Mail  /  “Hello”  >  Demo inbox",
            "อีเมล  /  “Hello”  >  กล่องจำลอง",
        ),
    }
}
#[derive(Default)]
struct App {
    validation: validation::Wizard,
    perf: performance::Performance,
    styled: Option<bool>,
    wizard: u8,
    welcome_error: bool,
    brain: brain::Brain,
    screen: screen::Screen,
    saved: Vec<u8>,
    blocked: bool,
    save_error: bool,
    session: Session,
    center: permissions::Center,
    page: usize,
    task: usize,
    scenario: usize,
    last_frame: Option<u64>,
    speaking: bool,
    thai: bool,
    light: bool,
    planner: usize,
    fast: usize,
}
fn card(ui: &mut Ui, body: impl FnOnce(&mut Ui)) {
    Frame::new()
        .fill(ui.visuals().faint_bg_color)
        .inner_margin(18)
        .corner_radius(12)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            body(ui);
        });
}
fn stage_label(stage: freefall_demo::dynamic::Stage, th: bool) -> &'static str {
    use freefall_demo::dynamic::Stage::*;
    let pair = match stage {
        Request => ("Replanning", "วางแผนใหม่"),
        Pending => ("Processing instruction", "กำลังประมวลผล"),
        Proposed => ("Proposal generated", "ได้รับข้อเสนอ"),
        Awaiting => ("Awaiting confirmation", "รอยืนยัน"),
        Simulated => ("Action simulated · verifying", "จำลองแล้ว · กำลังตรวจ"),
        Verified => ("Action verified", "ตรวจขั้นตอนแล้ว"),
        Complete => ("Objective verified · virtual", "ตรวจเป้าหมายจำลองแล้ว"),
        Partial => ("Partial · stopped", "สำเร็จบางส่วน · หยุดแล้ว"),
        Unsupported => ("Unsupported", "ไม่รองรับ"),
        Refused => ("Model refused", "โมเดลปฏิเสธ"),
        Clarify => ("Which target and change?", "ต้องการเปลี่ยนอะไร ที่ไหน"),
        Failed => ("Failed · unverified", "ล้มเหลว · ยังไม่ยืนยัน"),
        Cancelled => ("Cancelled", "ยกเลิกแล้ว"),
    };
    if th { pair.1 } else { pair.0 }
}
fn main() -> eframe::Result {
    if std::env::args_os()
        .nth(1)
        .is_some_and(|v| v == "--planner-bench")
    {
        std::process::exit(if brain::bench::run().is_ok() { 0 } else { 3 });
    }
    let probe = std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--self-test");
    let Ok(_instance) = setup::instance() else {
        if probe {
            std::process::exit(2);
        }
        #[cfg(windows)]
        unsafe {
            use windows::Win32::UI::WindowsAndMessaging::{MB_OK, MessageBoxW};
            use windows::core::w;
            MessageBoxW(
                None,
                w!("Freefall is already running or its data folder is unavailable."),
                w!("Freefall"),
                MB_OK,
            );
        }
        std::process::exit(2);
    };
    if probe {
        std::process::exit(if setup::smoke() { 0 } else { 3 });
    }
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([1060., 740.])
            .with_min_inner_size([920., 740.]),
        ..Default::default()
    };
    eframe::run_native(
        "Freefall  /  AI Studio",
        options,
        Box::new(|cc| {
            let mut fonts = FontDefinitions::default();
            fonts.font_data.insert(
                "Thai".into(),
                FontData::from_static(include_bytes!("../assets/NotoSansThai-Regular.ttf")).into(),
            );
            for list in fonts.families.values_mut() {
                list.push("Thai".into())
            }
            cc.egui_ctx.set_fonts(fonts);
            Ok(Box::new(App::default().restore()))
        }),
    )
}
impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        let th = self.thai;
        let tr = |(en, thai): Pair| if th { thai } else { en };
        let mut v = if self.light {
            Visuals::light()
        } else {
            Visuals::dark()
        };
        let accent = if self.light {
            Color32::from_rgb(0, 105, 101)
        } else {
            Color32::from_rgb(86, 225, 193)
        };
        v.panel_fill = if self.light {
            Color32::from_rgb(245, 248, 251)
        } else {
            Color32::from_rgb(16, 22, 34)
        };
        v.faint_bg_color = if self.light {
            Color32::WHITE
        } else {
            Color32::from_rgb(28, 37, 53)
        };
        v.selection.bg_fill = if self.light {
            Color32::from_rgb(149, 226, 217)
        } else {
            Color32::from_rgb(22, 100, 103)
        };
        v.selection.stroke.color = Color32::WHITE;
        if self.styled != Some(self.light) {
            self.styled = Some(self.light);
            ctx.set_visuals(v);
            ctx.style_mut(|style| {
                style.spacing.item_spacing = vec2(10., 10.);
                style.spacing.button_padding = vec2(12., 7.);
                for k in [TextStyle::Body, TextStyle::Button] {
                    style.text_styles.insert(k, FontId::proportional(16.));
                }
            });
        }
        let now = ctx.input(|i| i.time);
        if ctx.input(|i| {
            i.viewport().minimized == Some(true)
                || !i.focused && (self.screen.hardware_active() || self.brain.frame.is_some())
        }) && (self.screen.live() || self.brain.voice.has_input() || self.brain.frame.is_some())
        {
            self.screen.stop();
            self.center.stop();
            self.brain.emergency();
            self.validation.cancel();
            self.session.emergency(now);
        }
        let s = &mut self.session;
        self.validation.poll(&mut self.brain);
        self.screen.poll(ctx, now);
        let current = self.screen.frame.as_ref().map(|f| f.id);
        s.invalidate_frame(current, now);
        if self.brain.frame.is_some() && self.brain.frame != current {
            self.brain.clear_frame()
        }
        self.brain.poll(s, now);
        if s.agent.listening && !self.brain.voice.has_input() {
            s.stop(now)
        }
        if self.last_frame != current {
            self.last_frame = current;
            if let Some(f) = current
                && s.engine.backend.view.vision_frame.is_some()
            {
                s.agent
                    .signal(freefall_demo::realtime::Event::Screen(f), now)
            }
        }
        if let Some(id) = self.center.observed() {
            s.agent.signal(freefall_demo::realtime::Event::Ui(id), now)
        }
        let speaking = self.brain.voice.speaking();
        if speaking && !self.speaking {
            s.agent
                .signal(freefall_demo::realtime::Event::SpeechOutput, now)
        }
        self.speaking = speaking;
        let fast = s.active()
            || self.screen.live()
            || self.brain.busy
            || self.brain.starting
            || !self.brain.voice.busy.is_empty()
            || self.center.monitoring();
        ctx.request_repaint_after(Duration::from_millis(if fast {
            80
        } else {
            self.perf.idle
        }));
        let id = s.id();
        if self.center.poll(&self.screen, now) {
            self.center.stop();
            s.emergency(now);
            self.screen.stop();
            self.brain.emergency();
            self.validation.cancel();
        }
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            s.escape(now);
            s.emergency(now);
            self.center.stop();
            self.brain.emergency();
            self.validation.cancel();
            self.screen.stop();
        }
        if self.wizard != 0 {
            self.setup(ctx, now);
            self.persist();
            return;
        }
        let active = s.active();
        SidePanel::left("nav")
            .exact_width(212.)
            .resizable(false)
            .frame(
                Frame::new()
                    .fill(ctx.style().visuals.faint_bg_color)
                    .inner_margin(16),
            )
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing.y = 5.;
                ui.label(RichText::new("Freefall").size(27.).strong().color(accent));
                ui.small("WINDOWS   /   0.6.5.1");
                ui.small(format!(
                    "Dev · {:.9}",
                    option_env!("FREEFALL_COMMIT").unwrap_or("dev")
                ));
                if self.welcome_error {
                    ui.label(tr(("Setup marker not saved", "บันทึกการตั้งค่าไม่สำเร็จ")));
                }
                if ui.button(tr(("Quit", "ออก"))).clicked() {
                    self.brain.emergency();
                    self.validation.cancel();
                    self.screen.stop();
                    self.center.stop();
                    s.emergency(now);
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
                ui.add_space(9.);
                for (i, p) in PAGES.iter().enumerate() {
                    if ui
                        .add_sized([178., 25.], Button::new(tr(*p)).selected(self.page == i))
                        .clicked()
                    {
                        self.page = i
                    }
                }
                ui.with_layout(Layout::bottom_up(Align::Center), |ui| {
                    if ui
                        .add_sized(
                            [178., 42.],
                            Button::new(
                                RichText::new(tr(("Emergency stop", "หยุดฉุกเฉิน")))
                                    .color(Color32::WHITE),
                            )
                            .fill(Color32::from_rgb(181, 47, 69)),
                        )
                        .clicked()
                    {
                        self.center.stop();
                        self.screen.stop();
                        self.brain.emergency();
                        self.validation.cancel();
                        s.emergency(now)
                    }
                    ui.small(tr(("Esc in this window", "กด Esc")));
                    ui.add_space(10.);
                    ui.horizontal(|ui| {
                        ui.checkbox(&mut self.light, tr(("Light", "สว่าง")));
                        if ui.button(if th { "English" } else { "ไทย" }).clicked() {
                            self.thai = !th
                        }
                    });
                });
            });
        CentralPanel::default().frame(Frame::new().fill(ctx.style().visuals.panel_fill).inner_margin(24)).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(tr(PAGES[self.page])).size(26.).strong());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.colored_label(accent, tr(if self.brain.starting{("Starting brain…","กำลังเริ่ม Brain…")}else if self.brain.online{("Brain online · simulation","เชื่อมต่อแล้ว · จำลอง")}else{("Brain offline · simulation","ไม่ได้เชื่อมต่อ · จำลอง")}));
                });
            });
            self.center.banner(ui,th);
            let was_listening=self.brain.voice.busy=="listen";
            self.brain.voice.banner(ui,&self.brain.link.tx,th);
            if was_listening && self.brain.voice.busy!="listen"{self.brain.voice_auto=false;self.brain.voice_route=None;}
            if self.screen.live(){
                if ui.add(Button::new(RichText::new(tr(("CAPTURE ACTIVE  ·  Stop & erase","กำลังจับภาพ · หยุดและล้าง"))).color(Color32::WHITE)).fill(Color32::from_rgb(195,34,54))).clicked(){self.screen.stop();}
            }else if self.brain.busy&&self.brain.frame.is_some(){ui.colored_label(accent,tr(("IMAGE REQUEST IN PROGRESS","กำลังส่งคำขอภาพ")));}
            if self.blocked||self.save_error{ui.label(tr(("Settings could not be saved. Check file and values.","บันทึกการตั้งค่าไม่ได้"))); }
            ui.small(tr((
                "Simulated actions   ·   AI can send approved text and images",
                "จำลองคำสั่งเท่านั้น AI อาจส่งข้อความและภาพที่อนุญาต",
            )));
            card(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(if s.agent.phase==freefall_demo::realtime::Phase::Emergency{tr(("Emergency stopped","หยุดฉุกเฉินแล้ว"))}else if let Some(label)=self.brain.voice.label(th){label}else if s.state()==State::Paused{tr(status(State::Paused))}else if let Some(flow)=&s.agent.flow{
 if self.brain.busy && self.brain.role=="planner"{tr(("Planning","กำลังวางแผน"))}else{stage_label(flow.stage,th)}
 }else if s.state()==State::Completed && s.ai(){tr(("Scripted drill finished","จบเดโมตามบท"))}else if s.agent.running(){dashboard::label(s.agent.phase,th)}else{tr(status(s.state()))}).size(22.).color(accent));
                    ui.label(format!("  #{id}   ·   {:.1} s", if id == 0 { 0. } else { s.elapsed(now) }));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.add_enabled(active, Button::new(tr(("Stop", "หยุด")))).clicked() {
                            self.brain.voice_auto=false;self.brain.voice_route=None;self.brain.cancel();self.brain.voice.stop(&self.brain.link.tx);s.stop_from(freefall_demo::dynamic::StopSource::StopButton,now)
                        }
                        if ui
                            .add_enabled(active && !self.brain.busy && !s.agent.listening, Button::new(tr(if s.state() == State::Paused { ("Resume", "ทำต่อ") } else { ("Pause", "พัก") })))
                            .clicked()
                        {
                            s.pause(now)
                        }
                        if ui
                            .add_enabled(!active && !self.brain.busy && self.page<7 && s.policy.profile==freefall_demo::desktop::Profile::Simulation, Button::new(RichText::new(tr(("Demo", "จำลอง"))).color(Color32::WHITE)).fill(Color32::from_rgb(10, 121, 107)))
                            .clicked()
                        {
                            s.start(self.task, now)
                        }
                    });
                });
                ui.add(ProgressBar::new(s.progress() as f32 / 7.).fill(accent).desired_height(6.));
                ui.horizontal_wrapped(|ui| {
                    if s.ai(){if s.agent.fixture.is_none()&&!s.agent.listening{ui.label(self.brain.notice(th));ui.monospace(&self.brain.stream);}return;}ui.small(tr(("Simulated latency / usage / cost", "เวลา / โทเคน / ค่าใช้จ่ายจำลอง")));
                    let n = s.progress();
                    let tokens = n * (18 + self.planner * 4 + self.fast * 2);
                    ui.monospace(format!("{} ms   /   {} tokens   /   ${:.5}", n * (42 + 3 * self.planner + self.fast), tokens, tokens as f64 * 0.000002));
                });
            });

                if s.policy.profile!=freefall_demo::desktop::Profile::Simulation{ui.label(tr(("Observe only · simulation paused","สังเกตเท่านั้น")));}
                if s.state()==State::Error && !s.engine.timeline.is_empty(){ui.label(tr(("Verification stopped. Review Permissions.","ตรวจสอบหยุดแล้ว ดูหน้าสิทธิ์")));}
                else if s.state() == State::Error && !s.ai() {
                    ui.colored_label(
                        Color32::from_rgb(226, 93, 73),
                        tr(("Blocked by policy. Only exact demo commands are allowed. Select another task.", "คำสั่งถูกปฏิเสธ กรุณาเลือกงานจำลองอื่น")),
                    );
                }
                if let Some(flow)=&s.agent.flow && let Some(p)=flow.proposal() {
                    let step=p.ticket.action_id;
                    let remaining=flow.review_seconds(now);
                    if let freefall_demo::workspace::Op::Write{text}|freefall_demo::workspace::Op::Edit{text,..}=&p.action{
                        ui.label(format!("#{} · {} · {}",step,p.target,tr(("Review text before writing","ตรวจข้อความก่อนเขียน"))));
                        ScrollArea::vertical().max_height(145.).id_salt(("review_write",id,step)).show(ui,|ui|{ui.label(text);});
                    }else{ui.label(format!("#{} · {} · {:?}",step,p.target,p.action));}
                    if s.state()==State::Waiting{
                        ui.label(format!("{} {remaining} {}",tr(("Review time left","เหลือเวลาตรวจสอบ")),tr(("seconds","วินาที"))));
                        ui.horizontal_wrapped(|ui|{
                            if ui.button(tr(("Deny","ปฏิเสธ"))).clicked(){s.stop_from(freefall_demo::dynamic::StopSource::Denied,now)}
                            if ui.button(tr(("Approve this virtual action once","ยืนยันขั้นจำลองนี้ครั้งเดียว"))).clicked(){s.approve_turn(id,step,now)}
                        });
                    }
                }
                if s.state() == State::Waiting
                    && let Some(p) = s.pending() && let Some(action_id)=s.engine.pending().map(|a|a.id)
                {
                    card(ui, |ui| {
                        ui.strong(format!("#{}  {}",s.finished.len()+1,tr(effect(p))));
                        ui.label(tr(("Allow this preview once? Nothing will be sent.", "ยืนยันการจำลองครั้งนี้หรือไม่ ไม่มีการส่งจริง")));
                        ui.horizontal(|ui| {
                            if ui.button(tr(("Deny", "ปฏิเสธ"))).clicked() {
                                s.stop(now)
                            }
                            if ui.button(tr(("Confirm simulation", "ยืนยันการจำลอง"))).clicked() {
                                s.confirm(id,action_id,now)
                            }
                        });
                    });
                }
                ScrollArea::vertical().id_salt(self.page).show(ui,|ui|{
                match self.page {
                    12=>{let profile=self.perf.profile(&self.brain,&self.screen);if let Some(page)=self.validation.panel(ui,&mut self.brain,th,profile,!active && !self.screen.live() && !self.center.monitoring()){self.page=page;}},
                    11=>self.perf.panel(ui,s,&mut self.brain,&mut self.screen,th),
                    10=>dashboard::panel(ui,s,&mut self.brain,now,th,&mut self.scenario),
                    9=>self.center.panel(ui,s,now,th,&self.screen,&self.brain.observation),
                    7|8=>self.brain.panel(ui,s,now,th,self.page==8,&mut self.screen),
                    3 if self.blocked=>{ui.label(tr(("Repair settings.json to enable capture","แก้ไข settings.json ก่อนจับภาพ")));},
                    3=>{self.screen.panel(ui,th,s.active()||self.brain.busy);ui.checkbox(&mut s.skip_screen,tr(("Demo: skip synthetic frame","ข้ามภาพจำลอง")));},
                    0 => {
                        card(ui, |ui| {
                            ui.strong(tr(("Demo scenarios", "สถานการณ์จำลอง")));
                            ui.add_enabled_ui(!active, |ui| {
                                ui.columns(2, |cols| {
                                    for (i, p) in TASKS.iter().enumerate() {
                                        let c = &mut cols[i % 2];
                                        if c.add_sized([c.available_width(), 34.], Button::new(format!("0{}    {}", i + 1, tr(*p))).selected(self.task == i))
                                            .clicked()
                                        {
                                            self.task = i
                                        }
                                    }
                                });
                            });
                        });
                        card(ui, |ui| {
                            ui.small(tr(("VIRTUAL DESKTOP   /   LAST RESULT", "เดสก์ท็อปจำลอง   /   ผลล่าสุด")));
                            if let Some(text) = s.sample() { ui.label(text); }
                            ui.heading(s.desktop().map(|p| tr(effect(p))).unwrap_or(tr(("No changes", "ไม่มีการเปลี่ยนแปลง"))));
                        });
                        ui.strong(tr(("Recent activity", "กิจกรรมล่าสุด")));
                    }
                    2=>{
                    let b=&mut self.brain;
                    ui.label(format!("{} · {}",tr(("Final text recipients","ผู้รับข้อความสุดท้าย")),b.text_routes()));
                    let route=b.routing();
                    if b.voice_route.as_ref().is_some_and(|v|v!=&route){b.voice_auto=false;b.voice_route=None}
                    ui.add_enabled_ui(b.configured() && b.voice.busy.is_empty() && !b.voice.has_final() && b.online,|ui|{
                        if ui.checkbox(&mut b.voice_auto,tr(if b.local{("Auto-submit next complete final · local simulation","ส่งข้อความสุดท้ายครั้งถัดไปอัตโนมัติ · จำลองในเครื่อง")}else{("Allow next final text to configured providers including cloud","อนุญาตส่งข้อความสุดท้ายครั้งถัดไป รวมถึงคลาวด์")})).changed(){b.voice_route=b.voice_auto.then_some(route);}
                    });
                    let (interrupt,text)=b.voice.panel(ui,&b.link.tx,th,b.local,b.online);
                    if interrupt{b.cancel();s.interrupt(now);}
                    if let Some(draft)=text{b.voice_auto=false;b.voice_route=None;b.text=draft;b.submit(s,now);self.page=7;}
                    }
                    1|4 => {
                        ui.add_enabled_ui(!active, |ui| {
                            card(ui, |ui| match self.page {
                                1 => {
                                    for (name, slot) in [(("Planner", "วางแผน"), &mut self.planner), (("Fast decision", "ตัดสินใจเร็ว"), &mut self.fast)] {
                                        ui.strong(tr(name));
                                        ui.horizontal_wrapped(|ui| {
                                            for (i, m) in ["OpenAI", "Anthropic", "Gemini", "OpenRouter", "Ollama"].iter().enumerate() {
                                                ui.selectable_value(slot, i, *m);
                                            }
                                        });
                                    }
                                    ui.label(tr(("Fixture profiles only. Changes affect estimated metrics, never policy.", "โปรไฟล์จำลอง เปลี่ยนค่าประมาณเท่านั้น")));
                                }
                                4 => {
                                    ui.checkbox(&mut s.silent, tr(("Skip simulated voice", "ข้ามเสียงจำลอง")));
                                    ui.checkbox(&mut s.thai_voice, tr(("Thai sample transcript", "ใช้ข้อความเสียงภาษาไทย")));
                                    ui.checkbox(&mut s.ask_all, tr(("Confirm every allowed preview", "ยืนยันทุกการจำลอง")));
                                    ui.label(tr((
                                        "Sensitive actions always require confirmation. History stays in memory.",
                                        "งานสำคัญต้องยืนยันเสมอ ประวัติอยู่ในหน่วยความจำเท่านั้น",
                                    )));
                                }
                                _=>{}
                            });
                        });
                        if active {
                            ui.label(tr(("Stop before editing settings.", "หยุดก่อนแก้ไขการตั้งค่า")));
                        }
                    }
                    _ => {}
                }
                if matches!(self.page, 0 | 5 | 6) {
                    if self.page == 6 {
                        ui.hyperlink_to(tr(("Check releases on GitHub","ตรวจสอบรุ่นบน GitHub")), "https://github.com/happydinosor/freefall-dev/releases");
                        ui.label(option_env!("FREEFALL_COMMIT").unwrap_or("Development build"));
                        self.brain.voice.debug(ui,&self.brain.link.tx,th);
                        ui.monospace(format!("dry_run=true   session={id}   pending={}   transport=memory", s.pending().is_some()));
                    }
                    if s.history().is_empty() {
                        ui.weak(tr(("Choose a scenario and press Demo.", "เลือกสถานการณ์แล้วกดจำลอง")));
                    }
                    for (run, t, state) in s.history().iter().rev().take(if self.page == 0 { 3 } else { 250 }) {
                        ui.horizontal(|ui| {
                            ui.monospace(format!("T+{t:07.2}s    #{run}"));
                            ui.label(if self.page == 6 { format!("state={state:?}") } else { tr(status(*state)).to_owned() });
                        });
                    }
                }
            });
        });
        if s.active() {
            s.tick(id, now);
            ctx.request_repaint_after(Duration::from_millis(100));
        }
        self.persist();
    }
}
