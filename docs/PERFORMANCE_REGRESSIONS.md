# Regression investigation · 0.6.4

Replayed [Phase 10](BENCHMARK_RESULTS.md) on merged 09ac059 before runtime edits. Linux cloud x64 debug without debug symbols, Python 3.12, Rust 1.100, shared CPU. Same commands and boundaries, no laptop, paid inference or real display.

| Measurement | Prior 0.6.3 | Repeat A | Repeat B |
|---|---:|---:|---:|
| UI + brain idle, one core |32.87%|37.53%|49.80%|
| Changed masked frame P99 ms |525.41|319.01|348.69*|
| Application self-test max ms |1135|1404|2124|
| Brain first token line max ms |790|1246|394|

*Frame repeat B includes stage probes in the test build. For 100 changed 480×270 inputs resized to 320, the percentile convention selects the maximum. Clone plus mask, triangle resize and JPEG medians measured separately were 0.008, 85.90 and 25.34 ms. These independent batches do not add to a paired frame measurement. A duplicate skips scale and encode, with median 0.016 ms. The changed tail remains above the historical 280.16 ms baseline. The extreme previous spike did not repeat. Scaling dominates typical cost. Scheduling noise and allocation remain plausible contributors to tails. Keep pre-resize privacy filtering.

For idle, idle_bench.py used Xvfb 1060×740, five seconds warmup and 15 seconds sampling. Splitting the second repeat by process yielded UI 49.73%, child 0.07%. With LP_NUM_THREADS=1 the pair used 19.2% (19.07% UI). Software rasterizer concurrency affects the result. Even that run exceeded 3%. Do not force a renderer setting on Windows.

Ten launches per batch via benchmarks.py. Application includes process creation, bridge self-test and exit. Brain measures until the local session token is emitted. B had the highest application maximum alongside the lowest brain maximum. These unpaired samples cannot identify which startup stage caused the outlier. Maxima stayed under five seconds here. Visible readiness remains unmeasured. Repeat on physical Windows with paired import, handshake, first paint and teardown spans, cold and warm, at least 100 trials each. No runtime tuning justified by these tails.
