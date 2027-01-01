//! V2 runtime. Model content never supplies authority or correlation fields.
use crate::{
    Session, State,
    desktop::{Profile, Status, millis},
    objective::Objective,
    realtime::{Event, Phase},
    workspace::{Op, Workspace},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Request,
    Pending,
    Proposed,
    Awaiting,
    Simulated,
    Verified,
    Complete,
    Partial,
    Unsupported,
    Refused,
    Clarify,
    Failed,
    Cancelled,
}
use Stage::*;
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Ticket {
    pub version: u8,
    pub session_id: u64,
    pub objective_id: u64,
    pub observation_id: u64,
    pub action_id: u64,
    pub expires_ms: u64,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reply {
    ticket: Ticket,
    action: Op,
}
#[derive(Clone, Debug, Serialize)]
pub struct Proposal {
    pub ticket: Ticket,
    pub action: Op,
    pub target: String,
    pub expected: Op,
}
#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum StopSource {
    Model,
    StopButton,
    Denied,
    Interrupt,
    Emergency,
    Offline,
    Application,
    Benchmark,
}

pub struct Flow {
    pub stop_source: Option<StopSource>,
    pub trace: Vec<Value>,
    pub goal: Objective,
    pub stage: Stage,
    pub turn: u64,
    pub approval_ms: u64,
    pub verification_us: u128,
    pub apply_us: u128,
    waiting_since: Option<u64>,
    review_until: Option<u64>,
    pub rejected_operation: Option<&'static str>,
    pub verified: Vec<Op>,
    pub world: Workspace,
    before: Workspace,
    ticket: Option<Ticket>,
    proposal: Option<Proposal>,
    approved: bool,
    last: Option<u64>,
    retries: u8,
    stages: u32,
    corrected: bool,
}
impl Flow {
    pub(super) fn review_elapsed(&self, now: u64) -> u64 {
        self.approval_ms
            + self.waiting_since.map_or(0, |since| {
                now.min(self.review_until.unwrap_or(since))
                    .saturating_sub(since)
            })
    }
    pub fn review_seconds(&self, t: f64) -> u64 {
        self.review_until
            .unwrap_or_default()
            .saturating_sub(millis(t))
            .div_ceil(1000)
    }
    fn deadline(&self) -> Option<u64> {
        self.review_until
            .or_else(|| self.ticket.as_ref().map(|p| p.expires_ms))
    }
    pub fn proposal(&self) -> Option<&Proposal> {
        self.proposal.as_ref()
    }
    /// Only expose an editor result that the current objective still verifies.
    pub fn verified_editor_text(&self) -> Option<String> {
        let changed_editor = self
            .verified
            .iter()
            .any(|op| matches!(op, Op::Write { .. } | Op::Edit { .. }));
        (self.stage == Complete && changed_editor && self.goal.done(&self.world)).then(|| {
            if self.goal.draft_topic.is_some() {
                self.world.paragraphs[1].clone()
            } else {
                self.world.paragraphs.join("\n\n")
            }
        })
    }

    fn invalidate(&mut self) {
        self.ticket = None;
        self.proposal = None;
        self.approved = false;
        self.waiting_since = None;
        self.review_until = None;
    }
    pub(super) fn close(&mut self, state: State) {
        self.invalidate();
        self.before = Workspace::default();
        if state == State::Stopped && !matches!(self.stage, Unsupported | Refused | Clarify) {
            self.stop_source.get_or_insert(StopSource::Application);
            self.stage = Cancelled
        }
        if state == State::Error {
            self.stage = if self.verified.is_empty() {
                Failed
            } else {
                Partial
            }
        }
    }
    pub(super) fn erase(&mut self) {
        self.invalidate();
        self.world = Workspace::default();
        self.before = Workspace::default();
        self.goal = Objective::default();
        self.verified.clear();
        self.trace.clear();
        self.stop_source = Some(StopSource::Emergency);
        self.stage = Cancelled;
    }
    fn retry(&mut self) -> bool {
        self.invalidate();
        self.retries += 1;
        self.world.revision += 1;
        self.stage = Request;
        self.retries <= 2
    }
    fn sheet_prerequisite(&self) -> Option<Op> {
        use crate::workspace::Window::Sheet;
        let range = self.goal.goals.iter().find_map(|goal| match goal {
            Op::Format { range, .. } if !self.world.satisfies(goal) => Some(range),
            _ => None,
        })?;
        let op = if !self.world.windows.contains(&Sheet) {
            Op::Open { app: Sheet }
        } else if self.world.focus != Sheet {
            Op::Focus { app: Sheet }
        } else if self.world.range != *range {
            Op::Range {
                range: range.clone(),
            }
        } else {
            return None;
        };
        (self.goal.relevant(&self.world, &op) && self.world.applicable(&op)).then_some(op)
    }

