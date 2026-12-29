# Validation

## Phase 14 · development

Run the Phase 14 commands for the development branch. Earlier benchmark scripts targeting the frozen four-action workflow are historical evidence. [Evidence](PHASE14_TEST_RESULTS.md) · [Rollback](ROLLBACK.md)

## Phase 8 audit

Use Python 3.12 with setup.cmd on Windows or a fresh environment and requirements.txt on Linux. Initialize the upstream submodule and fetch both locked Rust graphs first. Set LOCALAPPDATA to an isolated writable test directory. Run in order to avoid collisions on 127.0.0.1 port 18765.

```text
cargo fmt --check
cargo clippy --locked --offline --all-targets -- -D warnings
cargo check --locked --offline --all-targets
cargo test --locked --offline
cargo run --locked --offline --example event_bench
python -m unittest -v
cargo test --locked --offline --manifest-path upstream/clients/Cargo.toml -p freefall-client-core -p freefall-windows
```

The Python suite includes test_audit. It terminates only a child it starts, simulates missing dependencies and uses mock HTTP endpoints. See [results and limits](RELIABILITY_AUDIT.md). Keep all native interaction tests manual.

## Phase 4

Run cargo test --locked --offline for all Rust targets and python -m unittest -v for all Python tests, sequentially. Keep port 18765 available. Screen tests use generated pixels and the upstream JPEG fixture. They exercise masks, change detection, queue pressure, expiration, negative coordinates, migration, image adapter payloads, local-only rejection and separate approvals. Real WGC and desktop tests require the [manual checklist](WINDOWS_VALIDATION_CHECKLIST.md).

## Phase 3 regressions

Initialize the pinned submodule. Use Python 3.12 and install requirements.txt in .venv. Activate it before testing. Use a writable local application data directory and keep port 18765 free. Run the original commands below plus `python -m unittest -v test_providers` and `cargo test --locked --offline --test bridge`. The local service test rejects missing and invalid authorization and duplicate listeners. Run these suites sequentially. The bridge test starts the real child, reconnects, cancels a fixture stream and verifies local confirmation. Mock HTTP tests cover all provider families, discovery, credential errors, malformed text, cancellation, local policy and budget accounting. No paid calls.

On Windows, verify the ZIP hash and setup, check fixture startup and close, then separately test vault save and deletion with a disposable test value on a trusted local server. Do not share credentials. Check Thai and English task rendering and cancellation on both themes. Windows CI verifies builds and mock tests only.

## Original regression checks

After initializing the pinned submodule and fetching locked dependencies, run from the project root with stable Rust and Python 3.12.

```text
cargo fmt --check
cargo clippy --locked --offline --all-targets -- -D warnings
cargo check --locked --offline --all-targets
cargo test --locked --offline --lib
cargo test --locked --offline --test offline
python -m unittest -v test_brain
```

Unit tests cover malformed commands, identical and changed frames, transcript cleanup and log minimization. The integration suite advances a deterministic clock through six scenarios, cancellation at each step, stale confirmation, pause, denial and double Escape. Python streams chunks through upstream fakes with socket connection attempts blocked. No live keys are needed.

For upstream regression tests in a Linux development checkout, fetch its separate locked dependencies first. Run `cargo test --locked --offline --manifest-path upstream/clients/Cargo.toml -p freefall-client-core -p freefall-windows`. Do not run real desktop automation on a personal machine.

## Windows manual checks

Disconnect the network after building. Follow [the guide](USER_GUIDE.md) for all six tasks. Verify both languages, Thai combining marks, keyboard navigation, scaling at 100% and 150%, both themes and stop while paused or awaiting confirmation. Verify system microphone and capture indicators remain off and no external app receives input. Record OS build, commit and actual outcomes. Compilation alone does not verify these properties.

## Voice · 0.4.0

Run the full suites above sequentially. The Python suite includes python -m unittest -v test_voice. Generated PCM and mocked streams exercise VAD, device loss, missing heartbeat, queue bounds, consent, HTTP failures and playback cancellation. The Rust bridge starts the isolated Python child and checks Thai partial and final messages. For manual tests follow [voice capture](VOICE_CAPTURE.md).

## Desktop · 0.5.0

Run cargo test --locked --offline --test desktop as part of the complete suite. Exercise the JSON schema, identities, display mapping, expired approvals, takeover, injected tags, stopped queues, mock mismatch and lost observations. Windows CI runs this target without opening a desktop, installing hooks or invoking UIA. Test the optional integrations manually using the checklist only.

## Real-time agent · 0.6.0

Follow [end-to-end testing](END_TO_END_TESTING.md). Run the real-time integration target and benchmark in addition to the prior commands. All mocks and fixtures are offline.

See [Phase 11 stress tests](STRESS_TESTING.md) for the separate synthetic runner and artifact dashboard.
