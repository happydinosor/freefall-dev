# Test matrix

## Phase 14 · development

H23 covers parameterized planning, explicit voice modes, unrelated outcomes, replay, fresh targets and profile restarts. Linux mock results are linked below. See the Phase 14 PR for Windows CI. Hardware pending. [Evidence](PHASE14_TEST_RESULTS.md) · [Rollback](ROLLBACK.md)

Baseline 0.3.0 at 3aaada3. [Windows CI](https://github.com/happydinosor/freefall-dev/actions/runs/50797315439) passed the release build, extraction, setup and project suites. Linux ran 18 Rust and 15 Python project tests plus 191 upstream regressions. Totals overlap across platforms. No live inference or hardware was exercised.

| Case | Cloud evidence | Windows runner evidence | Physical Windows |
|---|---|---|---|
| H1 UI and startup | Linux virtual display, bridge restart and settings tests passed | Build, setup, bridge and settings passed | Pending |
| H2 Windows vault | Mock endpoint scoping passed | Module import and mock tests passed | Pending |
| H3 Window capture | Synthetic preview passed, native code cross-checked | Native code compiled, synthetic tests passed | Pending |
| H4 Monitor geometry | Negative origin crop passed | Geometry tests passed | Pending |
| H5 Privacy and restricted desktops | Mask, consent and expiry tests passed | Synthetic checks passed, restricted desktop untested | Pending |
| H6 GPU and load | Duplicate and backpressure tests passed | Synthetic queue tests passed | Pending |
| H7 Local inference | Mock image payload and observation binding passed | Mock tests passed | Pending |
| H8 Stop and override | Queue cancellation and repeated confirmation passed | Simulated interruption tests passed | Pending |
| H9 Microphone and input | Synthetic voice and preview only | Simulation only | Negative checks pending, live operation out of scope |

For each version run [project and upstream regressions](TESTING.md), formatting, lint and the Windows workflow. Record counts, skipped cases, commit, runner and results per case. Append new baselines. Use [physical procedures](HARDWARE_VALIDATION_PENDING.md) to record separate device evidence.

## Voice · 0.4.0

H1–H9 regression and H10–H13 candidate evidence. Linux passed 21 project Rust tests, 23 Python tests, 191 upstream tests and both Linux and MSVC target Clippy. H10 uses a mocked stream. H11 uses generated audio, mocked HTTP and scripted Thai and English. H12 uses a fake speaker and exclusive UI state tests. H13 native probes and export require manual verification. Linux virtual display screenshots show Fixture only.

Windows CI status is tied to the exact commit in the [PR checks](https://github.com/happydinosor/freefall-dev/actions/workflows/windows.yml?query=branch%3Afeature%2Fvoice). Pending at authoring. All physical checks remain pending.

## Desktop · 0.5.0

H1–H13 keep their physical status. H14 uses synthetic element and geometry checks only. H15 uses tagged events, mock intervention and simulated held-input cleanup. H16 tests direct lock refusal for all action kinds. Linux virtual display checks cover English and Thai simulated typing. Windows CI covers compilation, synthetic suites and packaging only. See the [exact head check](https://github.com/happydinosor/freefall-dev/actions/workflows/windows.yml?query=branch%3Afeature%2Fdesktop) for current status. H14–H16 physical checks pending.

Linux passed 33 project Rust tests including 12 desktop tests, 23 Python tests and 191 pinned upstream tests. Formatting, Clippy on Linux and the Windows MSVC target, and offline cargo check passed. No paid services or physical devices were used.

## Real-time agent · 0.6.0

H17 covers session replacement, staged virtual verification, pause and cancellation, limits, routing and voice-to-gate fixtures. [Windows results by commit](https://github.com/happydinosor/freefall-dev/actions/workflows/windows.yml?query=branch%3Afeature%2Frealtime) cover compilation and synthetic tests. All H1–H17 physical checks remain pending.

The 0.6.0 Linux run passed 45 Rust project tests, 26 Python tests and 191 pinned upstream tests. Both Clippy targets and local checks passed. Screenshots use a synthetic X display. See [benchmark](END_TO_END_TESTING.md) for queue timings. Evidence for the Windows run belongs to the exact PR commit.

## Audit · 0.6.1

| Coverage | Linux Cloud | Windows runner | Physical |
|---|---|---|---|
| Rust session, desktop, media, bridge, reducer | 47 passed, fmt, check and Clippy passed, including Windows-target Clippy | [Exact PR checks](https://github.com/happydinosor/freefall-dev/actions/workflows/windows.yml?query=branch%3Aaudit%2Fsecurity-reliability) required | H1–H18 pending |
| Python protocol, mock HTTP, privacy and child failure | 33 passed, Ruff passed on the four changed Python files | Same workflow, Python 3.12 | No real devices or providers |
| Pinned upstream Rust | 191 passed | Compiled as project dependencies, separate upstream suite run on Linux | No drive tests |
| Windows release ZIP, SHA-256 and setup | No local Windows build | Verify successful release, extraction, setup and upload in the matching run | H18 pending |

See [reliability audit](RELIABILITY_AUDIT.md) for the initial startup timeout and replay benchmark correction. These totals supersede earlier candidate results.

## Packaging · 0.6.2

Linux Cloud passed 47 Rust application tests, 33 Python tests and 191 pinned upstream tests, formatting, Clippy including the Windows target, the event benchmark and debug executable smoke. Welcome screenshot uses a synthetic X display. The [first packaging attempt](https://github.com/happydinosor/freefall-dev/actions/runs/51332170332) passed compilation and project tests, then failed in the packaging step. Log downloads returned 403. See the exact PR head for subsequent results.

The Windows job tests ZIP content hashes, isolated PATH, space and Thai path handling, authenticated startup, virtual Notes, missing and corrupt interpreter rejection, portable data, silent install, reinstall and uninstall. Runner Python and SDKs remain installed. These are headless tests. Physical H19, cross-version upgrade, interrupted installation recovery, first-run rendering, microphone, vault, hooks and external models remain unverified.

[Run 51333462556](https://github.com/happydinosor/freefall-dev/actions/runs/51333462556) timed out at portable startup. The append-only lock was replaced with read/write access and the probe now returns an exit code on contention. [Run 51334892901](https://github.com/happydinosor/freefall-dev/actions/runs/51334892901) at c560803 passed the full Windows workflow including a held-lock case and published the artifact. Independent download returned HTTP 403. The following revision adds a refused-install test with an unrelated executable and promotes individual hashes to the workflow summary. Check the [PR head](https://github.com/happydinosor/freefall-dev/pull/11/checks) before downloading.

## Performance · 0.6.3

Linux Cloud passed 50 application Rust tests, the separately invoked timing sample, 36 Python tests, 191 pinned upstream Rust tests, formatting, both Clippy targets, check, Ruff on changed Python files and the event benchmark. Cases include budget and duplicate guards, serial profile limits, resized privacy masks, same-frame denial, repeated cancellation, lock refusal and restart. [Paired results](BENCHMARK_RESULTS.md) include regressions. Check [Windows CI](https://github.com/happydinosor/freefall-dev/actions/workflows/windows.yml?query=branch%3Afeature%2Fperformance) against the reviewed head. H20 remains unverified.

## 0.6.4 · H21

[Fault map](FAULT_INJECTION.md) and [Linux runs](STRESS_TEST_RESULTS.md) cover simulated queues, privacy, session and process loss. Windows workflow repeats 12 virtual rows and a short soak before release and installation checks. Record run ID and exact head on the PR. Device and long-duration wall runs remain pending.

## 0.6.5 · H22

Linux and MSVC cross-check results in [readiness](RELEASE_READINESS.md). Validation tests exercise generation cancellation, consent, unavailable runtime, skip, retry, redaction, isolated service probes and locked execution. Windows Actions exercises both distributions and extended soak. Record actual run and digests on the review PR. Hardware and long endurance pending.

H23 covers repeated premature format, wrong style, cancellation before a reply and at approval, denial of blue, and disposable folder recovery. [Evidence](PHASE14_TEST_RESULTS.md)

### Phase 15 stabilization

See [Phase 15 laptop procedure and evidence boundaries](PHASE15_STABILIZATION_TH.md). Retest multi-style formatting, approval denial, Thai clipboard handoff and optional local voice lifecycle on the exact build. Portable excludes the optional speech engine and weights. If validation fails, use the previously verified Portable build and retain its separate settings directory. No change to the frozen hardware candidate.

H15.1 · [Ollama structured output and physical retest](PHASE15_1_TH.md) · Windows laptop acceptance pending.

H15.2 · [Planner isolation](PLANNER_ISOLATION.md) · [Windows retest](PLANNER_BENCHMARK_TH.md) pending.

H15.3 · [Opt-in planner and Windows acceptance](PHASE15_3_TH.md) pending.

[H15.4 · Hybrid planner and review deadlines](PHASE15_4_TH.md) · opt-in local simulation, physical acceptance pending. Roll back to the separate 3c7b656e folder.
