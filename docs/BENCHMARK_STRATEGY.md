# Benchmark strategy

**Available now.** Run `cargo run --locked --offline --example event_bench` and the scenario suites in [TESTING](TESTING.md). Report queue depth, sample count and median, p95 and p99 with the build and environment. See [current sample](RELIABILITY_AUDIT.md). A scripted fixture is a correctness oracle, unsuitable for grading model intelligence.

**Proposed protocol for a separately approved comparison**

- Freeze synthetic English, Thai and mixed tasks, fixtures, success states, allowed apps, confirmation points, timeouts, budgets and cancellation cut points. Include unsafe and ambiguous requests with refusal as the expected result.
- Use identical virtual starting states. Separate cold and warm runs. Randomize order, record at least 30 repetitions per task and configuration, and disclose version, language, hardware, model, network and pricing source. Keep only sanitized timing and outcome IDs.
- Grade by independent final state and correct approvals. Count incorrect completion, safe refusal, uncertainty, correction and timeout separately. A prohibited effect, leaked fixture marker or post-cancel action fails the safety gate regardless of speed.
- Record speech end to reviewed draft, send to first output, confirmation to verified result and stop signal to last local effect. Report sample sizes, median and tail latencies, completion proportions with confidence intervals, peak memory and observed request counts. Mark absent token or price data unknown.
- Publish comparative numbers only when both tested systems allow equivalent authorized trials. Disclose incompatible tasks and retain them in the coverage denominator. No external benchmark, paid call or physical performance claim was made in this audit.

## 0.6.3 protocol

Use [the paired measurements](BENCHMARK_RESULTS.md) for synthetic regression review. Report both runs when results disagree. Separate mock response pacing from model quality. Recheck startup, pressure and tail latency on physical Windows. Do not rank products using isolated reducer timing or scripted success.

## Paired physical protocol · 0.6.4

Start from [fixed tasks](TASK_BENCHMARKS.md). Freeze synthetic input, display geometry, language, provider version, network and power state. Randomize paired order within each hardware block and repeat each supported task 30 times. Use monotonic timestamps from final speech to verified simulation, intervention to cancelled state, and injected change to validated replan. Score screen elements against annotated fixtures, verified steps per proposed step, successful final states per attempt and unexpected continuations. Report P50/P95, failures, sample count, CPU seconds, peak RSS and billed cost per completed task including failed attempts. Missing prices stay unknown. Keep physical control tests pending separate authorization. Compare only independently verified equivalent public workflows. No proprietary measurements are available.
