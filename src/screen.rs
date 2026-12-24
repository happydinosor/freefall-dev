//! Capture has no provider or action handles. Only reviewed JPEGs cross this boundary.
use eframe::egui::*;
use image::{Rgb, RgbImage, codecs::jpeg::JpegEncoder, imageops};
use serde::{Deserialize, Serialize};
use std::{
    sync::mpsc::{self, Receiver, SyncSender},
    time::{Duration, Instant},
};
#[cfg(windows)]
#[path = "native.rs"]
mod native;

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Source {
    pub label: String,
    pub display: u32,
    pub rect: [f64; 4],
    pub window: Option<(isize, freefall_client_core::privacy::TargetBinding)>,
}
#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Options {
    pub fps: u32,
    pub edge: u32,
    pub quality: u8,
    pub interval: u32,
    pub masks: Vec<[u32; 4]>,
    pub exclude: String,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            fps: 2,
            edge: 960,
            quality: 75,
            interval: 15,
            masks: vec![],
            exclude: "keepass,1password,bitwarden,password,credential".into(),
        }
    }
}
impl Options {
    pub fn valid(&self) -> bool {
        (1..=5).contains(&self.fps)
            && (320..=1280).contains(&self.edge)
            && (40..=90).contains(&self.quality)
            && (5..=600).contains(&self.interval)
            && self.masks.len() <= 8
            && self.masks.iter().all(|&[x, y, w, h]| {
                x < 100 && y < 100 && w > 0 && h > 0 && w <= 100 - x && h <= 100 - y
            })
    }
}
#[cfg(any(windows, test))]
pub fn intersects(a: [f64; 4], b: [f64; 4]) -> bool {
    (0..2).all(|i| a[i] < b[i] + b[i + 2] && b[i] < a[i] + a[i + 2])
}
fn fixture() -> RgbImage {
    RgbImage::from_fn(960, 540, |x, y| {
        Rgb(match (x, y) {
            (0..=180, _) => [20, 31, 50],
            (220..=905, 50..=95) => [65, 200, 180],
            (220..=905, 145..=180 | 220..=255 | 295..=330) => [102, 123, 155],
            (735..=905, 405..=470) => [52, 117, 230],
            _ => [238, 244, 250],
        })
    })
}
fn filter(mut input: RgbImage, o: &Options) -> Option<RgbImage> {
    if !o.valid() || input.width() == 0 || input.height() == 0 {
        return None;
    }
    let (w, h) = input.dimensions();
    for &[x, y, r, b] in &o.masks {
        let row = w as usize * 3;
        let left = (x * w / 100) as usize * 3;
        let right = ((x + r) * w).div_ceil(100) as usize * 3;
        for j in (y * h / 100)..((y + b) * h).div_ceil(100) {
            let offset = j as usize * row;
            input.as_mut()[offset + left..offset + right].fill(0);
        }
    }
    Some(input)
}
fn resize(input: &RgbImage, o: &Options) -> RgbImage {
    let (w, h) = input.dimensions();
    let n = w.max(h);
    imageops::resize(
        input,
        (w * o.edge / n).max(1),
        (h * o.edge / n).max(1),
        imageops::FilterType::Triangle,
    )
}
#[derive(Default)]
struct Processor {
    last: Option<RgbImage>,
    masked: Option<RgbImage>,
}
impl Processor {
    // Worker options are immutable for its lifetime. Never cache unfiltered pixels.
    fn process(&mut self, img: RgbImage, o: &Options) -> Option<Vec<u8>> {
        let input = filter(img, o)?;
        let rgb = if input.width().max(input.height()) > o.edge {
            if self.masked.as_ref() == Some(&input) {
                return Some(vec![]);
            }
            let scaled = resize(&input, o);
            self.masked = (input.as_raw().len() <= 6_291_456).then_some(input);
            scaled
        } else {
            self.masked = None;
            input
        };
        if self.last.as_ref() == Some(&rgb) {
            return Some(vec![]);
        }
        let mut data = Vec::new();
        JpegEncoder::new_with_quality(&mut data, o.quality)
            .encode_image(&rgb)
            .ok()?;
        if data.len() > 1_200_000 {
            return None;
        }
        self.last = Some(rgb);
        Some(data)
    }
}
struct Sample {
    at: Instant,
    data: Vec<u8>,
    pub(super) ms: u128,
}
struct Worker {
    tx: SyncSender<()>,
    rx: Receiver<Sample>,
    busy: bool,
}
impl Worker {
    fn open(src: Source, o: Options) -> Self {
        let (tx, requests) = mpsc::sync_channel(1);
        let (results, rx) = mpsc::sync_channel(1);
        std::thread::spawn(move || -> Option<()> {
            let mut proc = Processor::default();
            #[cfg(windows)]
            let mut device = if src.display != 0 {
                Some(native::Device::new(&src)?)
            } else {
                None
            };
            while requests.recv().is_ok() {
                let at = Instant::now();
                let img = if src.display == 0 {
                    fixture()
                } else {
                    #[cfg(windows)]
                    {
                        device.as_mut()?.read(&src, &o)?
                    }
                    #[cfg(not(windows))]
                    {
                        return None;
                    }
                };
                let data = proc.process(img, &o)?;
                results
                    .try_send(Sample {
                        at,
                        data,
                        ms: at.elapsed().as_millis(),
                    })
                    .ok()?;
            }
            Some(())
        });
        Self {
            tx,
            rx,
            busy: false,
        }
    }
    fn request(&mut self) -> bool {
        if self.busy || self.tx.try_send(()).is_err() {
            return false;
        }
        self.busy = true;
        true
    }
}
pub struct Frame {
    pub id: u64,
    pub jpeg: Vec<u8>,
    pub size: [usize; 2],
    at: Instant,
    pub texture: TextureHandle,
}
impl Frame {
    pub fn fresh(&self) -> bool {
        self.at.elapsed() < Duration::from_secs(60)
    }
}
#[derive(Default)]
pub struct Screen {
    pub options: Options,
    #[cfg(windows)]
    hardware: bool,
    sources: Vec<Source>,
    selected: usize,
    worker: Option<Worker>,
    consent: bool,
    pub frame: Option<Frame>,
    pub frozen: bool,
    pub failed: bool,
    count: u64,
    pub(super) duplicates: u64,
    pub(super) pressure: u64,
    pub(super) ms: u128,
    next: f64,
    delay: f64,
    last_send: Option<Instant>,
    sent_id: Option<u64>,
    pub(super) rate: Option<f64>,
    sample_at: Option<Instant>,
}
impl Screen {
    pub fn hardware_active(&self) -> bool {
        #[cfg(windows)]
        {
            self.hardware && self.live()
        }
        #[cfg(not(windows))]
        {
            false
        }
    }
    pub fn live(&self) -> bool {
        self.worker.is_some()
    }
    pub fn stop(&mut self) {
        self.rate = None;
        self.sample_at = None;
        self.worker = None;
        self.frame = None;
        self.frozen = false;
        self.consent = false;
    }
    fn start(&mut self) {
        if !self.consent || !self.options.valid() {
            self.failed = true;
            return;
        }
        let src = self.sources.get(self.selected).cloned().unwrap_or_default();
        self.stop();
        self.failed = false;
        self.next = 0.;
        self.delay = 0.;
        self.worker = Some(Worker::open(src, self.options.clone()));
    }
    pub fn ready(&self) -> bool {
        self.frozen
            && self
                .frame
                .as_ref()
                .is_some_and(|f| f.fresh() && Some(f.id) != self.sent_id)
            && self
                .last_send
                .is_none_or(|v| v.elapsed().as_secs() >= self.options.interval.into())
    }
    pub fn sent(&mut self) {
        self.sent_id = self.frame.as_ref().map(|f| f.id);
        self.last_send = Some(Instant::now());
    }
    pub fn poll(&mut self, ctx: &Context, t: f64) {
        if self.frame.as_ref().is_some_and(|f| !f.fresh()) && self.frozen {
            self.stop();
            self.failed = true;
            return;
        }
        let Some(w) = &mut self.worker else { return };
        if ctx.input(|i| i.viewport().minimized == Some(true)) {
            self.stop();
            return;
        }
        match w.rx.try_recv() {
            Err(mpsc::TryRecvError::Disconnected) => {
                self.stop();
                self.failed = true;
                return;
            }
            Ok(sample) => {
                w.busy = false;
                self.ms = sample.ms;
                if let Some(prev) = self.sample_at.replace(sample.at) {
                    let dt = sample.at.saturating_duration_since(prev).as_secs_f64();
                    self.rate = (dt > 0.).then(|| 1. / dt);
                }
                if sample.at.elapsed() > Duration::from_secs(4) {
                    self.stop();
                    self.failed = true;
                    return;
                }
                if sample.data.is_empty() {
                    self.duplicates += 1;
                    if let Some(f) = self.frame.as_mut() {
                        f.at = sample.at;
                    }
                    self.delay = (self.delay * 1.5).min(2.);
                } else {
                    let Ok(img) = image::load_from_memory(&sample.data) else {
                        self.stop();
                        self.failed = true;
                        return;
                    };
                    let rgb = img.to_rgb8();
                    let size = [rgb.width() as usize, rgb.height() as usize];
                    let texture = ctx.load_texture(
                        "review",
                        ColorImage::from_rgb(size, rgb.as_raw()),
                        TextureOptions::LINEAR,
                    );
                    self.count += 1;
                    self.frame = Some(Frame {
                        id: self.count,
                        jpeg: sample.data,
                        size,
                        at: sample.at,
                        texture,
                    });
                    self.delay = 1. / self.options.fps as f64;
                }
            }
            _ => {}
        }
        if t >= self.next {
            if !w.request() {
                self.pressure += 1
            }
            self.next = t + self.delay.max(1. / self.options.fps as f64);
        }
    }
    pub fn panel(&mut self, ui: &mut Ui, th: bool, locked: bool) {
        let l = |a, b| if th { b } else { a };
        if self.sources.is_empty() {
            self.sources.push(Source {
                label: "Synthetic / 960 × 540".into(),
                ..Default::default()
            });
        }
        if self.failed {
            ui.colored_label(Color32::LIGHT_RED,l("Unavailable, expired or blocked. Check masks and exclusions, refresh and retry.","หมดเวลาหรือถูกปิดกั้น ตรวจสอบหน้ากากแล้วลองใหม่"));
        }
        ui.horizontal_wrapped(|ui| {
            if self.live() {
                if ui
                    .add_enabled(
                        self.frame.as_ref().is_some_and(Frame::fresh),
                        Button::new(l("Pause & review", "พักและตรวจสอบ")),
                    )
                    .clicked()
                {
                    self.rate = None;
                    self.sample_at = None;
                    self.worker = None;
                    self.frozen = true;
                }
            } else if self.frozen
                && !locked
                && ui.button(l("Resume local capture", "จับภาพต่อ")).clicked()
            {
                self.consent = true;
                self.start();
            }
            if !locked && ui.button(l("Stop & erase", "หยุดและล้าง")).clicked()
            {
                self.stop()
            }
            ui.monospace(format!(
                "{} frames · {} duplicates · {} busy · {} ms",
                self.count, self.duplicates, self.pressure, self.ms
            ));
        });
        if (self.live() || self.frozen)
            && let Some(src) = self.sources.get(self.selected)
        {
            ui.label(&src.label);
        }
        if self.frozen {
            ui.label(l(
                "Frozen · open AI task to approve one request",
                "หยุดภาพ · ไปที่งาน AI เพื่ออนุญาตส่งครั้งเดียว",
            ));
        }
        if let Some(f) = &self.frame {
            ui.small(format!(
                "UTC epoch {} · preview RGBA {} KiB · target {:.1} fps",
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs()
                    .saturating_sub(f.at.elapsed().as_secs()),
                f.size[0] * f.size[1] / 256,
                1. / self.delay.max(0.2)
            ));
            ui.label(format!(
                "#{} · {} × {} · {} B · {:.1}s ago",
                f.id,
                f.size[0],
                f.size[1],
                f.jpeg.len(),
                f.at.elapsed().as_secs_f32()
            ));
            ui.add(Image::new(&f.texture).max_size(vec2(ui.available_width(), 245.)));
        }
        if self.live() || self.frozen {
            return;
        }
        ui.add_enabled_ui(!locked, |ui| {
            #[cfg(windows)]
            if ui
                .checkbox(
                    &mut self.hardware,
                    l("Enable native capture for this launch", "เปิดจับภาพจริงครั้งนี้"),
                )
                .changed()
            {
                self.sources.truncate(1);
                self.selected = 0;
                self.consent = false;
            }
            #[cfg(windows)]
            if self.hardware
                && ui
                    .button(l("Refresh monitors and windows", "ค้นหาจอและหน้าต่าง"))
                    .clicked()
            {
                self.sources.truncate(1);
                self.selected = 0;
                self.consent = false;
                if let Ok(Some(list)) = std::thread::spawn(native::sources).join() {
                    self.failed = list.is_empty();
                    self.sources.extend(list)
                } else {
                    self.failed = true
                }
            }
            let old = self.selected;
            ComboBox::from_id_salt("source")
                .selected_text(&self.sources[old].label)
                .show_ui(ui, |ui| {
                    for (i, src) in self.sources.iter().enumerate() {
                        ui.selectable_value(&mut self.selected, i, &src.label);
                    }
                });
            if old != self.selected {
                self.consent = false
            }
            let o = &mut self.options;
            ui.horizontal_wrapped(|ui| {
                ui.label(l(
                    "FPS / max pixels / JPEG quality / send interval (s)",
                    "เฟรมต่อวินาที / ขนาด / คุณภาพ / ช่วงส่ง",
                ));
                ui.add(DragValue::new(&mut o.fps).range(1..=5));
                ui.add(DragValue::new(&mut o.edge).range(320..=1280));
                ui.add(DragValue::new(&mut o.quality).range(40..=90));
                ui.add(DragValue::new(&mut o.interval).range(5..=600));
            });
            ui.label(l(
                "Block apps containing (comma separated)",
                "ปิดกั้นชื่อแอป คั่นด้วยจุลภาค",
            ));
            ui.text_edit_singleline(&mut o.exclude);
            if o.masks.len() < 8
                && ui
                    .button(l(
                        "Add black mask · x y width height (%)",
                        "เพิ่มหน้ากากดำ (%)",
                    ))
                    .clicked()
            {
                o.masks.push([0, 0, 25, 25]);
                self.consent = false
            }
            o.masks.retain_mut(|mask| {
                ui.horizontal(|ui| {
                    for n in mask {
                        ui.add(DragValue::new(n).range(0..=100));
                    }
                    !ui.button(l("Remove", "ลบ")).clicked()
                })
                .inner
            });
            ui.checkbox(
                &mut self.consent,
                l(
                    "I consent to local capture of this source",
                    "ยินยอมจับภาพแหล่งนี้ในเครื่อง",
                ),
            );
            if ui
                .add_enabled(
                    self.consent && o.valid(),
                    Button::new(l("Start local preview", "เริ่มดูภาพในเครื่อง")),
                )
                .clicked()
            {
                self.start();
            }
        });
    }
}

