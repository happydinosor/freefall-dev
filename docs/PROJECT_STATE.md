# Project state · 0.3.0

PR #4 merged at beb4477. Phase 4 is proposed on feature/screen. Phase 5 is unapproved.

Implemented consent-gated WGC integration, synthetic preview, masked JPEG review, independent vision profile, structured observations, incremental proposals and simulated execution of up to four steps. [Settings](CONFIGURATION.md) persist, capture and cloud permission do not.

Linux verification covered the synthetic UI, including independent draft confirmations, restart with masks retained, mocked image input, Rust and Python tests and upstream regressions. The Windows MSVC target passed cross-checks. No real screen capture, hardware interaction, real Windows vault use or live provider inference was tested.

Limitations include conservative single-window restrictions, potential transient desktop changes between checks, no automatic sensitive-content recognition, a one-minute frozen snapshot lifetime and estimated spending limits. No mouse or keyboard execution. Complete the [manual checklist](WINDOWS_VALIDATION_CHECKLIST.md) before relying on native capture.
