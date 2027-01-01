# Known issues and validation risks

## Phase 14 development

Remaining P0 for broad real-world autonomy is independent grounding of open-ended intent. Unknown goals cannot complete. The current parser accepts bounded forms, reports use a blank template, and correction creates a new disposable task. P1 includes live provider conformance, no persistent Whisper, the existing 500 ms pacing, reported idle CPU and frame-tail variability, and unverified physical stop, UIA, voice and vision. Default three requests are insufficient for a four-effect header. Adjust explicitly. Check [development results](PHASE14_TEST_RESULTS.md). Older records follow.

Open at 0.6.3. Risks are unverified unless explicitly identified as implementation limits.

| ID | Cases | Limit or risk | Mitigation and closure |
|---|---|---|---|
| K1 | H1, H2 | Older unsigned builds need Python 3.12 x64. The 0.6.2 candidate bundles it. Hardware rendering and native vault operations pending. | Test setup and deletion on Windows. Never elevate or weaken protections. |
| K2 | H3–H5 | WGC uses a conservative single-window guard. Process exclusions cannot identify every sensitive surface. The separate native flag was added in 0.4.0. | Stay synthetic during cloud work. Validate scope and restricted desktop transitions. |
| K3 | H6, H7 | Integrated graphics load and local model support unknown. Frozen observations expire after 60 seconds. | Measure on device, keep Fixture available and reject stale results. |
| K4 | H8, H9 | Escape is window-local. The optional Windows global stop remains unverified. Native input remains locked. | Keep live automation disabled. Test negative controls only. |
| K5 | H1 | Downgrade and schema recovery are documented but untested on the laptop. | Keep a verified prior ZIP and isolated settings backup. Rehearse R3. |

Append new findings with affected commit, case, severity, reproduction, mitigation and retest evidence. Keep resolved entries with the fixing revision.

## Voice · 0.4.0

K6 · H10–H13. Address and completion hints are heuristic. Energy detection can mistake noise for speech. Changing an input requires reselection. Local decoder startup can exceed the deadline. Speech playback is manual only. Detection does not establish permissions. Use Fixture and text if any check fails.

## Desktop · 0.5.0

K7 · H14–H16. UIA and vision are separate samples. UIA is blocked on masked frames. Slow providers can outlive the read deadline. Global registration can conflict with another shortcut. UI polling can delay intervention. Use Emergency stop and R1. Native input is intentionally inaccessible and requires a separate reviewed validation plan.

## Real-time agent · 0.6.0

K8 · H17. A stalled UI, provider cancellation or native callback can delay interruption. Content already sent cannot be recalled. Review samples and vision may disagree. No live retries or automatic destination changes. Recovery uses manual resubmission. Return to offline fixtures and use R1 on unexpected behavior.

## K9 · H1–H18 · 0.6.1

See [findings A01–A13](SECURITY_FINDINGS.md) for evidence, severity, residual risk and retest procedures. Physical stop timing, local path redirection, upstream provider buffering and signed provenance remain open. No comparison to a verified external product is available.

## K10 · H19 · 0.6.2

Unsigned executable and setup. Runner tests cannot exclude missing OS libraries, antivirus interference, unusual path limits, inaccessible removable storage or shortcut conflicts. No tray, in-place runtime repair or automatic updates. The Debug console opens the release page on request. Per-user reinstall does not prove cross-version rollback. Keep a known-good archive and use [recovery](UPDATE_AND_ROLLBACK.md).

## K11 · H20 · 0.6.3

Virtual display idle CPU exceeded the provisional goal. Startup and changed-frame tails varied and regressed in some samples. The masked source cache uses up to 6 MiB extra. Slow native callbacks, queue overflow, GPU memory, battery use and real-world interruption remain unqualified. See [results](BENCHMARK_RESULTS.md). Use Balanced, stop workloads and roll back if needed.

## 0.6.4

[Idle load and frame/startup tails](PERFORMANCE_REGRESSIONS.md) remain open. A brief soak cannot exclude gradual leaks. Masked frames, simulated speech suppression and agent scenarios are component loads. Live integrated device behavior, installation after actual power loss and external cancellation are unverified. Office operations remain mock-only.

## 0.6.5 · H22

Unsigned packages. Local listeners can be unrelated services. Hardware probe uses best-effort WMI with coarse model matches. Vault readiness checks callable interfaces only. Capture quality, display alignment, global stops, credential persistence, Thai recognition and live inference require separate evidence. Manual outcomes are self-reported and clear on restart. Probe latency includes UI scheduling. [High virtual idle load and frame variability](RELEASE_CANDIDATE.md) remain. A failed WMI query may require restarting the local Brain. No physical power-loss test.

- On the owner's Windows laptop, Ollama `qwen3-vl:2b-instruct` verified a Thai editor task but failed header formatting in both languages. Diagnostic detail was added for the next retest. See [Phase 14 evidence](PHASE14_TEST_RESULTS.md).

H23 still needs manual Thai rendering and dialog checks. The default three-request cap is insufficient for header formatting from Editor. [Evidence](PHASE14_TEST_RESULTS.md)

### Phase 15 stabilization

See [Phase 15 laptop procedure and evidence boundaries](PHASE15_STABILIZATION_TH.md). Retest multi-style formatting, approval denial, Thai clipboard handoff and optional local voice lifecycle on the exact build. Portable excludes the optional speech engine and weights. If validation fails, use the previously verified Portable build and retain its separate settings directory. No change to the frozen hardware candidate.

H15.1 · [Ollama structured output and physical retest](PHASE15_1_TH.md) · Windows laptop acceptance pending.

H15.2 · [Planner isolation](PLANNER_ISOLATION.md) · [Windows retest](PLANNER_BENCHMARK_TH.md) pending.

H15.3 · [Opt-in planner and Windows acceptance](PHASE15_3_TH.md) pending.

[H15.4 · Hybrid planner and review deadlines](PHASE15_4_TH.md) · opt-in local simulation, physical acceptance pending. Roll back to the separate 3c7b656e folder.
