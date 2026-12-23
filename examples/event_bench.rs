//! CPU-only microbenchmark. No sleeps, real media, model calls, or native actions.
use freefall_demo::realtime::{Bus, CAP, Envelope, Event};
use std::{hint::black_box, time::Instant};
fn sample(id: u64, event: Event) -> Envelope {
    Envelope {
        version: 1,
        session: 1,
        correlation: id,
        at: 1,
        expires: 5000,
        event,
    }
}
fn report(name: &str, mut v: Vec<u128>) {
    v.sort_unstable();
    println!(
        "{} n={} median={} ns p95={} ns p99={} ns",
        name,
        v.len(),
        v[v.len() / 2],
        v[v.len() * 95 / 100],
        v[v.len() * 99 / 100]
    );
}
fn main() {
    let mut bus = Bus::new(1);
    let mut normal = Vec::with_capacity(100000);
    for i in 0..100000 {
        let start = Instant::now();
        assert!(bus.push(black_box(sample(i, Event::Observe)), 2));
        black_box(bus.pop(2).unwrap());
        normal.push(start.elapsed().as_nanos());
    }
    report("push+pop", normal);
    let mut cancel = Vec::with_capacity(10000);
    let mut peak = 0;
    for _ in 0..10000 {
        let mut b = Bus::new(1);
        for i in 0..CAP {
            assert!(b.push(sample(i as u64, Event::Observe), 1));
        }
        peak = peak.max(b.peak);
        let token = b.token();
        let start = Instant::now();
        assert!(b.push(sample(100, Event::Emergency), 1));
        assert!(token.cancelled());
        assert_eq!(b.pop(1).unwrap().event, Event::Emergency);
        cancel.push(start.elapsed().as_nanos());
        assert_eq!(b.depth(), 0);
    }
    report("emergency+clear+pop", cancel);
    println!("peak depth={peak}");
}
