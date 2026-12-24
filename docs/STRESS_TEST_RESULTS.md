# Phase 11 results · Linux Cloud

[Raw aggregates](stress-report.json) from the 0.6.4 harness based on 09ac059, seed 173, 25 Hz, 5 ms per mock chunk, 60 seconds. Shared Linux x64 runner, debug Rust 1.100, Python 3.12. Background regression builds overlapped part of this sample. Compare counts under fixed seeds, never absolute timings across hosts.

| Mode | Wall s | CPU % one core | RSS change bytes | Fixture stages started | Completed | Cancelled | Cancel P50 / P95 / P99 µs |
|---|---:|---:|---:|---:|---:|---:|---|
| Eco |15.038|6.91|114688|408|90|46|33 / 148 / 247|
| Balanced |15.040|10.26|0|375|83|42|33 / 107 / 463|
| Performance |15.010|8.09|4096|378|84|42|39 / 216 / 2189|
| Custom |15.034|9.31|0|393|87|44|36 / 341 / 972|

The runner recorded 105,097 counted checks and zero failures. Additional Rust and Python assertions gate publication. 1,554 stage starts in 60.122 s include planners cancelled at entry. No network cost. For all 12 virtual rows combined, 4,680,000 ticks produced 514,800 merges, 37,440 expected refusals (overflow and closed queues), 9,196 simulated requests, 5,840 finished steps and 612 bounded timeout recoveries. Worst per-row sampled event P99 was 17,797 ns. Each sample measures push through drain every hundredth tick. Queue high-water 32. The independent 100,000 push/pop microbenchmark had P95 160 ns.

100 active emergency stops across nine states measured 371 / 961 / 1,923 ns P50/95/99 through synchronous token invalidation, pending clear, inactive state and queue check. These share one return boundary. The 10,000 emergency queue microbenchmark had P95 200 ns. Both clear the provisional internal targets in this sample. Replayed proposals and confirmations afterwards produced no new reducer requests or actions. Python measures task cancellation through awaited cancellation, separately. No measurement of socket cutoff, provider-side cessation, physical hotkeys or device latency.

Linux regressions passed 55 Rust tests plus the separately invoked timing test, 40 Python tests and 191 upstream Rust tests. Formatting, Clippy with warnings denied including the MSVC cross-target and host all-target check passed. Consult the exact PR head workflow for Windows evidence. See [reproduction](STRESS_TESTING.md), [tails](PERFORMANCE_REGRESSIONS.md) and [release limits](RELEASE_READINESS.md).
