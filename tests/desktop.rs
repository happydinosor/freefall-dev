use freefall_demo::{Session, State, desktop::*};
use serde_json::json;

fn fixture(k: Kind) -> (Engine, Action) {
    let mut e = Engine::default();
    e.begin(1, 0, &Policy::default());
    let a = e.propose(k, 10).unwrap();
    (e, a)
}
#[test]
fn schema_is_closed_and_locally_bound() {
    let (mut e, a) = fixture(Kind::Type);
    let raw = serde_json::to_string(&a).unwrap();
    assert_eq!(serde_json::from_str::<Action>(&raw).unwrap(), a);
    for (k, v) in [
        ("kind", json!("Shell")),
        ("script", json!("x")),
        ("session", json!(-1)),
        ("parameters", json!("Password")),
    ] {
        let mut value = json!(a);
        value[k] = v;
        assert!(serde_json::from_value::<Action>(value).is_err());
    }
    let mut altered = a.clone();
    altered.version = 2;
    assert_eq!(e.execute(&altered, true, 15), Status::Blocked);
    assert!(e.backend.text.is_empty());
}
#[test]
fn permissions_and_native_lock() {
    for profile in [
        Profile::ObserveOnly,
        Profile::Supervised,
        Profile::Restricted,
    ] {
        let mut s = Session::default();
        s.policy.profile = profile;
        s.start_ai(0.);
        s.start(0, 1.);
        assert!(!s.active());
        let mut e: Engine = Engine::default();
        e.begin(1, 0, &s.policy);
        let a = e.propose(Kind::Open, 1).unwrap();
        assert_eq!(e.execute(&a, true, 2), Status::Locked);
    }
    for k in KINDS {
        let (_, a) = fixture(k);
        assert_eq!(WindowsExecutor.apply(&a), Err(Status::Locked));
    }
}
#[test]
fn geometry() {
    let left = Rect {
        x: -1920,
        y: -100,
        w: 1920,
        h: 1080,
    };
    let right = Rect {
        x: 0,
        y: 0,
        w: 1024,
        h: 768,
    };
    let w = Rect {
        x: -200,
        y: 100,
        w: 400,
        h: 100,
    };
    assert_eq!(w.map_on([50, 10], 144, &[left, right]), Some([-125, 115]));
    assert_eq!(w.map_on([150, 10], 144, &[left, right]), Some([25, 115]));
    assert_eq!(w.map_on([150, 10], 144, &[left]), None);
    assert_eq!(w.map([400, 0], 96), None);
    assert_eq!(w.map([i32::MAX, 0], 192), None);
    assert_eq!(w.map([0, -1], 96), None);
}
#[test]
fn changed_target_fails_before_dispatch() {
    for i in 0..10 {
        let (mut e, a) = fixture(Kind::Click);
        let v = &mut e.backend.view;
        match i {
            0 => v.foreground += 1,
            1 => v.target.created += 1,
            2 => v.focus += 1,
            3 => v.dialog = true,
            4 => v.target.display_epoch += 1,
            5 => v.target.dpi = 96,
            6 => v.target.bounds.x += 1,
            7 => v.target.window.y += 5,
            8 => v.vision_frame = Some(23),
            _ => v.target.pid += 1,
        }
        assert_eq!(e.execute(&a, true, 20), Status::Stale);
        assert_eq!(e.backend.cursor, [0; 2]);
    }
}
#[test]
fn expiry_replay_and_limits() {
    let (mut e, a) = fixture(Kind::Open);
    assert_eq!(e.execute(&a, false, a.expires_ms), Status::Expired);
    let (mut e, a) = fixture(Kind::Open);
    assert_eq!(e.execute(&a, false, 30), Status::Verified);
    let b = e.propose(Kind::Type, 31).unwrap();
    assert_ne!(a.observation, b.observation);
    assert_eq!(e.execute(&b, false, 32), Status::Limit);
    e.begin(2, 100, &Policy::default());
    e.propose(Kind::Type, 150).unwrap();
    assert_eq!(e.execute(&b, false, 550), Status::Blocked);
    assert!(e.backend.text.is_empty());
}
#[test]
fn allowlists_and_caps() {
    for i in 0..4 {
        let mut p = Policy::default();
        match i {
            0 => {
                p.apps.remove(&App::Files);
            }
            1 => {
                p.kinds.remove(&Kind::Folder);
            }
            2 => p.max = 0,
            _ => p.lifetime_ms = 15,
        }
        let mut e: Engine = Engine::default();
        e.begin(1, 0, &p);
        let a = e.propose(Kind::Folder, 2).unwrap();
        assert_ne!(e.execute(&a, true, 20), Status::Verified);
        assert!(!e.backend.folder_open);
    }
}
#[test]
fn uncertain_or_failed_requires_fresh_plan() {
    for lost in [true, false] {
        let mut e: Engine<MockExecutor> = Engine::default();
        e.begin(1, 0, &Policy::default());
        e.backend.lose_after = lost;
        e.backend.mismatch = !lost;
        let a = e.propose(Kind::Type, 10).unwrap();
        assert_eq!(
            e.execute(&a, false, 50),
            if lost {
                Status::Uncertain
            } else {
                Status::Failed
            }
        );
        assert_eq!(e.propose(Kind::Click, 90), Err(Status::Cancelled));
        e.begin(2, 100, &Policy::default());
        let b = e.propose(Kind::Open, 100).unwrap();
        assert_eq!(e.execute(&b, false, 200), Status::Verified);
    }
}
#[test]
fn cancellation_wins_over_queued_confirmation() {
    let (mut e, a) = fixture(Kind::Draft);
    e.backend.held.extend(["ctrl", "left"]);
    e.cancel();
    assert_eq!(e.execute(&a, true, 100), Status::Cancelled);
    assert!(e.backend.held.is_empty() && !e.backend.draft);
    let (mut e, a) = fixture(Kind::Draft);
    assert_eq!(e.execute(&a, false, 100), Status::Blocked);
}
#[test]
fn drills_and_release() {
    for d in [
        Drill::Dialog,
        Drill::Stale,
        Drill::Moved,
        Drill::Interrupt,
        Drill::Emergency,
        Drill::Deny,
        Drill::Uncertain,
    ] {
        let mut s = Session::default();
        s.drill(d, 0.);
        s.tick(1, 2.);
        assert_eq!(
            s.state(),
            if matches!(d, Drill::Interrupt | Drill::Emergency) {
                State::Stopped
            } else {
                State::Error
            }
        );
        assert!(s.engine.backend.held.is_empty());
        assert!(s.engine.pending().is_none());
    }
    for k in KINDS.into_iter().filter(|k| *k != Kind::Draft) {
        let mut s = Session::default();
        s.drill(Drill::Action(k), 0.);
        s.tick(1, 2.);
        assert_eq!(s.state(), State::Completed);
        if k == Kind::Type {
            assert_eq!(s.engine.backend.text, GREETING)
        }
    }
}
#[test]
fn uncertain_step_invalidates_following_approval() {
    let mut s = Session::default();
    s.start_ai(0.);
    s.reply(1, Some("planning"), 1.);
    s.plan(1, None, &["open:notes".into(), "send:sample".into()], 2.);
    s.engine.backend.lose_next = true;
    s.tick(1, 4.);
    s.confirm(1, 1, 5.);
    s.tick(1, 6.);
    assert_eq!(s.state(), State::Error);
    assert!(s.finished.is_empty());
    assert!(!s.engine.backend.draft);
}