    fn candidate(&self) -> Option<Op> {
        let w = &self.world;
        if w.dialog {
            return Some(Op::Dismiss {});
        }
        if let Some(op) = self.sheet_prerequisite() {
            return Some(op);
        }
        let g = self
            .goal
            .goals
            .iter()
            .find(|g| !self.verified.contains(g) || !w.satisfies(g))?;
        let app = g.window();
        Some(if !w.windows.contains(&app) {
            Op::Open { app }
        } else if w.focus != app {
            Op::Focus { app }
        } else {
            g.clone()
        })
    }
    fn snapshot(&self) -> Value {
        let w = &self.world;
        json!({"focus":w.focus,"windows":w.windows,"position":w.position,"dialog":w.dialog,
 "folder":w.folder,"files":w.files,"range":w.range,"grid":w.grid.iter().map(|(k,v)|json!([k,v.value,v.styles])).collect::<Vec<_>>(),
 "paragraphs":w.paragraphs,"scroll":w.scroll,"selection":w.selection,"clicked":w.clicked,
 "satisfied":self.goal.goals.iter().map(|x|w.satisfies(x)).collect::<Vec<_>>()})
    }
}
impl Session {
    pub fn start_dynamic(&mut self, instruction: &str, t: f64) -> bool {
        if !self.start_agent(instruction, t) {
            return false;
        }
        // V2 owns a separate virtual world. Close the unused legacy executor
        // rather than allowing its independent lifetime to end a document review.
        self.engine.cancel();
        let goal = Objective::parse(instruction);
        let mut world = Workspace::default();
        if goal.draft_topic.is_some() {
            world.paragraphs = Default::default();
        }
        // Opening must visibly add a window, even on a new synthetic desktop.
        if let Some(Op::Open { app }) = goal.goals.first() {
            world.windows.remove(app);
            if world.focus == *app {
                world.focus = crate::workspace::Window::Files;
            }
        }
        self.agent.flow = Some(Flow {
            goal,
            trace: vec![],
            stop_source: None,
            stage: Request,
            turn: 0,
            approval_ms: 0,
            verification_us: 0,
            apply_us: 0,
            waiting_since: None,
            review_until: None,
            rejected_operation: None,
            verified: vec![],
            world,
            before: Workspace::default(),
            ticket: None,
            proposal: None,
            approved: false,
            last: None,
            retries: 0,
            stages: 0,
            corrected: false,
        });
        true
    }
    /// No action or provider permission can be inferred from an empty goal set.
    pub fn resolve_unbound(&mut self, t: f64) -> bool {
        if let Some(f) = self.agent.flow.as_mut()
            && f.stage == Request
            && f.turn == 0
            && f.goal.goals.is_empty()
        {
            f.stage = if f.goal.ambiguous {
                Clarify
            } else {
                Unsupported
            };
            f.trace.push(json!({"route":"local_unbound"}));
            self.set(State::Stopped, t);
            return true;
        }
        false
    }
    pub fn charge_correction(&mut self, id: u64) {
        if self.id() == id
            && let Some(f) = self.agent.flow.as_mut()
            && f.stage == Pending
            && !f.corrected
        {
            f.corrected = true;
            f.stages += 1;
        }
    }
    pub fn next_turn(&mut self, t: f64, limit: u32) -> Option<Value> {
        let now = millis(t);
        let id = self.id();
        if !self.dynamic_ready(t) || self.state() == State::Paused {
            return None;
        }
        let f = self.agent.flow.as_mut()?;
        if f.stage != Request {
            return None;
        }
        let initial = f.turn == 0;
        f.stages += if initial {
            2 + u32::from(self.observation.is_some())
        } else {
            1
        };
        if f.stages > limit.min(16)
            || f.turn >= 16
            || f.verified.len() as u64 >= self.policy.max.min(16)
        {
            self.fail_agent("limit", t);
            return None;
        }
        f.turn += 1;
        let ticket = Ticket {
            version: 2,
            session_id: id,
            objective_id: id,
            observation_id: f.world.revision,
            action_id: f.turn,
            expires_ms: now + 30000,
        };
        f.before = f.world.clone();
        f.stage = Pending;
        f.ticket = Some(ticket.clone());
        let context = json!({"candidate":f.candidate(),"can_retry":!f.corrected && f.stages<limit.min(16),"ticket":ticket,"objective":f.goal,"observation":f.snapshot(),"sheet_prerequisite":f.sheet_prerequisite(),"verified":f.verified,
 "permissions":{"apps":self.policy.apps,"kinds":self.policy.kinds,"confirm_all":self.ask_all,"simulation":true}});
        self.agent.remember(ticket.observation_id);
        self.agent.phase = if initial {
            Phase::Understanding
        } else {
            Phase::Replanning
        };
        Some(context)
    }
    fn dynamic_ready(&mut self, t: f64) -> bool {
        if !self.active() || self.agent.flow.is_none() {
            return false;
        }
        if self.agent.token().cancelled() || self.policy.profile != Profile::Simulation {
            self.stop(t);
            return false;
        }
        let f = self.agent.flow.as_ref().unwrap();
        // Exclude only bounded, locally granted review time from active work.
        let now = millis(t);
        if now
            .saturating_sub(millis(self.start))
            .saturating_sub(f.review_elapsed(now))
            >= self.policy.lifetime_ms.min(90000)
        {
            self.fail_agent("timeout", t);
            return false;
        }
        true
    }
    pub fn dynamic_provider_error(&mut self, id: u64, code: &str, t: f64) {
        if self.id() == id
            && self.dynamic_ready(t)
            && self
                .agent
                .flow
                .as_ref()
                .is_some_and(|flow| flow.stage == Pending)
        {
            self.fail_agent(
                match code {
                    "timeout" => "timeout",
                    "transport" => "transport",
                    "http" | "auth" | "rate" | "model" => "http",
                    "json" => "json",
                    "truncated" => "truncated",
                    "schema" => "schema",
                    "limit" => "limit",
                    "context" => "context",
                    _ => "provider",
                },
                t,
            );
        }
    }
    pub fn provider_reply(&mut self, id: u64, data: Value, t: f64) {
        if self.id() != id || !self.dynamic_ready(t) {
            return;
        }
        let Ok(reply) = serde_json::from_value::<Reply>(data) else {
            return self.fail_agent("schema", t);
        };
        let f = self.agent.flow.as_mut().unwrap();
        if f.stage != Pending || f.ticket.as_ref() != Some(&reply.ticket) {
            return self.fail_agent("invalid", t);
        }
        if millis(t) >= reply.ticket.expires_ms {
            return self.fail_agent("expired", t);
        }
        if !reply.action.valid() {
            let issue = match &reply.action {
                Op::Write { text } if text.trim().is_empty() => "empty_write",
                Op::Write { text } if text.chars().count() > 600 => "write_length",
                Op::Write { text } if text.contains("\\n") => "literal_escape",
                Op::Write { text } if text.split("\n\n").count() != 3 => "write_layout",
                Op::Write { .. } => "write_controls_or_segment_length",
                _ => "invalid",
            };
            return self.fail_agent(issue, t);
        }
        // Keep discriminants only. Never record model parameters, document or prompt.
        f.trace
            .push(json!({"turn":f.turn,"revision":f.world.revision,
            "op":reply.action.name(),"candidate":f.candidate().map(|x|x.name()),
            "changed":f.before!=f.world}));
        if f.before != f.world || matches!(reply.action, Op::Refresh {}) {
            return self.reobserve(t);
        }
        // Bind generated content only after opening the editor. The normal
        // confirmation, target checks and read-back still apply.
        if let Some(topic) = &f.goal.draft_topic
            && let Op::Write { text } = &reply.action
            && f.goal.goals.len() == 1
        {
            let parts = text.split("\n\n").collect::<Vec<_>>();
            let normalized: String = text
                .to_ascii_lowercase()
                .chars()
                .filter(|c| !c.is_whitespace() && !matches!(c, '_' | '-' | '"' | '\''))
                .collect();
            if normalized.contains("drafttopic:") || normalized.contains("drafttopic：") {
                return self.fail_agent("metadata_leak", t);
            }
            if !text.contains(topic) {
                return self.fail_agent("draft_topic", t);
            }
            if parts.len() != 3 {
                return self.fail_agent("draft_layout", t);
            }
            if f.verified != f.goal.goals
                || !parts
                    .iter()
                    .all(|p| p.chars().filter(|c| ('ก'..='ฮ').contains(c)).count() >= 5)
                || parts[0] == parts[1]
                || parts[1] == parts[2]
                || parts[0] == parts[2]
            {
                return self.fail_agent("schema", t);
            }
            f.goal.goals.push(reply.action.clone());
        }
        // Replace only an exact, unfinished goal. Never queue the original
        // format for execution after the observation or ticket changes.
        let op = match reply.action {
            op @ Op::Format { .. } if f.goal.goals.contains(&op) && !f.world.satisfies(&op) => {
                f.sheet_prerequisite().unwrap_or(op)
            }
            op => op,
        };
        match op {
            Op::Cancel {} => self.stop_from(StopSource::Model, t),
            Op::Complete {} => {
                if !f.verified.is_empty() && f.goal.done(&f.world) {
                    f.stage = Complete;
                    self.set(State::Completed, t)
                } else {
                    self.fail_agent("unverified", t)
                }
            }
            Op::Clarify {} | Op::Unsupported {} | Op::Refuse {} => {
                f.stage = if matches!(op, Op::Refuse {}) {
                    Refused
                } else if matches!(op, Op::Clarify {}) {
                    Clarify
                } else {
                    Unsupported
                };
                if f.verified.is_empty() {
                    self.set(State::Stopped, t)
                } else {
                    self.fail_agent("incomplete", t)
                }
            }
            _ => {
                if f.goal.goals.is_empty() {
                    f.stage = if f.goal.ambiguous {
                        Clarify
                    } else {
                        Unsupported
                    };
                    self.agent.issue = Some("unrelated");
                    return self.set(State::Stopped, t);
                }
                let rejection = if !f.goal.relevant(&f.world, &op) {
                    Some("unrelated")
                } else if !f.world.applicable(&op) {
                    Some("prerequisite")
                } else if f.verified.contains(&op) && f.world.satisfies(&op) {
                    Some("no_progress")
                } else {
                    None
                };
                if let Some(reason) = rejection {
                    f.rejected_operation = Some(op.name());
                    return self.fail_agent(reason, t);
                }
                f.proposal = Some(Proposal {
                    target: op.target(),
                    ticket: reply.ticket,
                    expected: op.clone(),
                    action: op,
                });
                f.stage = Proposed;
                self.agent.mark(Event::Decision(true), t);
                self.agent.phase = Phase::Planning;
                self.set(State::Planning, t)
            }
        }
    }
    pub fn stop_from(&mut self, source: StopSource, t: f64) {
        if self.active()
            && let Some(f) = self.agent.flow.as_mut()
        {
            f.stop_source = Some(source);
        }
        self.stop(t)
    }
    fn reobserve(&mut self, t: f64) {
        if let Some(f) = self.agent.flow.as_mut() {
            let cause = if f.before != f.world {
                "workspace_changed"
            } else {
                "model_refresh"
            };
            f.trace.push(json!({"turn":f.turn,"reobserve":cause}));
        }
        if !self.agent.flow.as_mut().unwrap().retry() {
            return self.fail_agent("unstable", t);
        }
        self.agent.phase = Phase::Replanning;
        self.agent.mark(Event::Observe, t);
        self.set(State::Planning, t)
    }
    pub fn approve_turn(&mut self, id: u64, action: u64, t: f64) {
        if id != self.id() || self.state() != State::Waiting || !self.dynamic_ready(t) {
            return;
        }
        let f = self.agent.flow.as_mut().unwrap();
        if f.stage == Awaiting
            && f.ticket.as_ref().is_some_and(|p| p.action_id == action)
            && f.review_seconds(t) > 0
            && f.before == f.world
        {
            if let Some(since) = f.waiting_since.take() {
                f.approval_ms += millis(t).saturating_sub(since);
            }
            f.approved = true;
            f.stage = Proposed;
            self.set(State::Executing, t)
        }
    }
    pub(super) fn advance_dynamic(&mut self, t: f64) {
        if !self.dynamic_ready(t) {
            return;
        }
        let now = millis(t);
        let f = self.agent.flow.as_mut().unwrap();
        if f.deadline().is_some_and(|deadline| now >= deadline) {
            let reason = if f.stage == Awaiting {
                if let Some(since) = f.waiting_since.take() {
                    f.approval_ms += now.saturating_sub(since);
                }
                "approval_timeout"
            } else {
                "expired"
            };
            return self.fail_agent(reason, t);
        }
        if matches!(f.stage, Request | Pending) {
            return;
        }
        if f.stage == Verified {
            if f.goal.done(&f.world) && f.before == f.world {
                f.stage = Complete;
                return self.set(State::Completed, t);
            }
            if f.before != f.world {
                return self.reobserve(t);
            }
            f.stage = Request;
            self.agent.phase = Phase::Replanning;
            self.agent.mark(Event::Observe, t);
            return self.set(State::Planning, t);
        }
        let Some(p) = f.proposal.as_ref() else {
            return self.fail_agent("missing", t);
        };
        if f.stage == Simulated {
            let measured = std::time::Instant::now();
            let invalid = f.world.revision != f.before.revision + 1
                || f.world.focus != p.action.window() && !matches!(p.action, Op::Dismiss {})
                || f.world.position != f.before.position
                || !f.world.satisfies(&p.expected);
            f.verification_us += measured.elapsed().as_micros();
            if invalid {
                self.agent.mark(Event::Verification(Status::Uncertain), t);
                return self.fail_agent("unverified", t);
            }
            f.verified.push(p.action.clone());
            f.before = f.world.clone();
            f.invalidate();
            f.stage = Verified;
            let revision = f.world.revision;
            self.agent.remember(revision);
            self.agent.mark(Event::Verification(Status::Verified), t);
            self.agent.phase = Phase::Verifying;
            return;
        }
        if f.before != f.world {
            return self.reobserve(t);
        }
        let (mut app, kind) = p.action.permission();
        if matches!(p.action, Op::Dismiss {}) {
            app = Op::Focus { app: f.world.focus }.permission().0;
        }
        if !self.policy.apps.contains(&app)
            || !self.policy.kinds.contains(&kind)
            || f.verified.len() as u64 >= self.policy.max.min(16)
            || !f.world.applicable(&p.action)
            || !f.goal.relevant(&f.world, &p.action)
            || p.target != p.action.target()
            || p.ticket.observation_id != f.world.revision
            || Some(&p.ticket) != f.ticket.as_ref()
        {
            return self.fail_agent("policy", t);
        }
        if (self.ask_all || p.action.sensitive()) && !f.approved {
            if f.stage != Awaiting {
                f.stage = Awaiting;
                f.waiting_since = Some(now);
                let window = match &p.action {
                    Op::Write { text } | Op::Edit { text, .. }
                        if text.contains('\n') || text.chars().count() > 200 =>
                    {
                        180_000
                    }
                    Op::Write { .. } | Op::Edit { .. } | Op::Set { .. } => 60_000,
                    _ => 30_000,
                };
                f.review_until = Some(now + window);
                let action = p.ticket.action_id;
                self.agent.mark(Event::Confirm(action), t);
                self.agent.phase = Phase::Awaiting;
                self.set(State::Waiting, t)
            }
            return;
        }
        if f.last
            .is_some_and(|last| now.saturating_sub(last) < self.policy.interval_ms.max(200))
        {
            return;
        }
        if self.agent.token().cancelled() {
            return self.stop(t);
        }
        let f = self.agent.flow.as_mut().unwrap();
        let p = f.proposal.as_ref().unwrap();
        let measured = std::time::Instant::now();
        let applied = f.world.apply(&p.action);
        f.apply_us += measured.elapsed().as_micros();
        if !applied {
            return self.fail_agent("apply", t);
        }
        f.approved = false;
        f.last = Some(now);
        f.stage = Simulated;
        let action = p.ticket.action_id;
        self.agent.mark(Event::Execution(action), t);
        self.agent.phase = Phase::Simulating;
        self.set(State::Executing, t)
    }
}
