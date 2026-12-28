# Extended wall-clock result

**3,600.119 real seconds** on Linux with 1,721 successful aggregate workflow iterations, 573 cancel barriers and 172 deliberately invalid planner responses followed by valid requests. No failed harness assertions or observed unexpected brain exits. Three controlled connection losses and child replacements. The subsequent usage-limit interruption did not truncate the record. [Raw one-minute samples and terminal row](../audit/evidence/endurance.jsonl) · [Statistics](../audit/evidence/stats.json).

## Method and scope

audit/probe.py soak used a monotonic clock, paced iterations at two seconds minimum except final truncation, and awaited work. An alternate-port wrapper ran the real brain.main on 127.0.0.1:18766 so the GUI could use 18765. Each child had a fresh temporary ledger and its own bearer. The driver hosted the HTTP SSE mock. It filled an eight-block PCM queue then drained it each iteration, submitted a synthetic JPEG through vision and two text profiles, cancelled a delayed planner every third iteration, injected a malformed reply every tenth and ran generated tone VAD and fixture STT every fifteenth. Every 150 iterations starting at one it launched locked Rust stress and masked-frame worker tests as separate short processes. Tests exercised repeated Session creation, queue saturation, verification, cancellation and stale rejection. These processes do not share the HTTP session. The measured task count concerns previews, not executed OS operations.

Each child was deliberately disconnected at roughly 15 minutes and had to exit normally. Its successor had to return a fresh greeting. The driver ran continuously. This was neither an hour of uninterrupted GUI operation nor an hour for one child. Rust stress uses accelerated 1/4/8 h windows. No physical device, live model, Windows suspend, extended GUI memory or real eight-hour session was tested.

| Sampled measurement | Driver including HTTP server | Brain |
|---|---:|---:|
| First / last RSS bytes |26,456,064 / 28,274,688|29,065,216 / 34,365,440|
| Peak sampled RSS bytes |28,274,688|34,365,440|
| Threads min–max |4–5|1|
| Linux descriptors min–max |7–8|9|
| First / last process CPU seconds |0.23 / 22.38|0.29 / 18.91|

Driver growth 1,818,624 bytes, roughly 0.63% of one logical core by endpoint deltas. Brain first/last values span different PIDs. CPU counters reset on replacement. Do not infer single-process growth or total CPU from these endpoints. Sampling missed transients and excludes Rust workers. No proof of leak freedom.

PCM depth reached eight by construction. Rust Bus tests fill the 32-slot queue independently. Ordered cancel → pong latency P50 1.898 ms, P95 5.922, P99 11.944, max 163.275. The handler joins the cancelled job before reading the later ping. This measures local cancellation and transport overhead. The HTTP mock may finish writing afterwards. It cannot establish external billing cutoff, physical intervention or device stop latency.
