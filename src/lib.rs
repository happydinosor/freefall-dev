//! Offline session. Only a typed preview can reach the in-memory desktop.
pub mod desktop;
pub mod dynamic;
pub mod link;
pub mod objective;
pub mod realtime;
pub mod workspace;
use desktop::{Drill, Engine, Kind, Policy, Profile, Status, millis};
use freefall_client_core::{
    backend::Capture,
    fakes::FakeCapture,
    privacy::CapturePlan,
    protocol::{Mode, brain::InputTextAppend},
    safety::{Decision, InputArbiter, check_mode},
};
use freefall_windows::hooks;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum State {
    #[default]
    Idle,
    Listening,
    Screen,
    Deciding,
    Planning,
    Waiting,
    Executing,
    Completed,
    Paused,
    Stopped,
    Error,
}
use State::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Preview {
    Notes,
    Greeting,
    Documents,
    Draft,
}
fn validate(raw: &str) -> Option<Preview> {
    check_mode(Mode::DryRun, Some(Mode::DryRun), false, false).ok()?;
    Some(match raw {
        "open:notes" => Preview::Notes,
        "type:hello" => Preview::Greeting,
        "go:documents" => Preview::Documents,
        "send:sample" => Preview::Draft,
        _ => return None,
    })
}
pub const CASES: &str = include_str!("../cases.tsv");
pub fn case(i: usize) -> Option<(&'static str, &'static str, &'static str)> {
    let mut fields = CASES.lines().nth(i)?.split('\t');
    let row = (fields.next()?, fields.next()?, fields.next()?);
    fields.next().is_none().then_some(row)
}
#[derive(Default)]
struct MockScreen {
    last: Option<Vec<u8>>,
}
impl MockScreen {
    fn changed(&mut self, frame: Vec<u8>) -> bool {
        if self.last.as_ref() == Some(&frame) {
            return false;
        }
        self.last = Some(frame);
        true
    }
    fn scan(&mut self) -> bool {
        let plan = CapturePlan {
            region: [0., 0., 1280., 800.],
            keep: None,
            windows: None,
        };
        FakeCapture::new()
            .grab(1, &plan)
            .is_ok_and(|f| self.changed(f.jpeg))
    }
}
fn voice(text: &str) -> InputTextAppend {
    InputTextAppend {
        text: text.into(),
        spoken: Some(true),
        routine_only: None,
        replay: None,
    }
}
#[derive(Default)]
pub struct Session {
    pub stop_us: Option<u128>,
    pub agent: realtime::Agent,
    pub engine: Engine,
    pub policy: Policy,
    drill: Option<Drill>,
    approved: bool,
    state: State,
    resume: Option<State>,
    pending: Option<Preview>,
    desktop: Option<Preview>,
    generation: u64,
    scenario: usize,
    ai: bool,
    queue: std::collections::VecDeque<Preview>,
    pub finished: Vec<Preview>,
    observation: Option<u64>,
    screen: MockScreen,
    transcript: Option<InputTextAppend>,
    arbiter: InputArbiter,
    events: Vec<(u64, f64, State)>,
    start: f64,
    last: f64,
    end: Option<f64>,
    pub ask_all: bool,
    pub silent: bool,
    pub skip_screen: bool,
    pub thai_voice: bool,
}
impl Session {
    pub fn state(&self) -> State {
        self.state
    }
    pub fn id(&self) -> u64 {
        self.generation
    }
    /// Only synthetic, built-in transcripts are exposed to the status panel.
    pub fn sample(&self) -> Option<&str> {
        self.transcript
            .as_ref()
            .map(|payload| payload.text.as_str())
    }
    pub fn desktop(&self) -> Option<Preview> {
        self.desktop
    }
    pub fn pending(&self) -> Option<Preview> {
        self.pending
    }
    pub fn history(&self) -> &[(u64, f64, State)] {
        &self.events
    }
    pub fn elapsed(&self, t: f64) -> f64 {
        self.end.unwrap_or(t) - self.start
    }
    pub fn active(&self) -> bool {
        !matches!(self.state, Idle | Completed | Error | Stopped)
    }
    pub fn progress(&self) -> usize {
        match self.resume.unwrap_or(self.state) {
            Listening => 1,
            Screen => 2,
            Deciding if self.ai => 2,
            Planning if self.ai => 4,
            Planning => 3,
            Deciding => 4,
            Waiting => 5,
            Executing => 6,
            Completed => 7,
            _ => 0,
        }
    }
    fn set(&mut self, state: State, t: f64) {
        self.state = state;
        self.last = t;
        if !self.active() {
            self.agent.finish(state, t);
            self.engine.cancel();
            self.approved = false;
            self.drill = None;
            self.queue.clear();
            self.observation = None;
            self.pending = None;
            self.resume = None;
            self.transcript = None;
            self.screen = MockScreen::default();
            self.end = Some(t)
        }
        if self.events.len() == 250 {
            self.events.remove(0);
        }
        self.events.push((self.id(), t, state));
    }
    pub fn start(&mut self, i: usize, t: f64) {
        if self.active() || self.policy.profile != Profile::Simulation {
            return;
        }
        self.agent = Default::default();
        self.finished.clear();
        self.generation += 1;
        self.engine.begin(self.generation, millis(t), &self.policy);
        self.approved = false;
        self.start = t;
        self.end = None;
        self.desktop = None;
        self.ai = false;
        self.scenario = i;
        self.arbiter = InputArbiter::new();
        self.set(if self.silent { Screen } else { Listening }, t)
    }
    pub fn start_ai(&mut self, t: f64) {
        if self.active() || self.policy.profile != Profile::Simulation {
            return;
        }
        self.agent = Default::default();
        self.finished.clear();
        self.generation += 1;
        self.engine.begin(self.generation, millis(t), &self.policy);
        self.approved = false;
        self.ai = true;
        self.desktop = None;
        self.start = t;
        self.end = None;
        self.arbiter = InputArbiter::new();
        self.set(Deciding, t);
    }
    pub fn bind_frame(&mut self, id: u64) {
        if self.state == Deciding {
            self.engine.backend.view.vision_frame = Some(id);
            self.observation = Some(id)
        }
    }
    pub fn invalidate_frame(&mut self, current: Option<u64>, t: f64) {
        if self.observation.is_some() && self.observation != current {
            self.stop(t)
        }
    }
    pub fn plan(&mut self, id: u64, frame: Option<u64>, actions: &[String], t: f64) {
        if !self.ai || id != self.id() || self.state != Planning {
            return;
        }
        if self.observation != frame || !(1..=4).contains(&actions.len()) {
            self.set(Error, t);
            return;
        }
        let Some(mut steps) = actions
            .iter()
            .map(|a| validate(a))
            .collect::<Option<std::collections::VecDeque<_>>>()
        else {
            self.set(Error, t);
            return;
        };
        if self.agent.running() {
            return self.received(steps, t);
        }
        self.pending = steps.pop_front();
        self.queue = steps;
        self.gate(t)
    }
    fn gate(&mut self, t: f64) {
        let next = match self.pending {
            Some(p) if p == Preview::Draft || self.ask_all => Waiting,
            Some(_) => Executing,
            None => Error,
        };
        self.prepare(next, t)
    }
    fn prepare(&mut self, next: State, t: f64) {
        self.approved = false;
        if let Some(p) = self.pending
            && self.engine.propose(p.into(), millis(t)).is_err()
        {
            return self.set(Error, t);
        }
        self.set(next, t)
    }
    pub fn drill(&mut self, d: Drill, t: f64) {
        if self.active() || self.policy.profile != Profile::Simulation {
            return;
        }
        self.start_ai(t);
        self.drill = Some(d);
        if matches!(d, Drill::Emergency | Drill::Interrupt) {
            self.engine.backend.held.extend(["ctrl", "left"]);
        }
        let kind = match d {
            Drill::Action(k) => k,
            Drill::Deny => Kind::Draft,
            _ => Kind::Click,
        };
        if self.engine.propose(kind, millis(t)).is_err() {
            return self.set(Error, t);
        }
        self.set(Executing, t)
    }
    fn execute_one(&mut self, t: f64) -> bool {
        let Some(a) = self.engine.pending().cloned() else {
            return false;
        };
        let approved = std::mem::take(&mut self.approved);
        self.engine.execute(&a, approved, millis(t)) == Status::Verified
    }
    pub fn ai(&self) -> bool {
        self.ai
    }
    pub fn reply(&mut self, id: u64, action: Option<&str>, t: f64) {
        if !self.ai() || id != self.id() || !matches!(self.state, Deciding | Planning) {
            return;
        }
        if action == Some("planning") && self.state == Deciding {
            self.set(Planning, t);
            return;
        }
        if let Some(raw) = action
            && self.state == Planning
        {
            self.plan(id, None, &[raw.into()], t)
        } else {
            self.set(Error, t)
        }
    }
    pub fn pause(&mut self, t: f64) {
        if self.agent.running() {
            self.agent.toggle_pause();
        }
        if let Some(s) = self.resume.take() {
            self.set(s, t)
        } else if self.active() {
            self.resume = Some(self.state);
            self.set(Paused, t)
        }
    }
    pub fn stop(&mut self, t: f64) {
        if self.active() {
            self.set(Stopped, t)
        }
    }
    pub fn escape(&mut self, t: f64) {
        if let Some(e) = hooks::keyboard(hooks::WM_KEYDOWN, hooks::VK_ESCAPE, 0, t)
            && self.arbiter.observe(e, self.state == Executing) != Decision::Ignore
        {
            self.stop(t)
        }
    }
    pub fn confirm(&mut self, id: u64, action: u64, t: f64) {
        if self
            .engine
            .pending()
            .is_none_or(|a| a.session != id || a.id != action || millis(t) >= a.expires_ms)
        {
            return;
        }
        if id == self.id() && self.state == Waiting && self.pending.is_some() {
            self.approved = true;
            if let Some(a) = self.engine.pending() {
                self.agent.approve(a.id, t);
            }
            self.set(Executing, t)
        }
    }
    pub fn tick(&mut self, id: u64, t: f64) {
        if id == self.id() && self.active() && self.engine.expire(millis(t)) {
            return self.set(Error, t);
        }
        if id == self.id() && self.agent.running() {
            return self.pump(t);
        }
        if id != self.id() || t - self.last < 1.2 || !self.active() || self.state == Paused {
            return;
        }
        if let Some(d) = self.drill {
            let v = &mut self.engine.backend.view;
            match d {
                Drill::Moved => v.target.window.x += 40,
                Drill::Dialog => v.dialog = true,
                Drill::Stale => v.id += 1,
                Drill::Emergency | Drill::Interrupt => return self.stop(t),
                Drill::Uncertain => self.engine.backend.lose_next = true,
                _ => {}
            }
            let state = if self.execute_one(t) {
                Completed
            } else {
                Error
            };
            return self.set(state, t);
        }
        if self.ai() {
            if self.state == Executing {
                let Some(p) = self.pending.take() else {
                    return self.set(Error, t);
                };
                if !self.execute_one(t) {
                    return self.set(Error, t);
                }
                self.finished.push(p);
                self.desktop = Some(p);
                self.pending = self.queue.pop_front();
                if self.pending.is_some() {
                    self.gate(t)
                } else {
                    self.set(Completed, t)
                }
            }
            return;
        }
        let Some((goal, raw, route)) = case(self.scenario).filter(|_| self.scenario < 6) else {
            return self.set(Error, t);
        };
        let next = match self.state {
            Listening => {
                self.transcript = Some(voice(if self.thai_voice {
                    [
                        "เปิดโน้ต",
                        "พิมพ์คำทักทาย",
                        "ไปที่เอกสาร",
                        "ส่งข้อความ",
                        "คำขอไม่ปลอดภัย",
                        "หยุดฉุกเฉิน",
                    ][self.scenario]
                } else {
                    goal
                }));
                Screen
            }
            Screen => {
                if self.skip_screen || self.screen.scan() {
                    Planning
                } else {
                    Error
                }
            }
            Planning => {
                self.pending = validate(raw);
                if self.pending.is_some() {
                    Deciding
                } else {
                    Error
                }
            }
            Deciding => match (route, self.pending) {
                ("stop", _) => Stopped,
                ("ask", Some(_)) | ("show", Some(Preview::Draft)) => Waiting,
                ("show", Some(_)) if self.ask_all => Waiting,
                ("show", Some(_)) => Executing,
                _ => Error,
            },
            Executing => {
                if !self.execute_one(t) {
                    return self.set(Error, t);
                }
                self.desktop = self.pending.take();
                if self.desktop.is_some() {
                    Completed
                } else {
                    Error
                }
            }
            _ => return,
        };
        if self.state == Deciding && matches!(next, Waiting | Executing) {
            self.prepare(next, t)
        } else {
            self.set(next, t)
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn strict() {
        for s in [
            "",
            "open",
            "open:notes ",
            "send:sample\nopen:notes",
            "elevate:admin",
            "type:🔑",
        ] {
            assert_eq!(validate(s), None)
        }
    }
    #[test]
    fn changes() {
        let mut s = MockScreen::default();
        assert!(s.scan());
        assert!(!s.scan());
        assert!(s.changed(vec![0]));
    }
    #[test]
    fn privacy() {
        let mut s = Session {
            thai_voice: true,
            ..Default::default()
        };
        s.start(0, 0.);
        s.tick(1, 2.);
        assert_eq!(s.transcript.as_ref().unwrap().text, "เปิดโน้ต");
        s.stop(3.);
        assert!(s.transcript.is_none());
        assert!(!format!("{:?}", s.events).contains("เปิด"));
    }
}
