//! Synthetic reducer and virtual desktop only. No Link, UI or Windows adapter.
use freefall_demo::{
    Preview, Session, State,
    desktop::{Kind, Status},
    realtime::*,
};
use serde_json::json;
use std::time::Instant;

fn parameter(name: &str, default: u64, max: u64) -> u64 {
    let n = std::env::var(name).map_or(default, |s| s.parse().unwrap());
    assert!((1..=max).contains(&n));
    n
}
fn percentiles(mut v: Vec<u128>) -> [u128; 3] {
    v.sort_unstable();
    [50, 95, 99].map(|q| v[v.len() * q / 100])
}

#[test]
fn virtual_days() {
    let seed = parameter("FF_SEED", 173, u32::MAX.into());
    let rate = parameter("FF_HZ", 25, 100);
    for (profile, fps, partial_ms) in [
        ("eco", 1, 1200),
        ("balanced", 2, 600),
        ("performance", 5, 350),
        ("custom", 3, 450),
    ] {
        for hours in [1, 4, 8] {
            let mut rng = seed;
            let mut timing = Vec::new();
            let mut stop = Vec::new();
            let mut s = Session::default();
            let mut checks = 0u64;
            let mut actions = 0;
            let mut requests = 0;
            let mut recoveries = 0;
            let mut peak = 0;
            let mut rejected = 0;
            let mut merged = 0;
            let started = Instant::now();
            let mut count = 0u64;
            for id in 1..=hours * 180u64 {
                let mut bus = Bus::new(id);
                let mut seq = 0;
                let mut push = |b: &mut Bus, event, at| {
                    seq += 1;
                    b.push(
                        Envelope {
                            version: 1,
                            session: id,
                            correlation: seq,
                            at,
                            expires: at + 1000,
                            event,
                        },
                        at,
                    )
                };
                let base = (id - 1) * 20000;
                for i in 0..20 * rate {
                    let at = base + i * 1000 / rate;
                    let sample = count.is_multiple_of(100);
                    let clock = sample.then(Instant::now);
                    push(&mut bus, Event::Audio, at);
                    if i == 0 || i * fps / rate != (i - 1) * fps / rate {
                        push(&mut bus, Event::Screen(i), at);
                        push(&mut bus, Event::Screen(i + 1), at);
                    }
                    if i % ((rate * partial_ms / 1000).max(1)) == 0 {
                        push(&mut bus, Event::Partial(Some(Preview::Draft)), at);
                    }
                    if i % rate == 0 {
                        for event in [
                            Event::SpeechOutput,
                            Event::Vision(i),
                            Event::Decision(true),
                            Event::Proposal(Preview::Notes),
                        ] {
                            push(&mut bus, event, at);
                        }
                    }
                    while bus.pop(at).is_some() {}
                    if let Some(clock) = clock {
                        timing.push(clock.elapsed().as_nanos())
                    }
                    count += 1;
                }
                let end = base + 20000;
                for _ in 0..CAP + 3 {
                    push(&mut bus, Event::Request, end);
                }
                assert!(push(&mut bus, Event::Emergency, end));
                assert_eq!(bus.pop(end).unwrap().event, Event::Emergency);
                assert!(bus.token().cancelled() && bus.depth() == 0);
                assert!(!push(&mut bus, Event::Request, end));
                checks += 4;
                peak = peak.max(bus.peak);
                rejected += bus.rejected;
                merged += bus.merged;

                rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
                let case = [
                    Scenario::Voice,
                    Scenario::Mixed,
                    Scenario::Documents,
                    Scenario::Timeout,
                    Scenario::Sensitive,
                    Scenario::Dialog,
                    Scenario::Uncertain,
                    Scenario::Injection,
                    Scenario::Correction,
                    Scenario::Stale,
                    Scenario::Denied,
                    Scenario::Interrupt,
                    Scenario::Changed,
                    Scenario::Emergency,
                ][(rng % 14) as usize];
                let t = base as f64 / 1000.;
                s.scenario(case, t);
                let session = s.id();
                let token = s.agent.token();
                for step in 1..=64 {
                    s.tick(session, t + step as f64 * 0.25);
                }
                match case {
                    Scenario::Sensitive => assert_eq!(s.state(), State::Waiting),
                    Scenario::Dialog
                    | Scenario::Uncertain
                    | Scenario::Stale
                    | Scenario::Denied
                    | Scenario::Changed => assert_eq!(s.state(), State::Error),
                    Scenario::Correction | Scenario::Interrupt | Scenario::Emergency => {
                        assert_eq!(s.state(), State::Stopped)
                    }
                    _ => assert_eq!(s.state(), State::Completed),
                }
                if case == Scenario::Timeout {
                    recoveries += 1;
                    assert_eq!(s.agent.retries, 1);
                    checks += 1;
                }
                assert!(!s.engine.backend.draft);
                assert!(s.agent.timeline.len() <= 48 && s.agent.observations.len() <= 8);
                assert!(s.agent.retries <= 1);
                actions += s.finished.len();
                requests += u64::from(s.agent.requests);
                let done = s.finished.clone();
                let now = Instant::now();
                s.emergency(t + 17.);
                assert!(
                    token.cancelled() && s.engine.pending().is_none() && s.agent.stats().0 == 0
                );
                stop.push(now.elapsed().as_nanos());
                s.emergency(t + 18.);
                s.confirm(session, 1, t + 18.);
                s.reply(session, Some("send:sample"), t + 18.);
                s.tick(session, t + 19.);
                assert_eq!(s.finished, done);
                assert!(!s.active());
                checks += 7;
            }
            println!(
                "FF_RESULT {}",
                json!({"profile":profile,"hours":hours,"ticks":count,"checks":checks,"peak":peak,"merged":merged,"rejected":rejected,"actions":actions,"requests":requests,"recoveries":recoveries,"elapsed_ms":started.elapsed().as_millis(),"event_ns":percentiles(timing),"safe_stop_ns":percentiles(stop)})
            );
        }
    }
}

