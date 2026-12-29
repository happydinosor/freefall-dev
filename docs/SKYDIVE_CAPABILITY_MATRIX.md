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

## Public research follow-up

Google Search and Bing were blocked by the Cloud proxy (CONNECT HTTP 403).
GitHub public search and the following project READMEs were accessible. They
identify **Skydive** as a ChatGPT desktop feature and point to
[OpenAI Help article 20001745](https://help.openai.com/en/articles/20001745).
That article also returned proxy HTTP 403. Product identity is corroborated
by public secondary references. Exact plan limits, architecture, latency and
availability still require first-party verification.

| Public source | What its authors describe | Freefall decision |
|---|---|---|
| [Community comparison](https://github.com/95percentile/awesome-skydive) and [architecture roundup](https://github.com/sleep2agi/Awesome-SkyDive) | Compare platform and provider support, and discuss continuous interaction and change-gated screen updates. | Measure completed workflows and user steps independently. Use changed frames to reduce work, subject to existing consent and masking. |
| [Valen-Team Open Skydive](https://github.com/Valen-Team/open-skydive) | Guide-only target highlighting, selected-area sharing, interruption and individual approval. | Prototype guide-only behavior against approved frames with visible target previews. Reject stale or moved targets and leave actual interaction to the user. |
| [MiniSkydive](https://github.com/MiG-NJU/MiniSkydive) | Full-duplex research prototype and a benchmark covering multi-turn and real-time tasks. Its README labels Windows a preview. | Measure cancellation and replanning during a correction as well as final task completion. Treat its published numbers as author-reported and do not compare unmatched environments. |

The first implementation in PR #19 exposes a user-triggered copy of verified
editor output for use in Windows apps. Next acceptance cases are a Thai document
handoff, a spreadsheet artifact preserving range formatting, and guide-only
screen interaction with a stale-target test. Validate each against synthetic
inputs before comparing to the owner's workflows. Do not infer Quota or native
execution privileges from these references. No reference project code was reused.
