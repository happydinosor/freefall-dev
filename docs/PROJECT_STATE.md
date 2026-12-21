# Project state · 0.2.0

PR #3 merged at c1731f8. Phase 3 branch feature/brain extends the simulation using the same upstream pin. Review required before merging. Phase 4 is unapproved.

Implemented the supervised Python bridge, independent provider profiles, strict single-step streaming, credential operations, usage ledger and simulated safety gate. All six original scenarios remain available.

Linux checks include fixture UI screenshots, Rust/Python bridge startup, cancellation, restart and mocked provider streams. No paid inference, live provider verification, physical Windows testing, real capture or input injection. The build workflow is distinct from desktop validation.

Remaining limitations include session-only profiles, strict response syntax, limited capability metadata, approximate cost limits, no multi-step execution, no screen or voice integration and no global hotkey. Verify real vault behavior, Thai rendering and local server interoperability on Windows before relying on them.
