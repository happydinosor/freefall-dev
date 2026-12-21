# Test matrix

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
