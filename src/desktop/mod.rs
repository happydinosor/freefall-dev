//! Closed action vocabulary. UI text and model data confer no authority.
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
#[cfg(windows)]
pub mod windows;
use crate::Preview;

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Profile {
    #[default]
    Simulation,
    ObserveOnly,
    Supervised,
    Restricted,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum App {
    Sheet,
    Editor,
    Files,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Kind {
    Format,
    Rename,
    Read,
    Open,
    Type,
    Folder,
    Switch,
    Scroll,
    Move,
    Click,
    DoubleClick,
    RightClick,
    Drag,
    Key,
    Shortcut,
    Draft,
}
pub const KINDS: [Kind; 13] = [
    Kind::Open,
    Kind::Type,
    Kind::Folder,
    Kind::Switch,
    Kind::Scroll,
    Kind::Move,
    Kind::Click,
    Kind::DoubleClick,
    Kind::RightClick,
    Kind::Drag,
    Kind::Key,
    Kind::Shortcut,
    Kind::Draft,
];
impl From<Preview> for Kind {
    fn from(p: Preview) -> Self {
        match p {
            Preview::Notes => Self::Open,
            Preview::Greeting => Self::Type,
            Preview::Documents => Self::Folder,
            Preview::Draft => Self::Draft,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Risk {
    Routine,
    Sensitive,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Param {
    Editor,
    Greeting,
    Documents,
    Files,
    DownThree,
    Point([i32; 2]),
    DragTo([i32; 2]),
    Home,
    SelectAll,
    Sample,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {
    Opened,
    Typed,
    Navigated,
    Switched,
    Scrolled,
    Moved,
    Selected,
    Activated,
    Menu,
    Dragged,
    Home,
    AllSelected,
    Drafted,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}
impl Rect {
    pub fn contains(self, [x, y]: [i32; 2]) -> bool {
        x >= self.x
            && y >= self.y
            && self.x.checked_add(self.w).is_some_and(|r| x < r)
            && self.y.checked_add(self.h).is_some_and(|b| y < b)
    }
    /// Window or monitor origin in physical pixels, offsets in DIPs.
    pub fn map_on(self, offset: [i32; 2], dpi: u32, displays: &[Rect]) -> Option<[i32; 2]> {
        let p = self.map(offset, dpi)?;
        (displays.iter().filter(|d| d.contains(p)).count() == 1).then_some(p)
    }
    pub fn map(self, offset: [i32; 2], dpi: u32) -> Option<[i32; 2]> {
        if !(48..=960).contains(&dpi) {
            return None;
        }
        let scale = |n: i32| i32::try_from(i64::from(n) * i64::from(dpi) / 96).ok();
        if offset.iter().any(|v| *v < 0) {
            return None;
        }
        let p = [
            self.x.checked_add(scale(offset[0])?)?,
            self.y.checked_add(scale(offset[1])?)?,
        ];
        self.contains(p).then_some(p)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Target {
    pub app: App,
    pub hwnd: u64,
    pub pid: u32,
    pub created: u64,
    pub element: u64,
    pub window: Rect,
    pub bounds: Rect,
    pub dpi: u32,
    pub display_epoch: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Observation {
    pub id: u64,
    pub target: Target,
    pub foreground: u64,
    pub focus: u64,
    pub dialog: bool,
    pub effect: Option<Outcome>,
    pub vision_frame: Option<u64>,
    pub greeting: bool,
    pub folder: bool,
    pub draft: bool,
    pub scroll: i32,
    pub cursor: [i32; 2],
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Action {
    pub version: u8,
    pub session: u64,
    pub id: u64,
    pub observation: u64,
    pub kind: Kind,
    pub target: Target,
    pub parameters: Param,
    pub risk: Risk,
    pub confirmation: bool,
    pub expires_ms: u64,
    pub expected: Outcome,
}
pub const GREETING: &str = "สวัสดี Hello";
impl Action {
    fn issue(session: u64, id: u64, o: Observation, kind: Kind, expires_ms: u64) -> Option<Self> {
        let t = o.target;
        let displays = [
            Rect {
                x: -1280,
                y: 0,
                w: 1280,
                h: 800,
            },
            Rect {
                x: 0,
                y: 0,
                w: 1920,
                h: 1080,
            },
        ];
        let point = Param::Point(t.bounds.map_on([10, 10], t.dpi, &displays)?);
        let (parameters, expected) = match kind {
            Kind::Format | Kind::Rename | Kind::Read => return None,
            Kind::Open => (Param::Editor, Outcome::Opened),
            Kind::Type => (Param::Greeting, Outcome::Typed),
            Kind::Folder => (Param::Documents, Outcome::Navigated),
            Kind::Switch => (Param::Files, Outcome::Switched),
            Kind::Scroll => (Param::DownThree, Outcome::Scrolled),
            Kind::Move => (point, Outcome::Moved),
            Kind::Click => (point, Outcome::Selected),
            Kind::DoubleClick => (point, Outcome::Activated),
            Kind::RightClick => (point, Outcome::Menu),
            Kind::Drag => (
                Param::DragTo(t.bounds.map_on([32, 32], t.dpi, &displays)?),
                Outcome::Dragged,
            ),
            Kind::Key => (Param::Home, Outcome::Home),
            Kind::Shortcut => (Param::SelectAll, Outcome::AllSelected),
            Kind::Draft => (Param::Sample, Outcome::Drafted),
        };
        let confirmation = kind == Kind::Draft;
        Some(Self {
            version: 1,
            session,
            id,
            observation: o.id,
            kind,
            target: t,
            parameters,
            risk: if confirmation {
                Risk::Sensitive
            } else {
                Risk::Routine
            },
            confirmation,
            expires_ms,
            expected,
        })
    }
}
#[derive(Clone)]
pub struct Policy {
    pub profile: Profile,
    pub apps: HashSet<App>,
    pub kinds: HashSet<Kind>,
    pub max: u64,
    pub interval_ms: u64,
    pub lifetime_ms: u64,
}
impl Default for Policy {
    fn default() -> Self {
        Self {
            profile: Profile::Simulation,
            apps: [App::Editor, App::Files, App::Sheet].into(),
            kinds: KINDS
                .into_iter()
                .chain([Kind::Format, Kind::Rename, Kind::Read])
                .collect(),
            max: 8,
            interval_ms: 300,
            lifetime_ms: 180000,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Verified,
    Failed,
    Uncertain,
    Blocked,
    Cancelled,
    Expired,
    Limit,
    Stale,
    Locked,
}
pub trait Executor {
    fn observe(&self) -> Option<Observation>;
    fn apply(&mut self, a: &Action) -> Result<(), Status>;
    fn shutdown(&mut self);
}
#[derive(Clone)]
pub struct SimulatedExecutor {
    pub lose_next: bool,
    pub view: Observation,
    pub text: String,
    pub scroll: i32,
    pub cursor: [i32; 2],
    pub held: Vec<&'static str>,
    pub folder_open: bool,
    pub draft: bool,
}
impl Default for SimulatedExecutor {
    fn default() -> Self {
        let target = Target {
            app: App::Editor,
            hwnd: 10,
            pid: 42,
            created: 1,
            element: 7,
            window: Rect {
                x: -1200,
                y: 80,
                w: 960,
                h: 640,
            },
            bounds: Rect {
                x: -1130,
                y: 170,
                w: 740,
                h: 340,
            },
            dpi: 144,
            display_epoch: 1,
        };
        Self {
            lose_next: false,
            view: Observation {
                id: 1,
                target,
                foreground: 10,
                focus: 7,
                dialog: false,
                effect: None,
                vision_frame: None,
                greeting: false,
                folder: false,
                draft: false,
                scroll: 0,
                cursor: [0, 0],
            },
            text: String::new(),
            scroll: 0,
            cursor: [0; 2],
            held: vec![],
            folder_open: false,
            draft: false,
        }
    }
}
impl Executor for SimulatedExecutor {
    fn observe(&self) -> Option<Observation> {
        if self.lose_next && self.view.id > 1 {
            None
        } else {
            Some(Observation {
                greeting: self.text.ends_with(GREETING),
                folder: self.folder_open,
                draft: self.draft,
                scroll: self.scroll,
                cursor: self.cursor,
                ..self.view
            })
        }
    }
    fn apply(&mut self, a: &Action) -> Result<(), Status> {
        use Kind::*;
        use Outcome::*;
        let effect = match a.kind {
            Format | Rename | Read => return Err(Status::Blocked),
            Open => {
                self.text.clear();
                Opened
            }
            Type => {
                self.text.push_str(GREETING);
                Typed
            }
            Folder => {
                self.folder_open = true;
                Navigated
            }
            Switch => Switched,
            Scroll => {
                self.scroll += 3;
                Scrolled
            }
            Move => Moved,
            Click => Selected,
            DoubleClick => Activated,
            RightClick => Menu,
            Drag => Dragged,
            Key => Home,
            Shortcut => AllSelected,
            Draft => {
                self.draft = true;
                Drafted
            }
        };
        if let Param::Point(p) | Param::DragTo(p) = a.parameters {
            self.cursor = p
        }
        if matches!(a.kind, Switch | Folder | Open) {
            let t = &mut self.view.target;
            (t.app, t.hwnd, t.pid, t.element) = if a.kind == Open {
                (App::Editor, 10, 42, 7)
            } else {
                (App::Files, 11, 43, 8)
            };
            self.view.foreground = t.hwnd;
            self.view.focus = t.element;
        }
        self.view.id += 1;
        self.view.effect = Some(effect);
        Ok(())
    }
    fn shutdown(&mut self) {
        self.held.clear()
    }
}
#[derive(Default)]
pub struct MockExecutor {
    pub sim: SimulatedExecutor,
    pub lose_after: bool,
    pub mismatch: bool,
}
impl Executor for MockExecutor {
    fn observe(&self) -> Option<Observation> {
        (!(self.lose_after && self.sim.view.id > 1)).then_some(self.sim.view)
    }
    fn apply(&mut self, a: &Action) -> Result<(), Status> {
        self.sim.apply(a)?;
        if self.mismatch {
            self.sim.view.effect = None
        }
        Ok(())
    }
    fn shutdown(&mut self) {
        self.sim.shutdown()
    }
}
/// No public constructor for a live capability. Even a direct trait call is locked.
pub struct WindowsExecutor;
impl Executor for WindowsExecutor {
    fn observe(&self) -> Option<Observation> {
        None
    }
    fn apply(&mut self, _: &Action) -> Result<(), Status> {
        Err(Status::Locked)
    }
    fn shutdown(&mut self) {}
}
pub struct Engine<E = SimulatedExecutor> {
    pub backend: E,
    policy: Policy,
    session: u64,
    start: u64,
    last: Option<u64>,
    count: u64,
    issued: Option<Action>,
    before: Option<Observation>,
    closed: bool,
    pub timeline: Vec<(Kind, Status)>,
}
impl<E: Executor + Default> Default for Engine<E> {
    fn default() -> Self {
        Self {
            backend: E::default(),
            policy: Policy::default(),
            session: 0,
            start: 0,
            last: None,
            count: 0,
            issued: None,
            before: None,
            closed: true,
            timeline: vec![],
        }
    }
}
impl<E: Executor + Default> Engine<E> {
    pub fn begin(&mut self, session: u64, time: u64, policy: &Policy) {
        self.cancel();
        if session <= self.session {
            return;
        }
        *self = Self {
            session,
            start: time,
            policy: policy.clone(),
            closed: false,
            ..Default::default()
        };
    }
    pub fn cancel(&mut self) {
        self.closed = true;
        self.before = None;
        self.issued = None;
        self.backend.shutdown()
    }
    pub(crate) fn restrict_open(&mut self) {
        self.policy.kinds.remove(&Kind::Open);
    }
    pub fn expire(&mut self, now: u64) -> bool {
        if self.closed {
            return false;
        }
        if now.saturating_sub(self.start) >= self.policy.lifetime_ms.min(300000)
            || self.issued.as_ref().is_some_and(|a| now >= a.expires_ms)
        {
            if let Some(a) = self.issued.take() {
                self.timeline.push((a.kind, Status::Expired));
            }
            self.cancel();
            return true;
        }
        false
    }
    pub fn pending(&self) -> Option<&Action> {
        self.issued.as_ref()
    }
    pub fn propose(&mut self, k: Kind, now: u64) -> Result<Action, Status> {
        if self.closed || self.issued.is_some() {
            return Err(Status::Cancelled);
        }
        let o = self.backend.observe().ok_or(Status::Uncertain)?;
        let a = Action::issue(
            self.session,
            self.count + 1,
            o,
            k,
            now.saturating_add(30000),
        )
        .ok_or(Status::Blocked)?;
        self.before = Some(o);
        self.issued = Some(a.clone());
        Ok(a)
    }
    fn check(&self, a: &Action, confirmed: bool, now: u64) -> Result<(), Status> {
        if self.closed {
            return Err(Status::Cancelled);
        }
        if self.policy.profile != Profile::Simulation {
            return Err(Status::Locked);
        }
        if self.issued.as_ref() != Some(a) || a.confirmation && !confirmed {
            return Err(Status::Blocked);
        }
        if now >= a.expires_ms
            || now < self.start
            || now - self.start >= self.policy.lifetime_ms.min(300000)
        {
            return Err(Status::Expired);
        }
        if self.count >= self.policy.max.min(16)
            || self
                .last
                .is_some_and(|t| now.saturating_sub(t) < self.policy.interval_ms.max(200))
        {
            return Err(Status::Limit);
        }
        let o = self.backend.observe().ok_or(Status::Uncertain)?;
        let t = o.target;
        if Some(o) != self.before
            || a.observation != o.id
            || a.target != t
            || o.foreground != t.hwnd
            || o.focus != t.element
            || o.dialog
            || t.hwnd == 0
            || t.pid == 0
            || t.element == 0
            || t.created == 0
        {
            return Err(Status::Stale);
        }
        if !self.policy.apps.contains(&t.app)
            || !self.policy.kinds.contains(&a.kind)
            || (matches!(a.kind, Kind::Folder | Kind::Switch)
                && !self.policy.apps.contains(&App::Files))
            || (matches!(a.kind, Kind::Open | Kind::Type | Kind::Draft)
                && !self.policy.apps.contains(&App::Editor))
            || matches!(a.kind, Kind::Type | Kind::Draft) && t.app != App::Editor
        {
            return Err(Status::Blocked);
        }
        if let Param::Point(p) | Param::DragTo(p) = a.parameters
            && (!t.bounds.contains(p) || !t.window.contains(p))
        {
            return Err(Status::Stale);
        }
        Ok(())
    }
    pub fn execute(&mut self, a: &Action, confirmed: bool, now: u64) -> Status {
        let status = match self
            .check(a, confirmed, now)
            .and_then(|()| self.backend.apply(a))
        {
            Err(e) => e,
            Ok(()) => match self.backend.observe() {
                Some(o)
                    if o.id > a.observation
                        && !o.dialog
                        && o.focus == o.target.element
                        && o.foreground == o.target.hwnd =>
                {
                    let identity = match a.kind {
                        Kind::Open => o.target.app == App::Editor,
                        Kind::Folder | Kind::Switch => o.target.app == App::Files,
                        _ => o.target == a.target,
                    };
                    let evidence = match a.parameters {
                        Param::Editor => !o.greeting,
                        Param::Greeting => o.greeting,
                        Param::Documents => o.folder,
                        Param::DownThree => self
                            .before
                            .is_some_and(|b| b.scroll.checked_add(3) == Some(o.scroll)),
                        Param::Point(p) | Param::DragTo(p) => o.cursor == p,
                        Param::Sample => o.draft,
                        _ => true,
                    };
                    if identity && evidence && o.effect == Some(a.expected) {
                        Status::Verified
                    } else {
                        Status::Failed
                    }
                }
                _ => Status::Uncertain,
            },
        };
        self.issued = None;
        self.count += 1;
        self.last = Some(now);
        if self.timeline.len() < 17 {
            self.timeline.push((a.kind, status))
        }
        if status != Status::Verified {
            self.cancel()
        }
        status
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drill {
    Action(Kind),
    Moved,
    Dialog,
    Stale,
    Interrupt,
    Deny,
    Emergency,
    Uncertain,
}
pub fn millis(t: f64) -> u64 {
    (t * 1000.) as u64
}