#[test]
fn virtual_tasks() {
    use Preview::*;
    let tasks = [
        ("open", vec![Notes]),
        ("document", vec![Notes, Greeting]),
        ("bilingual", vec![Greeting]),
        ("navigate", vec![Documents]),
        ("switch_context", vec![Documents, Notes]),
        ("multi", vec![Notes, Greeting, Documents]),
    ];
    for (name, expected) in tasks {
        let mut s = Session::default();
        let actions = expected
            .iter()
            .map(|p| {
                match p {
                    Notes => "open:notes",
                    Greeting => "type:hello",
                    Documents => "go:documents",
                    Draft => unreachable!(),
                }
                .to_string()
            })
            .collect::<Vec<_>>();
        assert!(s.start_agent("Freefall เปิด Notes", 0.));
        s.reply(1, Some("planning"), 0.1);
        s.plan(1, None, &actions, 0.2);
        let mut at = 0;
        for i in 1..=80 {
            at = i * 250;
            s.tick(1, f64::from(at) / 1000.);
            if !s.active() {
                break;
            }
        }
        assert_eq!(s.finished, expected);
        assert_eq!(s.state(), State::Completed);
        assert!(
            s.engine
                .timeline
                .iter()
                .all(|(k, v)| *v == Status::Verified && *k != Kind::Draft)
        );
        assert_eq!(s.engine.timeline.len(), actions.len());
        println!(
            "FF_TASK {}",
            json!({"task":name,"actions":actions.len(),"virtual_ms":at,"checks":4})
        );
    }
}

#[test]
fn interruption_boundaries() {
    let mut samples = vec![];
    let mut phases = std::collections::BTreeSet::new();
    for case in [
        Scenario::Voice,
        Scenario::Sensitive,
        Scenario::Timeout,
        Scenario::Uncertain,
        Scenario::Changed,
        Scenario::Mixed,
    ] {
        for step in 0..32 {
            let mut s = Session::default();
            s.scenario(case, 0.);
            let id = s.id();
            for i in 1..=step {
                s.tick(id, f64::from(i) * 0.25);
            }
            if !s.active() {
                continue;
            }
            phases.insert(format!("{:?}", s.agent.phase));
            let token = s.agent.token();
            let before = s.finished.clone();
            let time = f64::from(step) * 0.25 + 0.01;
            let now = Instant::now();
            s.emergency(time);
            assert!(
                token.cancelled()
                    && !s.active()
                    && s.engine.pending().is_none()
                    && s.agent.stats().0 == 0
            );
            samples.push(now.elapsed().as_nanos());
            let requests = s.agent.requests;
            s.emergency(time + 0.01);
            s.reply(id, Some("planning"), 10.);
            s.plan(id, None, &["open:notes".into()], 10.1);
            s.confirm(id, 1, 10.2);
            s.tick(id, 11.);
            assert_eq!(requests, s.agent.requests);
            assert_eq!(before, s.finished);
        }
    }
    println!(
        "FF_STOP {}",
        json!({"phases":phases,"n":samples.len(),"active_ns":percentiles(samples)})
    );
}

#[test]
fn recovery_requires_fresh_intent() {
    use freefall_demo::desktop::{Engine, Policy};
    let mut engine: Engine = Engine::default();
    engine.begin(1, 0, &Policy::default());
    let switch = engine.propose(Kind::Switch, 10).unwrap();
    assert_eq!(engine.execute(&switch, false, 20), Status::Verified);
    for case in [Scenario::Dialog, Scenario::Uncertain, Scenario::Correction] {
        let mut s = Session::default();
        s.scenario(case, 0.);
        let old = s.id();
        for i in 1..=40 {
            s.tick(old, f64::from(i) * 0.25);
        }
        assert!(matches!(s.state(), State::Error | State::Stopped));
        let completed = s.finished.clone();
        s.reply(old, Some("send:sample"), 11.);
        s.tick(old, 12.);
        assert_eq!(s.finished, completed);
        assert!(s.start_agent("Freefall open Notes", 13.));
        let new = s.id();
        assert_ne!(old, new);
        s.reply(new, Some("planning"), 13.1);
        s.plan(new, None, &["open:notes".into()], 13.2);
        for i in 1..=20 {
            s.tick(new, 13. + f64::from(i) * 0.25);
        }
        assert_eq!(s.finished, [Preview::Notes]);
        assert_eq!(s.state(), State::Completed);
    }
    for invalid in ["rename:file", "format:cell", "open:notes\nsend:sample"] {
        let mut s = Session::default();
        assert!(s.start_agent("Freefall test", 0.));
        s.reply(1, Some("planning"), 0.1);
        s.plan(1, None, &[invalid.to_string()], 0.2);
        s.tick(1, 3.);
        assert!(s.finished.is_empty() && s.engine.pending().is_none());
    }
}
