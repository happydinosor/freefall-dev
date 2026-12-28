//! Replay recorded synthetic HTTP previews at the Session boundary.
use freefall_demo::{Preview, Session, State, desktop::*};
use serde_json::{Value, json};
use std::time::Instant;

#[test]
fn captured_plan_requires_fresh_confirmation() {
    let matrix: Value =
        serde_json::from_str(include_str!("../audit/evidence/matrix.json")).unwrap();
    let plan: Vec<String> = serde_json::from_value(matrix["multi"]["actions"].clone()).unwrap();
    let mut s = Session::default();
    for attempt in 1..=3 {
        assert!(s.start_agent("multi", 0.));
        let id = s.id();
        s.reply(id, Some("planning"), 0.1);
        s.plan(id, None, &plan, 0.2);
        for k in 1..=24 {
            s.tick(id, k as f64 / 4.);
        }
        assert_eq!(s.state(), State::Waiting);
        assert_eq!(s.finished, [Preview::Notes]);
        let action = s.engine.pending().unwrap().id;
        s.confirm(id - 1, action, 6.1);
        s.confirm(id, action + 1, 6.2);
        assert_eq!(s.state(), State::Waiting);
        if attempt == 1 {
            s.emergency(6.3);
        }
        if attempt == 2 {
            s.engine.backend.view.dialog = true;
        }
        s.confirm(id, action, 6.4);
        for k in 26..=44 {
            s.tick(id, k as f64 / 4.);
        }
        assert_eq!(s.engine.backend.draft, attempt == 3);
        assert_eq!(
            s.state(),
            [State::Stopped, State::Error, State::Completed][attempt - 1]
        );
    }
}
#[derive(Default)]
struct Timed {
    sim: SimulatedExecutor,
    enter: Option<Instant>,
    applied: Option<Instant>,
}
impl Executor for Timed {
    fn observe(&self) -> Option<Observation> {
        self.sim.observe()
    }
    fn apply(&mut self, a: &Action) -> Result<(), Status> {
        self.enter = Some(Instant::now());
        self.sim.apply(a)?;
        self.applied = Some(Instant::now());
        Ok(())
    }
    fn shutdown(&mut self) {
        self.sim.shutdown()
    }
}
#[test]
fn split_gate_apply_postcondition() {
    let mut gate = vec![];
    let mut apply = vec![];
    let mut verify = vec![];
    for _ in 0..10000 {
        let mut e: Engine<Timed> = Engine::default();
        e.begin(1, 0, &Policy::default());
        let a = e.propose(Kind::Type, 10).unwrap();
        let start = Instant::now();
        let status = e.execute(&a, false, 20);
        let end = Instant::now();
        assert_eq!(status, Status::Verified);
        let t = e.backend.enter.unwrap();
        let u = e.backend.applied.unwrap();
        gate.push((t - start).as_nanos());
        apply.push((u - t).as_nanos());
        verify.push((end - u).as_nanos());
    }
    fn dist(mut v: Vec<u128>) -> [u128; 4] {
        v.sort_unstable();
        [v[5000], v[9500], v[9900], v[9999]]
    }
    println!(
        "AUDIT_NS {}",
        json!({"gate":dist(gate),"apply":dist(apply),"verify":dist(verify)})
    );
}
