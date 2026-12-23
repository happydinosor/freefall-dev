# End-to-end tests and synthetic performance

Run the [regression commands](TESTING.md) with the app closed and port 18765 available. Run Rust and Python suites sequentially. No keys, physical capture or network inference required.

- cargo test --locked --offline --test realtime exercises all sixteen dashboard scripts, virtual time, priority, coalescing, session replacement, duplicate replies, cancellation, stale context, repeated confirmations, permissions and verification failure.
- cargo test --locked --offline --test bridge runs the isolated authenticated Python child. A generated tone yields a scripted Thai final. An explicit fixture review sends it through the two model roles to the real Rust gate. Two steps verify and emergency cancellation invalidates the pending draft.
- python -m unittest -v test_realtime checks limits, duplicate suppression, local-only enforcement and cancelled dispatch waits. Existing vision and provider tests exercise mock HTTP payloads.
- cargo run --locked --offline --example event_bench measures the local bus with Instant. Repeat on a quiet system before comparing runs.

See [audit timings](RELIABILITY_AUDIT.md) for 0.6.1.

## Linux Cloud sample · 0.6.0 debug build

| Operation | Iterations | Median | p95 | p99 |
|---|---:|---:|---:|---:|
| Insert and consume one observation | 100,000 | 651 ns | 702 ns | 901 ns |
| Enqueue emergency, clear full queue, check token and consume | 10,000 | 561 ns | 601 ns | 1,022 ns |

Peak depth was 32. The measured interval excludes filling the queue, media work, thread scheduling, rendering, network, model inference and hardware response. The dashboard reports actual queue residence in milliseconds, including deliberate pacing. These are separate measurements. This benchmark cannot establish physical stop latency or Windows reliability.
