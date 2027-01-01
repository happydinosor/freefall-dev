//! One child and one authenticated loopback connection per UI instance.
use serde_json::{Value, json};
use std::{
    io::{self, BufRead, BufReader},
    net::{SocketAddr, TcpStream},
    path::PathBuf,
    process::{Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, SyncSender},
    },
    thread,
    time::{Duration, Instant},
};
use tungstenite::{Message, client::IntoClientRequest};
const SECOND: Duration = Duration::from_secs(1);

// Saturation must never block the UI or drop a stop while continuing work.
pub struct Outbox {
    tx: SyncSender<Value>,
    abort: Arc<AtomicBool>,
}
impl Outbox {
    pub fn channel(cap: usize) -> (Self, Receiver<Value>) {
        let (tx, rx) = mpsc::sync_channel(cap);
        (
            Self {
                tx,
                abort: Arc::default(),
            },
            rx,
        )
    }
    pub fn send(&self, v: Value) -> Result<(), mpsc::TrySendError<Value>> {
        self.tx
            .try_send(v)
            .inspect_err(|_| self.abort.store(true, Ordering::Release))
    }
}
pub struct Link {
    pub tx: Outbox,
    pub rx: Receiver<Value>,
    worker: Option<thread::JoinHandle<()>>,
}
impl Default for Link {
    fn default() -> Self {
        let (tx, commands) = Outbox::channel(32);
        let abort = tx.abort.clone();
        let (events, rx) = mpsc::sync_channel(128);
        let worker = thread::spawn(move || {
            let mut failures = 0;
            loop {
                abort.store(false, Ordering::Release);
                if events.send(json!({"type":"starting"})).is_err() {
                    break;
                }
                let mut connected = false;
                let _ = launch(&commands, &events, &abort, &mut connected);
                failures = if connected { 0 } else { failures + 1 };
                while commands.try_recv().is_ok() {}
                if events.send(json!({"type":"offline"})).is_err() {
                    break;
                }
                // Drop requests from the old connection. Never replay on recovery.
                loop {
                    match commands.recv_timeout(SECOND * 5) {
                        Ok(v) if v["type"] == "retry" => break,
                        Ok(v) if v["type"] == "shutdown" => return,
                        Ok(_) => continue,
                        Err(mpsc::RecvTimeoutError::Timeout) if failures < 3 => break,
                        Err(mpsc::RecvTimeoutError::Timeout) => continue,
                        Err(_) => return,
                    }
                }
            }
        });
        Self {
            tx,
            rx,
            worker: Some(worker),
        }
    }
}
impl Link {
    pub fn emergency(&self) {
        self.tx.abort.store(true, Ordering::Release);
    }
}
impl Drop for Link {
    fn drop(&mut self) {
        // Disconnect the event channel to prevent restart after intentional close.
        self.rx = mpsc::channel().1;
        self.emergency();
        self.tx = Outbox::channel(1).0;
        if let Some(w) = self.worker.take() {
            let _ = w.join();
        }
    }
}
fn launch(
    commands: &Receiver<Value>,
    events: &SyncSender<Value>,
    abort: &AtomicBool,
    connected: &mut bool,
) -> Option<()> {
    let exe = std::env::current_exe().ok()?;
    let root = if cfg!(debug_assertions) {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
    } else {
        exe.parent()?
    };
    let venv = root.join(if cfg!(windows) {
        ".venv/Scripts/python.exe"
    } else {
        ".venv/bin/python"
    });
    let python = if cfg!(windows) && !cfg!(debug_assertions) {
        root.join("runtime/python.exe")
    } else if venv.exists() || !cfg!(debug_assertions) {
        venv
    } else {
        PathBuf::from(if cfg!(windows) {
            "python.exe"
        } else {
            "python3"
        })
    };
    let mut cmd = Command::new(python);
    cmd.env("FREEFALL_DATA_ROOT", data_root());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let bench = std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--planner-bench");
    cmd.args(["-I", "-B"]).arg(root.join("brain.py"));
    if bench {
        cmd.arg("--synthetic-planner");
    }
    let mut child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(if bench {
            Stdio::inherit()
        } else {
            Stdio::null()
        })
        .spawn()
        .ok()?;
    let stdout = child.stdout.take()?;
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(BufReader::new(stdout).lines().next());
    });
    if let Ok(Some(Ok(token))) = rx.recv_timeout(SECOND * 10) {
        let _ = serve(&token, commands, events, abort, connected);
    }
    for _ in 0..20 {
        if child.try_wait().ok()?.is_some() {
            return Some(());
        }
        thread::sleep(Duration::from_millis(50));
    }
    let _ = child.kill();
    let _ = child.wait();
    Some(())
}
fn serve(
    token: &str,
    commands: &Receiver<Value>,
    events: &SyncSender<Value>,
    abort: &AtomicBool,
    connected: &mut bool,
) -> Option<()> {
    let socket =
        TcpStream::connect_timeout(&SocketAddr::from(([127, 0, 0, 1], 18765)), SECOND).ok()?;
    socket.set_read_timeout(Some(SECOND * 2)).ok()?;
    socket.set_write_timeout(Some(SECOND * 2)).ok()?;
    let mut req = freefall_client_core::protocol::DEFAULT_BRAIN_URL
        .replace(":8765/", ":18765/")
        .into_client_request()
        .ok()?;
    req.headers_mut()
        .insert("Authorization", format!("Bearer {token}").parse().ok()?);
    let (mut ws, _) = tungstenite::client(req, socket).ok()?;
    ws.get_mut()
        .set_read_timeout(Some(Duration::from_millis(60)))
        .ok()?;
    let mut ping = Instant::now() - SECOND * 5;
    let mut last = Instant::now();
    while last.elapsed() < SECOND * 9 && !abort.load(Ordering::Acquire) {
        if ping.elapsed() > SECOND * 2 {
            ws.send(Message::text(r#"{"type":"ping","id":0,"data":{}}"#))
                .ok()?;
            ping = Instant::now();
        }
        while let Ok(mut v) = commands.try_recv() {
            if abort.load(Ordering::Acquire) {
                return None;
            }
            if v["type"] == "retry" {
                continue;
            }
            let end = v["type"] == "shutdown";
            v["session"] = json!("simulation");
            v["ts"] = json!(std::time::UNIX_EPOCH.elapsed().ok()?.as_secs_f64());
            if end {
                v["id"] = json!(0);
                v["data"] = json!({});
            }
            v["id"] = json!(v["id"].to_string());
            // Keep the actual text frame compatible with Freefall v1. Profile
            // setup, vault operations and lifecycle are private extensions.
            if v["type"] == "input.text.append" {
                if v["data"]["op"] == "run" {
                    let text = v["data"].as_object_mut()?.remove("text")?;
                    v["type"] = json!("simulation.configure");
                    if abort.load(Ordering::Acquire) {
                        return None;
                    }
                    ws.send(Message::text(v.to_string())).ok()?;
                    v["type"] = json!(freefall_client_core::protocol::ev::INPUT_TEXT_APPEND);
                    v["data"] = json!({"text":text});
                } else {
                    v["type"] = json!("simulation.settings");
                }
            }
            if abort.load(Ordering::Acquire) {
                return None;
            }
            ws.send(Message::text(v.to_string())).ok()?;
            if end {
                return Some(());
            }
        }
        match ws.read() {
            Ok(Message::Text(text)) => {
                let v: Value = serde_json::from_str(&text).ok()?;
                if v["type"] == "pong" {
                    *connected = true;
                    last = Instant::now();
                }
                let mut v = v;
                if let Some(id) = v["id"].as_str() {
                    v["id"] = json!(id.parse::<u64>().ok()?);
                }
                events.try_send(v).ok()?;
            }
            Err(tungstenite::Error::Io(e))
                if matches!(
                    e.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                ) => {}
            Ok(Message::Ping(_) | Message::Pong(_)) => {}
            _ => break,
        }
    }
    None
}

pub fn data_root() -> PathBuf {
    if let Ok(exe) = std::env::current_exe()
        && let Some(root) = exe.parent()
        && root.join("portable.flag").is_file()
    {
        return root.join("Data");
    }
    PathBuf::from(
        std::env::var_os("LOCALAPPDATA")
            .or_else(|| std::env::var_os("HOME"))
            .unwrap_or_default(),
    )
    .join("Freefall")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn full_outbox_aborts_instead_of_blocking_stop() {
        let (tx, _rx) = Outbox::channel(1);
        tx.send(json!({})).unwrap();
        assert!(tx.send(json!({"type":"cancel"})).is_err());
        assert!(tx.abort.load(Ordering::Acquire));
    }
}
