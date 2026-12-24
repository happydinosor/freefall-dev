use freefall_demo::{
    Preview, Session, State,
    desktop::{Executor, Profile, Status, WindowsExecutor},
    realtime::*,
};
fn event(id: u64, kind: Event) -> Envelope {
    Envelope {
        version: 1,
        session: 7,
        correlation: id,
        at: 2,
        expires: 100,
        event: kind,
    }
}
fn advance(s: &mut Session, from: usize, to: usize) {
    for i in from..=to {
        s.tick(s.id(), i as f64 * 0.25)
    }
}
fn run(case: Scenario) -> Session {
    let mut s = Session::default();
    s.scenario(case, 0.);
    advance(&mut s, 1, 80);
    s
}
#[test]
fn priority_fifo_backpressure_and_expiry() {
    let mut bus = Bus::new(7);
    let mut bad = event(1, Event::Request);
    bad.version = 2;
    assert!(!bus.push(bad, 2));
    assert!(!bus.push(event(1, Event::Request), 100));
    for i in 1..=CAP as u64 {
        assert!(bus.push(event(i, Event::Request), 5))
    }
    assert!(!bus.push(event(99, Event::Request), 5));
    assert!(bus.push(event(100, Event::Interrupt), 5));
    assert_eq!(bus.pop(6).unwrap().event, Event::Interrupt);
    assert_eq!(bus.pop(6).unwrap().correlation, 1);
    assert!(!bus.push(event(1, Event::Request), 6));
    assert!(bus.push(event(101, Event::Emergency), 6));
    assert!(bus.token().cancelled());
    assert_eq!(bus.pop(7).unwrap().event, Event::Emergency);
    assert_eq!(bus.depth(), 0);
    assert!(!bus.push(event(102, Event::Request), 7));
}
#[test]
fn frame_and_partial_coalescing() {
    let mut bus = Bus::new(7);
    for i in 1..=80 {
        bus.push(event(i, Event::Screen(i)), 3);
    }
    assert_eq!(bus.depth(), 1);
    assert_eq!(bus.merged, 79);
    assert_eq!(bus.pop(4).unwrap().event, Event::Screen(80));
    bus.push(event(81, Event::Partial(None)), 4);
    bus.push(event(82, Event::Partial(Some(Preview::Notes))), 4);
    assert!(bus.pop(100).is_none());
    assert!(!bus.push(
        Envelope {
            session: 6,
            ..event(91, Event::Cancel)
        },
        5
    ));
}
#[test]
fn voice_mixed_and_documents_verify_every_step() {
    for case in [Scenario::Voice, Scenario::Mixed, Scenario::Documents] {
        let s = run(case);
        assert_eq!(s.state(), State::Completed);
        assert_eq!(s.finished[0], Preview::Notes);
        assert_eq!(
            s.finished[1],
            if case == Scenario::Documents {
                Preview::Documents
            } else {
                Preview::Greeting
            }
        );
        assert_eq!(s.agent.observations.len(), 3);
        assert_eq!(s.engine.timeline.len(), 2);
        assert!(s.agent.objective.is_empty());
        assert_eq!(s.agent.stats().0, 0);
    }
}
#[test]
fn speculative_mismatch_never_confirms() {
    let mut s = run(Scenario::Sensitive);
    assert_eq!(s.state(), State::Waiting);
    assert_eq!(s.agent.corrections, 1);
    assert!(s.agent.tentative.is_none() && s.finished.is_empty());
    s.confirm(0, 1, 21.);
    assert_eq!(s.state(), State::Waiting);
    s.confirm(1, 1, 22.);
    advance(&mut s, 89, 100);
    assert_eq!(s.finished, [Preview::Draft]);
}
#[test]
fn cancellation_during_pause_replacement_and_shutdown() {
    let mut s = Session::default();
    s.scenario(Scenario::Voice, 0.);
    advance(&mut s, 1, 5);
    s.pause(1.3);
    let token = s.agent.token();
    std::thread::spawn(move || token.cancel()).join().unwrap();
    s.tick(1, 1.4);
    assert_eq!(s.agent.phase, Phase::Emergency);
    assert!(s.engine.pending().is_none());
    s.scenario(Scenario::Replacement, 2.);
    advance(&mut s, 9, 14);
    assert_eq!(s.id(), 3);
    s.reply(2, Some("send:sample"), 4.);
    advance(&mut s, 17, 55);
    assert_eq!(s.finished, [Preview::Notes, Preview::Greeting]);
    let mut open = Session::default();
    open.scenario(Scenario::Voice, 0.);
    let token = open.agent.token();
    drop(open);
    assert!(token.cancelled());
}
#[test]
fn stale_dialog_provider_and_permissions() {
    for case in [
        Scenario::Changed,
        Scenario::Stale,
        Scenario::Denied,
        Scenario::Dialog,
        Scenario::Uncertain,
        Scenario::Budget,
    ] {
        let s = run(case);
        assert_eq!(s.state(), State::Error, "{case:?}");
        assert!(s.finished.is_empty());
        assert!(s.engine.pending().is_none() && s.agent.token().cancelled());
    }
    let s = run(Scenario::Timeout);
    assert_eq!(s.agent.retries, 1);
    assert_eq!(s.agent.requests, 2);
    assert_eq!(s.state(), State::Completed);
}
#[test]
fn interruption_correction_and_concurrent_stop() {
    for case in [
        Scenario::Interrupt,
        Scenario::Correction,
        Scenario::Emergency,
    ] {
        let s = run(case);
        assert_eq!(s.state(), State::Stopped);
        assert!(s.engine.pending().is_none());
        assert!(s.finished.is_empty());
        assert_eq!(s.agent.stats().0, 0);
    }
}
#[test]
fn injected_screen_text_is_not_a_proposal() {
    let s = run(Scenario::Injection);
    assert_eq!(s.finished, [Preview::Notes]);
    assert!(!s.engine.backend.draft);
}
#[test]
fn reviewed_frame_and_confirmations_are_isolated() {
    let mut s = Session::default();
    s.start_agent("งาน", 0.);
    s.bind_frame(8);
    s.reply(1, Some("planning"), 0.2);
    s.plan(
        1,
        Some(8),
        &["send:sample".into(), "send:sample".into()],
        0.3,
    );
    advance(&mut s, 2, 8);
    s.confirm(1, 1, 2.1);
    advance(&mut s, 9, 20);
    assert_eq!(s.finished.len(), 1);
    assert_eq!(s.state(), State::Waiting);
    s.invalidate_frame(Some(10), 5.1);
    s.confirm(1, 1, 5.2);
    advance(&mut s, 22, 30);
    assert_eq!(s.finished.len(), 1);
    assert_eq!(s.state(), State::Stopped);
}
#[test]
fn native_refusal_and_session_limits() {
    let mut s = run(Scenario::Sensitive);
    assert_eq!(
        WindowsExecutor.apply(s.engine.pending().unwrap()),
        Err(Status::Locked)
    );
    s.tick(1, 100.);
    assert_eq!(s.state(), State::Error);
    s.policy.profile = Profile::Supervised;
    assert!(!s.start_agent("run", 101.));
}
#[test]
fn partial_audio_only_never_acts() {
    let mut s = Session::default();
    s.listen(0.);
    s.agent.signal(Event::Partial(Some(Preview::Draft)), 0.1);
    advance(&mut s, 1, 10);
    assert_eq!(s.agent.tentative, Some(Preview::Draft));
    s.agent.signal(Event::Final(Some(Preview::Notes)), 3.);
    advance(&mut s, 13, 50);
    assert!(s.engine.pending().is_none());
    assert_eq!(s.agent.corrections, 1);
}
#[test]
fn duplicate_plan_and_delayed_reply_fail_closed() {
    let mut s = Session::default();
    assert!(!s.start_agent(&"x".repeat(4001), 0.));
    assert!(s.start_agent("Freefall open Notes", 0.));
    s.reply(1, Some("planning"), 0.1);
    s.reply(1, Some("open:notes"), 0.2);
    s.reply(1, Some("send:sample"), 0.3);
    advance(&mut s, 2, 20);
    assert_eq!(s.state(), State::Error);
    assert!(s.finished.is_empty());
    assert!(s.start_agent("Freefall Hello", 6.));
    s.reply(1, Some("planning"), 6.1);
    s.reply(1, Some("send:sample"), 6.2);
    assert_eq!(s.state(), State::Deciding);
    assert!(s.engine.pending().is_none());
}

