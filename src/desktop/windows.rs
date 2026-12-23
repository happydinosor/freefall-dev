//! Windows-only passive stop listener. The drive adapter has no constructible permit.
use super::{Action, GREETING, Kind, Param, Status};
use ::windows::Win32::UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*};
use freefall_client_core::{
    backend::Input,
    lines::Button,
    plan::PlannedEvent as Event,
    privacy::TargetBinding,
    protocol::Mode,
    safety::{Decision, InputArbiter},
};
use freefall_windows::win::{input::WinInput, monitor::Monitor, probe};
use std::{
    sync::mpsc::{self, Receiver, Sender},
    thread,
    time::Duration,
};

pub struct SafetyMonitor {
    monitor: Monitor,
    arbiter: InputArbiter,
    quit: Sender<()>,
    signal: Receiver<()>,
}
impl SafetyMonitor {
    pub fn start() -> Option<Self> {
        let monitor = Monitor::start().ok()?;
        let (quit, exit) = mpsc::channel();
        let (tx, signal) = mpsc::sync_channel(1);
        let (ready, rx) = mpsc::channel();
        thread::spawn(move || {
            // SAFETY: thread-local registration, no event interception or foreign pointers.
            unsafe {
                if RegisterHotKey(
                    None,
                    1,
                    MOD_CONTROL | MOD_SHIFT | MOD_NOREPEAT,
                    u32::from(VK_F11.0),
                )
                .is_err()
                {
                    return;
                }
                let _ = ready.send(());
                let mut msg = MSG::default();
                while matches!(
                    exit.recv_timeout(Duration::from_millis(15)),
                    Err(mpsc::RecvTimeoutError::Timeout)
                ) {
                    if PeekMessageW(&mut msg, None, WM_HOTKEY, WM_HOTKEY, PM_REMOVE).as_bool() {
                        let _ = tx.try_send(());
                    }
                }
                let _ = UnregisterHotKey(None, 1);
            }
        });
        rx.recv_timeout(Duration::from_secs(1)).ok()?;
        Some(Self {
            monitor,
            arbiter: InputArbiter::new(),
            quit,
            signal,
        })
    }
    pub fn stop_requested(&mut self, armed: bool) -> bool {
        !matches!(self.signal.try_recv(), Err(mpsc::TryRecvError::Empty))
            || self
                .monitor
                .drain()
                .into_iter()
                .any(|e| self.arbiter.observe(e, armed) != Decision::Ignore)
    }
}
impl Drop for SafetyMonitor {
    fn drop(&mut self) {
        let _ = self.quit.send(());
    }
}

fn events(a: &Action) -> Result<Vec<Event>, Status> {
    use Event::*;
    let at = |[x, y]: [i32; 2]| MouseMove {
        x: x.into(),
        y: y.into(),
    };
    let down = |s: &str| KeyDown { key: s.into() };
    let up = |s: &str| KeyUp { key: s.into() };
    Ok(match (a.kind, a.parameters) {
        (Kind::Move, Param::Point(p)) => vec![at(p)],
        (Kind::Click | Kind::DoubleClick | Kind::RightClick, Param::Point(p)) => {
            let button = if a.kind == Kind::RightClick {
                Button::Right
            } else {
                Button::Left
            };
            let mut v = vec![at(p), MouseDown { button }, MouseUp { button }];
            if a.kind == Kind::DoubleClick {
                v.extend([MouseDown { button }, MouseUp { button }])
            }
            v
        }
        (Kind::Drag, Param::DragTo(p)) => vec![
            at(a.target
                .bounds
                .map([10, 10], a.target.dpi)
                .ok_or(Status::Blocked)?),
            MouseDown {
                button: Button::Left,
            },
            at(p),
            MouseUp {
                button: Button::Left,
            },
        ],
        (Kind::Scroll, Param::DownThree) => vec![Scroll { dx: 0, dy: -3 }],
        (Kind::Type, Param::Greeting) => vec![Unicode {
            text: GREETING.into(),
        }],
        (Kind::Key, Param::Home) => vec![down("home"), up("home")],
        (Kind::Shortcut, Param::SelectAll) => vec![down("ctrl"), down("a"), up("a"), up("ctrl")],
        _ => return Err(Status::Blocked),
    })
}
// Deliberately no runtime route, environment switch, or feature that can mint this.
#[allow(dead_code)]
enum Validated {}
#[allow(dead_code)]
impl Validated {
    fn post(&self, a: &Action) -> Result<(), Status> {
        let t = a.target;
        let h = probe::hwnd(t.hwnd as isize);
        if probe::pid_of(h) != t.pid || probe::start_time(t.pid) != Some(t.created) {
            return Err(Status::Stale);
        }
        // SAFETY: standard foreground checks, no thread attachment or elevation.
        if a.kind == Kind::Switch {
            return unsafe { SetForegroundWindow(h) }
                .ok()
                .map_err(|_| Status::Blocked);
        }
        if unsafe { GetForegroundWindow() } != h {
            return Err(Status::Stale);
        }
        if a.kind == Kind::Open {
            // Fixed application only, no shell or caller-supplied arguments.
            let mut dir = [0u16; 512];
            let n = unsafe {
                ::windows::Win32::System::SystemInformation::GetSystemDirectoryW(Some(&mut dir))
            } as usize;
            if n == 0 || n >= dir.len() {
                return Err(Status::Blocked);
            }
            let dir = String::from_utf16(&dir[..n]).map_err(|_| Status::Blocked)?;
            std::process::Command::new(std::path::Path::new(&dir).join("notepad.exe"))
                .spawn()
                .map_err(|_| Status::Failed)?;
            return Ok(());
        }
        let mut input = WinInput::default();
        let result = input.post(
            &events(a)?,
            Mode::Drive,
            Some(TargetBinding {
                pid: t.pid,
                start_time: t.created,
            }),
        );
        input.release_all().map_err(|_| Status::Failed)?;
        result.map(|_| ()).map_err(|_| Status::Blocked)
    }
}
