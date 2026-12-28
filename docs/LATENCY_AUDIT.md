# Latency measurements

Linux cloud x64, unoptimized Rust debug with debug symbols disabled, CPython 3.12, Xvfb software display. No physical input or real model. [Raw adapter runs](../audit/evidence/matrix.json), [isolated spacing](../audit/evidence/tasks.json), [local benchmarks](../audit/evidence/local.json), [summary](../audit/evidence/stats.json). Units below are ms unless specified. Sorted index floor(n × fraction) gives the upper median. For small n the upper percentiles select the maximum. A dash means the source benchmark did not emit that statistic.

| Boundary | n | P50 | P95 | P99 | Max |
|---|---:|---:|---:|---:|---:|
| Debug app process through --self-test exit |10|366.67|421.96|421.96|421.96|
| Fresh child to first stdout token line |6|156.03|230.00|230.00|230.00|
| Fresh child through authenticated pong |6|158.47|232.67|232.67|232.67|
| First HTTP pair after new child pong |6|80.76|126.32|126.32|126.32|
| Warm unpaced pair through preview |20|22.02|31.07|31.07|31.07|
| Isolated 500 ms gap pair |12|516.44|520.71|520.71|520.71|
| Isolated 100 ms gap pair |12|113.20|117.44|117.44|117.44|
| Consecutive 500 ms gap pair |20|1002.67|1034.90|1034.90|1034.90|
| Consecutive 100 ms gap pair |20|201.93|214.46|214.46|214.46|
| Decision first delta / whole stage at 500 |20|3 / 7|7 / 10|7 / 10|7 / 10|
| Planner first delta / whole stage at 500 |20|2 / 7|5 / 9|5 / 9|5 / 9|
| Request through first forwarded planner delta at 500 continuous |20|997.31|1028.62|1028.62|1028.62|
| Unpaced vision first delta / whole vision stage |15|3 / 7|7 / 10|7 / 10|7 / 10|
| JPEG, vision, decision and planner through preview |15|35.09|47.71|47.71|47.71|
| Tone start to speech event |6|130.59|138.65|138.65|138.65|
| Tone start to first partial |6|536.57|543.25|543.25|543.25|
| Tone start to final |6|2565.95|2570.32|2570.32|2570.32|
| Masked change incl clone, resize and encode |100|79.36|116.35|152.13|152.13|
| Masked duplicate |100|0.016|0.049|1.609|1.609|
| Cancel through ordered pong during delayed planner |12|1.49|3.47|3.47|3.47|
| Mouse button up through changed page heading |24|15.66|27.75|90.89|90.89|

Stage timings begin **after** pacing and budget reservation. First delta is first nonempty mock response content, not tokenizer time. The client clocks start before configuration. No network beyond loopback. Paired submissions on a warmed connection waited at least the configured gap before each measured isolated request. The previous 504/104 ms observations were directionally reproduced with extra HTTP, SQLite and WebSocket overhead. Continuous requests pay the previous planner-to-decision gap too. Ledger.pace (brain.py:190–195,481,552) shares one dispatch timestamp. Fixture profiles bypass this path and sleep per chunk instead. Zero interval is diagnostic only. The GUI floor is 100 ms.

| Internal nanoseconds | n | P50 | P95 | P99 | Max |
|---|---:|---:|---:|---:|---:|
| PCM callback and immediate read |10000|470|561|942|—|
| Engine execute entry through apply entry |10000|651|751|1081|210027|
| Simulated fixed greeting apply |10000|70|110|250|63496|
| Apply return through postcondition and bookkeeping |10000|90|130|200|18869|
| Bus push and pop |100000|120|150|180|—|
| Queue emergency, clear and pop |10000|160|220|370|—|

The wrapper in tests/audit.rs excludes action issue and includes clock overhead. It measures neither the UI nor the full agent. X11 tests alternated Models and Overview and sampled changed title pixels at about 4 ms intervals after release. Idle over 15 s immediately after navigation used 8.5% UI plus 0.1% child of one logical core. The short sample is sensitive to virtual rendering and initial settling.

## Bottlenecks and gaps

- App::update schedules active repaints after 80 ms. Input can trigger earlier draws. Link::serve can wait 60 ms on a read before inspecting outgoing work. Session::pump at src/realtime.rs:511–528 consumes one ordinary event per 160 ms minimum. Five transitions can add hundreds of ms even when checks take microseconds. The [fixture screenshot](../audit/evidence/submitted.png) shows 2.2 s for one simulation. No direct comparison to physical motion.
- The serial vision → decision → planner chain, synchronous ledger work and repeated status totals add up. Frame comparison and triangle resize dominate changed frames. JPEG base64, JSON conversion and request fingerprint serialization add copies. Repaint-driven settings serialization and periodic socket wakeups warrant profiling. No attribution of total CPU to those paths.
- Speech times include paced synthetic audio playback. The final is relative to request start, not calibrated end-of-speech. No real model initialization, acoustic endpoint, real token throughput, paid network latency, Windows first paint or external cancellation were measured. No single autonomous audio-to-action latency exists in the current flow.