#[cfg(windows)]
impl Screen {
    pub fn inspect(
        &self,
        stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    ) -> Option<Receiver<Option<Vec<String>>>> {
        if !self.hardware
            || !self.frozen
            || !self.options.masks.is_empty()
            || !self.frame.as_ref()?.fresh()
        {
            return None;
        }
        let src = self.sources.get(self.selected)?.clone();
        src.window?;
        let options = self.options.clone();
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(3));
            if !stop.load(std::sync::atomic::Ordering::Acquire) {
                let _ = tx.send(native::inspect(src, options, stop));
            }
        });
        Some(rx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inflight_filtered_results_cannot_revive_stopped_sessions() {
        use freefall_demo::{Session, realtime::Scenario};
        let (submit, frames) = std::sync::mpsc::sync_channel::<(u8, RgbImage)>(1);
        let (return_frame, results) = std::sync::mpsc::sync_channel(1);
        let worker = std::thread::spawn(move || {
            let opts = Options {
                masks: vec![[0, 0, 50, 100]],
                ..Default::default()
            };
            let mut processor = Processor::default();
            for (id, image) in frames {
                let bytes = processor.process(image, &opts).unwrap();
                return_frame.send((id, bytes)).unwrap();
            }
        });
        let mut session = Session::default();
        for i in 0..120u8 {
            let mut frame = RgbImage::from_pixel(64, 32, Rgb([i / 2; 3]));
            frame.put_pixel(4, 4, Rgb([i; 3]));
            let now = f64::from(i);
            session.scenario(Scenario::Mixed, now);
            let old = session.id();
            submit.send((i, frame)).unwrap();
            session.emergency(now + 0.01);
            let (id, bytes) = results.recv().unwrap();
            assert_eq!(i, id);
            assert_eq!(bytes.is_empty(), i % 2 == 1);
            if !bytes.is_empty() {
                assert_eq!(
                    image::load_from_memory(&bytes)
                        .unwrap()
                        .to_rgb8()
                        .get_pixel(4, 4)
                        .0,
                    [0; 3]
                );
            }
            session.reply(old, Some("open:notes"), now + 0.2);
            session.tick(old, now + 0.3);
            assert!(!session.active() && session.finished.is_empty());
        }
        drop(submit);
        worker.join().unwrap();
    }
    #[test]
    fn duplicate_changed_and_masked() {
        let mut p = Processor::default();
        let mut o = Options {
            masks: vec![[0, 0, 25, 100]],
            ..Default::default()
        };
        let mut f = RgbImage::from_pixel(160, 90, Rgb([255; 3]));
        let first = p.process(f.clone(), &o).unwrap();
        assert_eq!(
            image::load_from_memory(&first)
                .unwrap()
                .to_rgb8()
                .get_pixel(2, 5)
                .0,
            [0; 3]
        );
        f.put_pixel(10, 10, Rgb([4; 3]));
        assert!(p.process(f.clone(), &o).unwrap().is_empty());
        f.put_pixel(100, 60, Rgb([4; 3]));
        assert!(!p.process(f.clone(), &o).unwrap().is_empty());
        o.masks.push([99, 0, 2, 5]);
        assert!(p.process(f, &o).is_none());
    }
    #[test]
    fn consent_backpressure_and_stop() {
        let mut s = Screen::default();
        s.start();
        assert!(!s.live());
        s.consent = true;
        s.start();
        let worker = s.worker.as_mut().unwrap();
        assert!(worker.request());
        assert!(!worker.request());
        s.stop();
        assert!(!s.ready() && !s.live() && !s.consent);
    }
    #[test]
    fn expiry_and_transmission_interval() {
        let ctx = Context::default();
        let mut s = Screen {
            frozen: true,
            frame: Some(Frame {
                id: 1,
                jpeg: vec![],
                size: [1, 1],
                at: Instant::now(),
                texture: ctx.load_texture(
                    "test",
                    ColorImage::new([1, 1], Color32::BLACK),
                    TextureOptions::default(),
                ),
            }),
            ..Default::default()
        };
        assert!(s.ready());
        s.sent();
        assert!(!s.ready());
        s.last_send = None;
        assert!(!s.ready());
        s.frame.as_mut().unwrap().id += 1;
        assert!(s.ready());
        s.frame.as_mut().unwrap().at -= Duration::from_secs(61);
        s.poll(&ctx, 1.);
        assert!(s.frame.is_none() && !s.ready());
    }
    #[test]
    fn resized_cache_never_reuses_private_pixels() {
        let mut p = Processor::default();
        let mut o = Options {
            edge: 320,
            masks: vec![[0, 0, 50, 100]],
            ..Options::default()
        };
        let mut img = RgbImage::from_pixel(480, 80, Rgb([12; 3]));
        assert!(!p.process(img.clone(), &o).unwrap().is_empty());
        assert_eq!(p.masked.as_ref().unwrap().get_pixel(1, 2).0, [0; 3]);
        img.put_pixel(1, 2, Rgb([255; 3]));
        assert!(p.process(img.clone(), &o).unwrap().is_empty());
        o.masks.clear();
        assert!(!p.process(img, &o).unwrap().is_empty());
    }
    #[test]
    fn signed_monitor_geometry() {
        let left = [-1920., -120., 1920., 1080.];
        assert!(intersects(left, [-15., 0., 60., 100.]));
        assert!(!intersects(left, [0., 0., 60., 100.]));
        let src = freefall_windows::frame::Bgra::black(50, 30);
        let crop = freefall_windows::frame::crop(&src, [-50., -10.], [-30., 0., 20., 15.]).unwrap();
        assert_eq!((crop.width, crop.height), (20, 15));
    }
}

