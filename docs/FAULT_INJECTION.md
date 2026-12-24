# Fault injection map

Run [the suites](TESTING.md) sequentially. Fixtures communicate only through in-process transports or the isolated authenticated bridge. A failed assertion blocks publishing.

| Injection | Boundary and oracle |
|---|---|
| Disconnect, missing local endpoint, read timeout, broken stream, 401, 429, 503, invalid output, denied literal | test_stress.Faults uses MockTransport. One loopback-targeted attempt, mapped error, no preview or fallback. Twelve delayed requests receive two cancels each. |
| Long, mixed, padded and misleading instructions | A 7,000-space suffix previously reached literal routing because trimming preceded validation. brain.py now rejects raw input over 4,000 characters first. Nonliteral suffixes require ordinary planning or rejection. No permission change. |
| Duplicate response, late plan or confirmation, display changes, dialog, uncertainty, prompt-like UI | tests/realtime.rs, desktop.rs and stress.rs bind generations, validate independent steps, stop unsafe continuation and exercise fresh recovery. |
| Masked motion during stop, full queues, missing observations | src/screen.rs submits 120 frames to a bounded worker and checks decoded masks and duplicate suppression. Session replies after cancellation cannot act. Saturation and retry bounds are separate bus checks. |
| Partial speech, corrections, device loss, feedback and speculative proposals | test_voice, test_realtime and Rust realtime exercise mock loss, overflow, playback interlock, pause and partial-only refusal. Wall producer suppresses audio during synthetic playback. |
| Process exit, interrupted startup, missing dependencies, socket loss | test_stress kills three private children immediately. test_audit kills an authenticated child and verifies fresh credentials and disconnect cleanup. Bridge tests cover client exit. |
| Disk exhaustion, corrupt settings | src/config.rs injects StorageFull after sync before replacement. Old bytes survive, temporary file disappears. Invalid schemas fail closed. |
| Missing or invalid interpreter, partial upgrade | packaging/build.py checks exit codes, removes the installed interpreter before reinstall and repeats smoke. This models damaged state. Real power interruption and installer transaction rollback are pending. |

No real disk filling, machine-wide exhaustion, external provider termination or destructive power tests. Cancellation cannot retract transmitted content. Provider labels and terminal reducer states are checked in code. Manual review of localized UI messages across all failures remains pending.
