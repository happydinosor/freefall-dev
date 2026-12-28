# Test evidence and reproduction

## Regression boundary

Linux rerun against the unchanged candidate runtime and the new audit tests. Rust formatting, host check, all-target Clippy on host and Windows MSVC target, 61 Rust tests (59 original + 2 audit), 43 Python tests and 191 pinned upstream core and Windows crate tests passed. The one ignored frame performance sample ran separately. [Raw values](../audit/evidence/local.json) preserve the earlier 59-test baseline. Windows GitHub Actions is a separate check on the audit PR. See the PR for its final result and commit. No live upstream runner.

| Evidence | Strength | Remaining gap |
|---|---|---|
| tests/offline.rs, desktop.rs and realtime.rs | Deterministic stale generation, bounded queues, interruption, safety, permissions, lock and confirmation checks | Fixtures control timing, synthetic effects and observation changes. No physical emergency or target test. |
| tests/bridge.rs and Python unit suite | Process lifetime, authorization, local policy, masking/consent paths, cancellation, redaction, mock failures and budgets | A successful round trip cannot establish semantic accuracy, every possible privacy boundary or Windows vault behavior. |
| [HTTP and WS trials](PLANNER_INTEGRATION_AUDIT.md) and tests/audit.rs | Real child, streamed preview, denial in UI. Recorded actions replayed at Session boundary against wrong session, wrong action, emergency, changed desktop and fresh approval. Separate gate/apply/verify clock probe. | Replay consumes a frozen response. It cannot detect transport drift by itself. Rerun matrix and GUI when changing the contract. |
| [Interface](HANDS_ON_TESTING.md) and [soak](ENDURANCE_RESULTS.md) | Visible state, persistence and sustained scheduled load outside unit tests | Coordinate replay has no semantic oracle. Compare screenshots. Child churn and separate synthetic Rust workers limit leak and concurrency conclusions. |
| stress.py and benchmark fixtures | Repeatable reference tasks and resource bounds | Virtual spreadsheet and file outcomes are outside the planner vocabulary. Require an independent postcondition for the original task before crediting completion. |

## Reproduce on a disposable Linux x64 host

Use CPython 3.12 in a fresh virtual environment, stable Rust with rustfmt and Clippy, Xvfb, X11, Xtst, xwininfo, Mesa and ImageMagick. Use a clean checkout with the baseline object, synthetic data only, no provider credentials and free loopback ports 18765, 18766 and 1234. Fetch dependencies first. Keep assertions enabled. Run sequentially from the root. Use an empty test account with no personal files. The display scripts create their own X server.

```bash
git submodule update --init
python -m pip install -r requirements.txt
cargo fetch --locked
cargo fetch --locked --manifest-path upstream/clients/Cargo.toml
export CARGO_PROFILE_DEV_DEBUG=0
export LOCALAPPDATA=$(mktemp -d) XDG_CACHE_HOME=$(mktemp -d) AUDIT_OUTPUT=$(mktemp -d)
cargo build --locked --offline
cargo fmt --check
cargo clippy --locked --offline --all-targets -- -D warnings
# Additional compile lint with the MSVC Rust target installed
cargo clippy --locked --offline --all-targets --target x86_64-pc-windows-msvc -- -D warnings
cargo check --locked --offline --all-targets
cargo test --locked --offline
python -m unittest -v
cargo test --locked --offline --manifest-path upstream/clients/Cargo.toml -p freefall-client-core -p freefall-windows
cargo test --locked --offline --bin freefall-demo performance_sample -- --ignored --nocapture
cargo run --locked --offline --example event_bench
python benchmarks.py
cargo test --locked --offline --test audit -- --nocapture
python audit/matrix.py > "$AUDIT_OUTPUT/matrix.json"
python audit/productivity.py > "$AUDIT_OUTPUT/tasks.json"
python audit/worker.py > "$AUDIT_OUTPUT/spawn.json"
python audit/replay.py < audit/workflow.txt
python audit/replay.py < audit/multimodal.txt
python audit/display.py < audit/timing.txt
python audit/probe.py 3600 > "$AUDIT_OUTPUT/endurance.jsonl"
python audit/results.py
python audit/coverage.py
```

results.py summarizes the checked-in evidence. To recompute with fresh data, use a disposable copy of audit/evidence, replacing each input including the local timing fields in local.json. coverage.py regenerates the frozen source map. JSON token under fresh_children means elapsed milliseconds to receive the bootstrap line. No bearer value is saved. Machine-readable files and images are repository evidence, separate from the frozen release.

## Failures and exclusions

The spreadsheet semantic mismatch, manual transcript handoff, lost profile tuning and timing misses are audit findings even with passing assertions. See [priorities](REMEDIATION_ROADMAP.md). The usage interruption, focus failure, shifted controls and successful retries are recorded in [progress](AUDIT_PROGRESS.md) and the walkthrough. No 90-minute run, uninterrupted single-process hour, physical device, model weights, live API, credential entry, native execution, competitive comparison or validation-file pair written via the GUI. Real configurations and OS input are outside these tests.
