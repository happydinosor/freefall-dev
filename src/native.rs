use super::*;
use freefall_client_core::{backend::Capture, privacy::CapturePlan};
use freefall_windows::win::{self, capture::WinCapture, probe};
use windows::Win32::{
    Foundation::HANDLE, System::StationsAndDesktops::*, UI::HiDpi::GetDpiForWindow,
};

// Refuse locked, UAC, inaccessible or alternate desktops. Never switch desktops.
fn normal_desktop() -> Option<()> {
    let mut name = [0u16; 128];
    // SAFETY: the desktop handle is valid until closed, the byte count matches the buffer.
    unsafe {
        let desk = OpenInputDesktop(DESKTOP_CONTROL_FLAGS(0), false, DESKTOP_READOBJECTS).ok()?;
        let ok = GetUserObjectInformationW(
            HANDLE(desk.0),
            UOI_NAME,
            Some(name.as_mut_ptr().cast()),
            std::mem::size_of_val(&name) as u32,
            None,
        );
        CloseDesktop(desk).ok()?;
        ok.ok()?;
    }
    String::from_utf16_lossy(&name[..name.iter().position(|&c| c == 0)?])
        .eq_ignore_ascii_case("default")
        .then_some(())
}
fn exe(pid: u32) -> Option<String> {
    let path = probe::image_path(pid)?;
    Some(
        std::path::Path::new(&path)
            .file_name()?
            .to_str()?
            .to_lowercase(),
    )
}
pub fn sources() -> Option<Vec<Source>> {
    win::init().ok()?;
    normal_desktop()?;
    let cap = WinCapture::new(None).ok()?;
    let mut list = vec![];
    for d in cap.displays() {
        let rect = cap.display_bounds(d.id)?;
        list.push(Source {
            label: format!(
                "Monitor {} · {} × {} @ {},{}",
                d.id, rect[2], rect[3], rect[0], rect[1]
            ),
            display: d.id,
            rect,
            window: None,
        });
    }
    for (hwnd, w) in probe::windows() {
        if !w.on_screen || w.owner.pid == std::process::id() {
            continue;
        }
        let Some(name) = exe(w.owner.pid) else {
            continue;
        };
        // SAFETY: Win32 returns zero for a stale handle.
        let dpi = unsafe { GetDpiForWindow(probe::hwnd(hwnd)) };
        if dpi > 0 {
            list.push(Source {
                label: format!(
                    "{name} · #{hwnd} · {} × {} @ {},{} · {dpi} DPI",
                    w.rect[2], w.rect[3], w.rect[0], w.rect[1]
                ),
                display: 1,
                rect: w.rect,
                window: Some((hwnd, w.owner)),
            });
        }
    }
    Some(list)
}
pub struct Device(WinCapture);
impl Device {
    pub fn new(src: &Source) -> Option<Self> {
        win::init().ok()?;
        normal_desktop()?;
        Some(Self(WinCapture::new(src.window.map(|w| w.1)).ok()?))
    }
    fn check(&mut self, s: &Source, o: &Options) -> Option<()> {
        normal_desktop()?;
        self.0.refresh();
        if s.window.is_none() && self.0.display_bounds(s.display)? != s.rect {
            return None;
        }
        // Do not let upstream enumeration silently omit a protected process.
        let raw = probe::raw_windows();
        if raw.is_empty() {
            return None;
        }
        if s.window.is_none() {
            for w in raw
                .iter()
                .filter(|w| w.on_screen() && intersects(w.rect(), s.rect))
            {
                probe::start_time(freefall_windows::winlist::owner(w).0)?;
            }
        }
        let mut found = false;
        for (id, w) in freefall_windows::winlist::window_infos(&raw, &probe::start_time) {
            if !w.on_screen {
                continue;
            }
            if let Some((hwnd, owner)) = s.window {
                if owner != w.owner {
                    continue;
                }
                // Upstream composites all matching windows. Only accept a unique match.
                if found || id != hwnd || w.rect != s.rect {
                    return None;
                }
                found = true;
            } else if !intersects(s.rect, w.rect) {
                continue;
            }
            let name = exe(w.owner.pid)?;
            if [
                "keepass",
                "1password",
                "bitwarden",
                "credential",
                "logonui",
                "consent.exe",
                "windowsterminal",
                "applicationframehost",
            ]
            .iter()
            .any(|n| name.contains(n))
                || o.exclude
                    .split(',')
                    .map(str::trim)
                    .any(|n| !n.is_empty() && name.contains(&n.to_lowercase()))
            {
                return None;
            }
        }
        (s.window.is_none() || found).then_some(())
    }
    pub fn read(&mut self, s: &Source, o: &Options) -> Option<RgbImage> {
        self.check(s, o)?;
        let plan = CapturePlan {
            region: s.rect,
            keep: s.window.map(|_| vec![s.rect]),
            windows: s.window.map(|_| 1),
        };
        let f = self.0.grab(s.display, &plan).ok()?;
        self.check(s, o)?;
        if f.owner != s.window.map(|w| w.1) {
            return None;
        }
        Some(image::load_from_memory(&f.jpeg).ok()?.to_rgb8())
    }
}