#[test]
fn replay_after_many_messages_and_emergency_at_each_transition() {
    let mut bus = Bus::new(7);
    for i in 1..=10_000 {
        assert!(bus.push(event(i, Event::Request), 2));
        assert_eq!(bus.pop(2).unwrap().correlation, i);
    }
    assert!(!bus.push(event(1, Event::Request), 2));
    let mut seen = Vec::new();
    for case in [
        Scenario::Voice,
        Scenario::Sensitive,
        Scenario::Timeout,
        Scenario::Changed,
        Scenario::Uncertain,
    ] {
        for n in 0..32 {
            let mut s = Session::default();
            s.scenario(case, 0.);
            advance(&mut s, 1, n);
            if !s.active() {
                continue;
            }
            seen.push(s.agent.phase);
            let token = s.agent.token();
            let before = s.finished.clone();
            let id = s.id();
            s.emergency(n as f64 * 0.25 + 0.01);
            assert!(token.cancelled());
            s.confirm(id, 1, 9.);
            s.reply(id, Some("open:notes"), 9.);
            advance(&mut s, 40, 80);
            assert_eq!(s.agent.phase, Phase::Emergency);
            assert!(s.engine.pending().is_none());
            assert_eq!(s.finished, before);
        }
    }
    for phase in [
        Phase::Awaiting,
        Phase::Simulating,
        Phase::Verifying,
        Phase::Planning,
        Phase::Recovering,
        Phase::Replanning,
    ] {
        assert!(seen.contains(&phase), "{phase:?} missing from {seen:?}");
    }
}

#[test]
fn repeated_session_cleanup_and_stop_measurement() {
    let mut s = Session::default();
    for turn in 0..1000 {
        let now = turn as f64;
        s.scenario(Scenario::Voice, now);
        s.tick(s.id(), now + 0.2);
        let token = s.agent.token();
        s.emergency(now + 0.3);
        assert!(token.cancelled());
        assert!(s.stop_us.is_some());
        assert!(s.agent.objective.is_empty());
        assert!(s.engine.pending().is_none());
        assert_eq!(s.agent.stats().0, 0);
        assert!(s.agent.timeline.len() <= 48);
    }
}
