# Project state · 0.5.0

PR #6 entered feature/screen at 7b13fba. PR #5 merged to main at 6e79aee. PR #7 merged at e895a1b. Phase 6 is proposed on feature/desktop. No approval for Phase 7 or native input.

Implemented opt-in speech input, draft review, interruptible sample speech and diagnostics. Linux fixtures and mocks passed. See [test matrix](TEST_MATRIX.md). Physical audio, WGC, live models and recognition quality remain unverified.

Implemented consent-gated WGC integration, synthetic preview, masked JPEG review, independent vision profile, structured observations, incremental proposals and simulated execution of up to four steps. [Settings](CONFIGURATION.md) persist, capture and cloud permission do not.

Linux verification covered the synthetic UI, including independent draft confirmations, restart with masks retained, mocked image input, Rust and Python tests and upstream regressions. The Windows MSVC target passed cross-checks. No real screen capture, hardware interaction, real Windows vault use or live provider inference was tested.

Limitations include conservative single-window restrictions, potential transient desktop changes between checks, no automatic sensitive-content recognition, a one-minute frozen snapshot lifetime and estimated spending limits. No mouse or keyboard execution. Complete the [manual checklist](WINDOWS_VALIDATION_CHECKLIST.md) before relying on native capture.

## Desktop · 0.5.0

[Phase 6](DESKTOP_AUTOMATION.md) adds a closed simulated action protocol, per-step checks, permission controls, synthetic drills and locked Windows adapters. Linux fixture and regression results are in the [matrix](TEST_MATRIX.md). UIA, hotkeys, physical takeover and native input have no physical verification.
