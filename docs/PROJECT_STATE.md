# Project state · 0.6.5

Current development milestone 0.6.5.1 follows PR #15 at a6f64e69. Read [integration](GENUINE_AI_INTEGRATION.md) and [test results](PHASE14_TEST_RESULTS.md) before relying on earlier descriptions. The development version is 0.6.6-dev.1. The release tag and native lock are unchanged. A blank report template is not an authored report. Only a limited grammar has independent outcome predicates.

PR #14 merged at c37f9f25. [Phase 13 audit](FULL_SOURCE_AUDIT.md) covers the frozen v0.6.5-rc.1 runtime. No new release or hardware authorization.

PR #13 merged at 5a934eb. Phase 12 on feature/validation prepares the [hardware-validation candidate](RELEASE_CANDIDATE.md). H22, all physical checks and Stage J review remain pending. No native execution authority.

PR #6 entered feature/screen at 7b13fba. PR #5 merged to main at 6e79aee. PR #7 merged at e895a1b. PR #8 merged at 17655ee. PR #9 merged at 3de4817. PR #10 merged the [Phase 8 audit](SECURITY_AUDIT.md) at 8fd058d. PR #11 merged at 46d176b. PR #12 merged at 09ac059. Phase 11 on feature/reliability adds [stress evidence](STRESS_TEST_RESULTS.md) and [release gates](RELEASE_READINESS.md). Phase 10 added a [performance review](BENCHMARK_RESULTS.md). Phase 9 added a [self-contained distribution](PACKAGING.md), bilingual setup and per-user lifecycle checks. [Outstanding risks](SECURITY_FINDINGS.md) include stop timing and local process trust. Physical validation and explicit approval are still required before real input.

Implemented opt-in speech input, draft review, interruptible sample speech and diagnostics. Linux fixtures and mocks passed. See [test matrix](TEST_MATRIX.md). Physical audio, WGC, live models and recognition quality remain unverified.

Implemented consent-gated WGC integration, synthetic preview, masked JPEG review, independent vision profile, structured observations, incremental proposals and simulated execution of up to four steps. [Settings](CONFIGURATION.md) persist, capture and cloud permission do not.

Linux verification covered the synthetic UI, including independent draft confirmations, restart with masks retained, mocked image input, Rust and Python tests and upstream regressions. The Windows MSVC target passed cross-checks. No real screen capture, hardware interaction, real Windows vault use or live provider inference was tested.

Limitations include conservative single-window restrictions, potential transient desktop changes between checks, no automatic sensitive-content recognition, a one-minute frozen snapshot lifetime and estimated spending limits. No mouse or keyboard execution. Complete the [manual checklist](WINDOWS_VALIDATION_CHECKLIST.md) before relying on native capture.

## Desktop · 0.5.0

[Phase 6](DESKTOP_AUTOMATION.md) adds a closed simulated action protocol, per-step checks, permission controls, synthetic drills and locked Windows adapters. Linux fixture and regression results are in the [matrix](TEST_MATRIX.md). UIA, hotkeys, physical takeover and native input have no physical verification.

## Real-time agent · 0.6.0

[Real-time simulation](REALTIME_AGENT.md) uses the existing brain and action gate. The fixture path simulates partial and final events without paid calls. Real profiles require an explicit send. Replanning evaluates the next step locally. Ambiguous outcomes stop. No personal memory, live automation or new integrations.

H23 adds checked prerequisite selection for virtual formatting and a standalone Portable cleanup launcher. [Evidence](PHASE14_TEST_RESULTS.md)

H15.1 · [Ollama structured output and physical retest](PHASE15_1_TH.md) · Windows laptop acceptance pending.

H15.2 · [Planner isolation](PLANNER_ISOLATION.md) · [Windows retest](PLANNER_BENCHMARK_TH.md) pending.

H15.3 · [Opt-in planner and Windows acceptance](PHASE15_3_TH.md) pending.

[H15.4 · Hybrid planner and review deadlines](PHASE15_4_TH.md) · opt-in local simulation, physical acceptance pending. Roll back to the separate 3c7b656e folder.
