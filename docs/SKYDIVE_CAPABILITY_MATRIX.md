# Capability matrix · Freefall 0.6.1

“ChatGPT Skydive” is the owner's strategic reference. No verified public specification for that name was available during this review. The [OpenAI announcement](https://openai.com/index/introducing-chatgpt-agent/), [help article](https://help.openai.com/en/articles/11752874-chatgpt-agent) and [computer use guide](https://developers.openai.com/api/docs/guides/tools-computer-use/) were inaccessible through this environment (HTTP 403). These are leads only. Every external capability, latency and parity rating below remains **unknown**. Recheck primary sources, publication dates and product identity before attributing any capability.

| Requested capability | Freefall evidence | Gap before evaluation |
|---|---|---|
| Floating agent overlay | src/dashboard.rs renders an in-window panel | No separate overlay. Need consent visibility, focus, accessibility and capture exclusion tests. |
| Global activation | Optional Windows safety monitor in src/desktop/windows.rs only handles safety signals | No global activation. Must separate activation from stop and avoid shortcut collisions. |
| Screen annotations | src/screen.rs preview and masks, simulated target view | No live annotation surface. Need stable frame alignment across DPI and focus changes. |
| Interactive teaching | Reviewed draft and step confirmations in src/main.rs | No lesson model or demonstration capture. Define consent, deletion and session boundaries first. |
| Native multimodal streaming | voice.py segments speech, brain.py streams text and processes individual approved images | Separate paths, no synchronized live duplex stream. Require revocable media permissions and packet budgets. |
| Cursor speed | Dormant fixed Windows adapter | No runtime cursor control. Native drive stays locked. |
| Low latency | Bounded reducer and [synthetic timings](RELIABILITY_AUDIT.md) | No end-to-end Windows or speech response measurement. |
| Comparable completion | Deterministic virtual scenarios and fixture plans | No matched third-party runs or statistically comparable completion rates. |

See [gap analysis](COMPETITIVE_GAP_ANALYSIS.md) and [benchmark plan](BENCHMARK_STRATEGY.md). This matrix grants no implementation approval.

## 0.6.3 evidence update

Freefall now has [resource profiles](PERFORMANCE_PROFILES.md) and [synthetic latency comparisons](BENCHMARK_RESULTS.md). Real interaction latency, voice accuracy, acceleration and external task-completion parity are unknown. Existing gaps and scope restrictions still apply.

## 0.6.4 evidence boundary

[Task fixtures](TASK_BENCHMARKS.md) support future paired measurements of interruption, synthetic verification and recovery. Native control, office editing, wall-clock device endurance and competitive scores remain unverified. Use the [paired protocol](BENCHMARK_STRATEGY.md) only for equivalent supported tasks. No parity claim.
