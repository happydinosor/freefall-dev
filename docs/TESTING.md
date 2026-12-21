# Validation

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
