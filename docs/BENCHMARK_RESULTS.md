# Synthetic performance report · 0.6.3

**Decision.** Keep the exact masked duplicate fast path and reduced idle repaint cadence. Do not promise faster startup or consistently faster changed frames. Idle CPU missed the provisional threshold in this environment. No real Windows hardware, paid model, recognition accuracy or competitor result is represented.

## Environment and protocol

Codex Cloud Linux x86-64, four CPU equivalents by cgroup quota, Rust 1.100.1, CPython 3.12.14, development build with debug symbols off. Baseline 46d176b4b6d22ef1f3e873e770f7f7000738653b with timing harness only. Final application source 676f9b88f3f03739619c497a95d9c4f1c5b25a7c. Same machine, port, development environment and data fixtures. Sequential runs, no CPU affinity or cache flushing. Shared host load and cold starts affect results. A preliminary optimized run is reported separately below.

Use an isolated local data directory, active Python virtual environment, initialized pinned upstream and cached locked dependencies. Reserve port 18765. Run without other Freefall instances.

```text
cargo build --locked --offline
cargo test --locked --offline --bin freefall-demo performance_sample -- --ignored --nocapture
cargo run --locked --offline --example event_bench
python benchmarks.py
DISPLAY=:95 python idle_bench.py
```

The last command assumes a dedicated synthetic Xvfb display at 1060×740×24. For baseline reproduction copy both Python benchmark files from the application source above, append only the ignored performance_sample test from src/screen.rs to the baseline screen module and change visibility of voice::complete to pub(super). The optional shortcut comparison in the final script runs only as a within-version experiment. Omit that loop to match the original baseline. The smoke timer includes process creation, instance lock, child startup, first authenticated pong, simulated Notes and exit. It excludes window rendering. The child timer ends at the first token line after binding, without recording the token.

## Paired measurements

Each latency cell lists upper median / P95 / P99 in **nanoseconds** using sorted index floor(n × fraction). Signed changes compare final against baseline in the same order. Ten-sample tails both select the maximum and are descriptive only. A single illustrative run cannot establish significance.

| Measurement | n | Baseline | Final | Change, ns | Change, % |
|---|---:|---:|---:|---:|---:|
| masked_duplicate | 100 | 93652426 / 209627280 / 345387684 | 15704 / 33170 / 1590619 | -93636722 / -209594110 / -343797065 | -99.983 / -99.984 / -99.539 |
| masked_change | 100 | 109190662 / 230679896 / 280162065 | 92053651 / 213222737 / 525411457 | -17137011 / -17457159 / 245249392 | -15.695 / -7.568 / +87.538 |
| transcript | 10000 | 391 / 571 / 752 | 380 / 431 / 581 | -11 / -140 / -171 | -2.813 / -24.518 / -22.739 |
| apply | 10000 | 30 / 40 / 41 | 30 / 30 / 31 | 0 / -10 / -10 | +0.000 / -25.000 / -24.390 |
| verify | 10000 | 60 / 70 / 100 | 60 / 70 / 71 | 0 / 0 / -29 | +0.000 / +0.000 / -29.000 |
| push+pop | 100000 | 120 / 150 / 161 | 120 / 150 / 170 | 0 / 0 / 9 | +0.000 / +0.000 / +5.590 |
| emergency+clear+pop | 10000 | 150 / 221 / 330 | 131 / 171 / 230 | -19 / -50 / -100 | -12.667 / -22.624 / -30.303 |
| application | 10 | 585385702 / 1021399923 / 1021399923 | 575921381 / 1134946344 / 1134946344 | -9464321 / 113546421 / 113546421 | -1.617 / +11.117 / +11.117 |
| brain | 10 | 350946061 / 488415373 / 488415373 | 305370258 / 789830693 / 789830693 | -45575803 / 301415320 / 301415320 | -12.987 / +61.713 / +61.713 |
| fixture_pair | 10 | 1098382728 / 1308043314 / 1308043314 | 1110734654 / 1142136736 / 1142136736 | 12351926 / -165906578 / -165906578 | +1.125 / -12.684 / -12.684 |
| audio | 10000 | 1652 / 2334 / 5248 | 451 / 651 / 912 | -1201 / -1683 / -4336 | -72.700 / -72.108 / -82.622 |

- Screen samples include cloning a 480×270 RGB fixture with a 20% × 20% mask, scaling to 320×180 and encoding changed frames. One unmasked pixel toggles in the changed case. No capture, preview upload or network time. Exact duplicate P95 fell to 0.033 ms. Changed-frame P95 decreased to 213.2 ms but P99 increased to 525.4 ms. A preliminary optimized run had 124.8 ms median and 280.1 ms P95 for changes. The source cache adds a comparison on misses and up to 6 MiB. Keep its size ceiling, use Eco under sustained change and re-evaluate on device.
- Transcript measures the mixed-language completeness rule. Audio measures copying, admission and consumption of a synthetic 40 ms PCM block. Neither measures speech recognition. Apply measures a virtual Open operation. Verify measures only fresh observation and expected effect comparison, excluding the complete safety gate and UI pacing.
- The 32-entry queue reached depth 32 in both runs. Empty-queue insert and consume P95 of 0.00015 ms meets the provisional 50 ms **internal** goal. Emergency insert, token invalidation, full queue clear and consume had P95 of 0.000171 ms, below 100 ms. These timings exclude inbound delivery, GUI scheduling, physical input cessation, child termination and provider cancellation. Voice interruption under 300 ms and actual rendered UI responsiveness remain unmeasured.
- Both headless startup samples were below the five-second target even at their maxima. The preliminary optimized median was 915 ms versus 585 ms baseline. Final median was 576 ms, but the maximum regressed. The more variable brain startup tail also needs investigation. No Windows cold-start claim.
- The ordinary mixed-language fixture used 10 decisions and 10 planner calls per 10 tasks on both builds. Its slower final median includes deliberate 70 ms fake chunk delays. In a separate matched 0.6.3 experiment with ten exact open:notes requests per setting, planner frequency fell from 10 to 0 (−100%) with literal routing. Decisions stayed at 10. Median changed from 1080.5 to 500.0 ms (−580.5 ms, −53.7%). Both P95 and P99 were 1172.6 versus 592.0 ms. No real token or price savings were measured.

## Resource and cleanup evidence

The isolated X display test waited five seconds then measured process CPU time and summed RSS for the idle UI and its one child over 15 seconds. One logical CPU equals 100%. Idle CPU fell from 178.27% to 32.87% (−145.40 percentage points, −81.6%). A preliminary optimized sample was 33.13%. Even divided by four CPU equivalents the final figure is about 8.2%, above the 3% goal. This includes virtual display rendering work inside the UI process. It cannot predict laptop power consumption.

Summed start RSS was 113,852,416 versus 113,725,440 bytes (−126,976 bytes, −0.11%). It increased by 16,384 versus 20,480 bytes over the window. Summing RSS can double-count shared pages. A separate 250,000-block synthetic audio loop after warm-up used 2.012 versus 0.247 CPU seconds (−1.765 s, −87.7%). Python RSS changed by zero versus +4,096 bytes. Different initial resident sets and allocator noise limit inference. The first optimized loop showed zero growth. The test checks bound adherence over many operations, not sustained real-time audio. A 1,000-session regression checks cancellation, bounded history and objective cleanup. No multi-day soak or proof of leak freedom.