#[test]
#[ignore = "manual timing sample"]
fn performance_sample() {
    use freefall_demo::desktop::*;
    use std::hint::black_box;
    fn sample(label: &str, n: usize, mut f: impl FnMut()) {
        let mut times = Vec::new();
        for _ in 0..n {
            let start = Instant::now();
            f();
            times.push(start.elapsed().as_nanos());
        }
        times.sort_unstable();
        println!(
            "PERF {label} {n} {} {} {}",
            times[n / 2],
            times[n * 95 / 100],
            times[n * 99 / 100]
        );
    }
    let mut proc = Processor::default();
    let mut img = RgbImage::new(480, 270);
    let opts = Options {
        edge: 320,
        masks: vec![[0, 0, 20, 20]],
        ..Default::default()
    };
    proc.process(img.clone(), &opts).unwrap();
    sample("filter_clone", 100, || {
        black_box(filter(img.clone(), &opts).unwrap());
    });
    let filtered = filter(img.clone(), &opts).unwrap();
    sample("scale", 100, || {
        black_box(resize(&filtered, &opts));
    });
    let scaled = resize(&filtered, &opts);
    sample("encode", 100, || {
        let mut data = Vec::new();
        JpegEncoder::new_with_quality(&mut data, opts.quality)
            .encode_image(&scaled)
            .unwrap();
        black_box(data);
    });
    sample("masked_duplicate", 100, || {
        assert!(proc.process(img.clone(), &opts).unwrap().is_empty())
    });
    sample("masked_change", 100, || {
        img.get_pixel_mut(400, 200)[0] ^= 255;
        assert!(!proc.process(img.clone(), &opts).unwrap().is_empty());
    });
    sample("transcript", 10000, || {
        assert!(super::voice::complete(black_box("Freefall เปิด Notes")))
    });
    let mut e: Engine = Engine::default();
    e.begin(1, 0, &Policy::default());
    let a = e.propose(Kind::Open, 10).unwrap();
    sample("apply", 10000, || e.backend.apply(black_box(&a)).unwrap());
    sample("verify", 10000, || {
        assert_eq!(
            black_box(e.backend.observe().unwrap()).effect,
            Some(a.expected)
        )
    });
}
