//! Setup uses the same profiles, diagnostics and offline task paths as the main app.
use super::*;
use freefall_demo::link::data_root;
use std::fs::File;

pub fn instance() -> std::io::Result<File> {
    let dir = std::env::var_os("LOCALAPPDATA")
        .map(|base| std::path::PathBuf::from(base).join("Freefall"))
        .unwrap_or_else(data_root);
    std::fs::create_dir_all(data_root())?;
    std::fs::create_dir_all(&dir)?;
    let handle = File::options()
        .create(true)
        .read(true)
        .write(true)
        .truncate(false)
        .open(dir.join("instance.lock"))?;
    handle.try_lock()?;
    Ok(handle)
}

// CI probes the actual installed binary without creating windows or injecting input.
pub fn smoke() -> bool {
    let app = App::default();
    if !app.brain.local
        || app.screen.live()
        || app.brain.voice.has_input()
        || app.session.policy.profile != freefall_demo::desktop::Profile::Simulation
    {
        return false;
    }
    let link = &app.brain.link;
    if link.rx.recv_timeout(Duration::from_secs(3)).is_err() {
        return false;
    }
    let Ok(event) = link.rx.recv_timeout(Duration::from_secs(16)) else {
        return false;
    };
    if event["type"] != "pong" {
        return false;
    }
    let mut s = Session::default();
    s.start(0, 0.);
    for i in 1..10 {
        s.tick(s.id(), 2. * i as f64);
    }
    s.desktop() == Some(Preview::Notes)
}

impl App {
    pub fn setup(&mut self, ctx: &Context, now: f64) {
        let th = self.thai;
        let tr = |(en, thai): Pair| if th { thai } else { en };
        CentralPanel::default().show(ctx,|ui|{
            ui.add_space(28.);
            ui.horizontal(|ui|{
                ui.heading(RichText::new("Freefall").size(32.).strong());
                ui.small(format!("  {}   /   0.6.5.1     •     {} / 3",tr(("First run","เริ่มใช้งาน")),self.wizard));
            });
            ui.add_space(16.);
            ui.add(ProgressBar::new(self.wizard as f32/3.).desired_height(4.));
            ui.add_space(20.);
            ui.horizontal(|ui|{
                if self.wizard>1 && ui.button(tr(("Back","ย้อนกลับ"))).clicked(){self.wizard-=1;}
                if self.wizard<3 {
                    if ui.button(tr(("Continue","ถัดไป"))).clicked(){self.wizard+=1;}
                } else {
                    for (demo,label) in [(true,("Run offline demo","เริ่มสาธิตออฟไลน์")),(false,("Finish","เสร็จสิ้น"))] {
                        if ui.button(tr(label)).clicked(){
                            self.wizard=0;
                            self.brain.local=true;
                            self.page=0;
                            self.welcome_error=std::fs::write(data_root().join("welcome-v1.done"),b"1").is_err();
                            if demo{self.session.start(0,now);}
                        }
                    }
                }
                if ui.button(tr(("Emergency stop","หยุดฉุกเฉิน"))).clicked(){
                    self.brain.emergency();self.session.emergency(now);
                }
            });
            ui.add_space(20.);
            ScrollArea::vertical().show(ui,|ui|match self.wizard{
                1=>{
                    ui.heading(tr(("Welcome to Freefall","ยินดีต้อนรับสู่ Freefall")));
                    ui.label(tr(("No account required. Start with a simulated desktop.","เริ่มด้วยเดสก์ท็อปจำลองโดยไม่ต้องมีบัญชี")));
                    ui.add_space(22.);
                    card(ui,|ui|{
                        ui.horizontal(|ui|{
                            ui.selectable_value(&mut self.thai,false,"English");
                            ui.selectable_value(&mut self.thai,true,"ภาษาไทย");
                        });
                        ui.horizontal(|ui|{
                            ui.selectable_value(&mut self.light,false,tr(("Dark","มืด")));
                            ui.selectable_value(&mut self.light,true,tr(("Light","สว่าง")));
                        });
                    });
                    ui.add_space(20.);
                    ui.heading(tr(("Privacy and control","ความเป็นส่วนตัวและการควบคุม")));
                    for line in [
                        ("Local only is on. Sending to a cloud model requires a separate choice.","เปิดโหมดในเครื่อง ต้องเลือกเองก่อนส่งข้อมูลไปคลาวด์"),
                        ("Microphone and screen capture start off. Approve capture and sharing separately.","ไมโครโฟนและการจับภาพปิดอยู่ ต้องอนุญาตการจับและการส่งแยกกัน"),
                        ("Real input is locked pending physical testing and owner approval.","ล็อกการควบคุมจริงจนกว่าจะทดสอบเครื่องจริงและได้รับอนุมัติ")
                    ]{ui.add_space(10.);ui.label(tr(line));}
                }
                2=>{
                    ui.heading(tr(("Optional models","ตั้งค่าโมเดลตามต้องการ")));
                    ui.label(tr(("Keep Fixture for offline use. Only save keys in the masked field. Setup finishes in local-only mode.","ใช้ Fixture เพื่อทำงานออฟไลน์ ใส่คีย์ในช่องปิดบังเท่านั้น เมื่อเสร็จจะกลับสู่โหมดในเครื่อง")));
                    self.brain.panel(ui,&mut self.session,now,th,true,&mut self.screen);
                }
                3=>{
                    ui.heading(tr(("Readiness check","ตรวจความพร้อม")));
                    ui.label(tr(("Offline simulation ready • Real control locked","จำลองออฟไลน์พร้อม • ล็อกการควบคุมจริง")));
                    if self.brain.online{
                        ui.label(tr(("Brain connected. Check hardware and local model ports below.","เชื่อมต่อ Brain แล้ว ตรวจฮาร์ดแวร์และพอร์ตโมเดลในเครื่องด้านล่าง")));
                        self.brain.voice.debug(ui,&self.brain.link.tx,th);
                    }else{
                        ui.label(tr(("Brain unavailable or starting. Check runtime files and port 18765. Offline demos still work.","กำลังเริ่มหรือไม่พบ Brain ตรวจไฟล์ runtime และพอร์ต 18765 ยังสาธิตออฟไลน์ได้")));
                    }
                }
                _=>{}
            });
        });
    }
}