#[test]
fn paused_approval_expires_and_never_revives() {
    let mut s = Session::default();
    s.start_ai(0.);
    s.reply(1, Some("planning"), 1.);
    s.reply(1, Some("send:sample"), 2.);
    s.pause(3.);
    s.tick(1, 32.);
    s.confirm(1, 1, 33.);
    s.tick(1, 35.);
    assert_eq!(s.state(), State::Error);
    assert_eq!(s.engine.timeline, [(Kind::Draft, Status::Expired)]);
    assert!(!s.engine.backend.draft);
}

#[test]
fn injected_input_does_not_trigger_takeover() {
    use freefall_client_core::safety::{
        Decision, EVENT_TAG, InputArbiter, UserEvent, UserEventKind,
    };
    let mut arbiter = InputArbiter::new();
    let mut e = UserEvent {
        kind: UserEventKind::MouseDown,
        tag: EVENT_TAG,
        t: 1.,
    };
    assert_eq!(arbiter.observe(e, true), Decision::Ignore);
    e.tag = 0;
    assert_eq!(arbiter.observe(e, true), Decision::Interrupt);
    e.kind = UserEventKind::KeyDown { escape: true };
    assert_eq!(arbiter.observe(e, false), Decision::Ignore);
    e.t += 0.15;
    assert_eq!(arbiter.observe(e, false), Decision::KillAll);
}
