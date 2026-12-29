# Phase 14 verification record

Internal 0.6.5.1 on the PR #15 merge base a6f64e69. The tagged reference remains unchanged. Windows CI, head SHA, build artifacts and final hashes are recorded on the Phase 14 pull request. Treat any gate without a successful check on that revision as pending.

## Linux Cloud

Rust fmt, all-target check, Clippy on host and Windows MSVC target passed. 68 distinct first-party Rust tests passed, including the binary integration test which relaunches itself in a disposable profile. Count it once. The ignored performance sample ran separately. Python passed 45 tests, including seven V2 adapter formats over mocked HTTP and preflight denials for remote, Fixture and exhausted routes. The pinned Rust upstream core and Windows suites passed 191. The first integration build caught a conflicting Rust borrow, corrected before rerunning. Ruff import ordering and literal style in the replay harness were corrected. No live service, paid API, Windows hardware or actual inference used.

The binary test starts the real brain and Rust Link, authenticated WS and an ephemeral loopback SSE server, then drives Brain::poll and Session::tick. It exercises the production Custom adapter, not FakeProvider. tests/provider14.py deliberately implements a small deterministic policy, including reversed style order and invalid replies. It reads the actual observation and grounded goals. Success indicates correct orchestration on controlled responses. The quality of a live model remains unknown.

| Application path | Checks |
|---|---|
| Editor | Open editor, open and type, Thai text, mixed text, unseen names, Thai and English meeting templates, specific paragraph, select, click, scroll, read |
| Files and windows | Navigate Reports, Thai rename, switch to Files, unexpected dialog and moved window followed by re-observation and approval |
| Sheet | Select B2:C3, format a header in two orders, inspect all four cells, write C3, change range, exhaust the budget after a prerequisite |
| Errors | Ambiguous language correction, unsupported terminal and screen requests, injected permission field, premature completion, unrelated Notes, repeated refresh, inconsistent read-back |
| Lifecycle | Cancel a delayed planner and replace its instruction, interrupt after a step, prevent replay, stale focus, changed permission, automatic and reviewed final transcripts, explicit legacy drill isolation |

## UI evidence

The real debug application ran in Xvfb at 1060×740. A temporary schema-2 profile selected two simulated LM Studio roles served by a local HTTP double. All data is synthetic. The earlier application used the fixed Notes fixture. The new trial deliberately proposed the same wrong operation over the HTTP adapter. No physical desktop was driven.

- [Before](phase14/before.png) and [after](phase14/wrong.png) for “format spreadsheet”. The latter asks for target and change with zero verified actions.
- [Final draft](phase14/final.png), [reviewed submission](phase14/review.png), [one-shot permission](phase14/optin.png) and [automatic result](phase14/result.png).
- [Bold approval](phase14/approve.png), [blue approval](phase14/second.png) and [four verified steps](phase14/format.png).
- [Unsupported](phase14/unsupported.png), [false completion](phase14/false.png), [cancelled](phase14/cancel.png), [emergency](phase14/emergency.png) and [Thai light theme](phase14/light.png). Corrupt read-back was injected in the binary test rather than through an application backdoor.
- After separate exits and launches [Eco](phase14/eco.png), [Performance](phase14/performance.png), [Custom](phase14/custom.png) and [Balanced](phase14/balanced.png) retained selection. No automatic recording. Xvfb warned about socket directory ownership but opened its own isolated display. Screenshots precede the final addition of the isolated fixture controls and template label.

## Measured timings

[Recorded trials and statistics](phase14/timing.json) from a Linux debug run with 100 ms request spacing, four-millisecond test polling and automatic test-harness approvals. The sample covers 23 successful measured trials among 32 instrumented runs. Other fault and voice cases run outside the timing loop. Stages include the production adapter and synthetic SSE, without actual model compute. Decision and planner metrics exclude pacing. Receipt times can coincide on a single polling tick. Values below use milliseconds and the sorted upper median.

| Boundary | N | P50 | P95 |
|---|---:|---:|---:|
| Submit to decision metric receipt |23|111.201|186.313|
| Decision metric to first validated operation |23|99.741|107.298|
| Submit to first validated operation |23|210.911|244.404|
| Decision HTTP stage |23|10|72|
| Planner HTTP stage |38|10|15|
| Simulation tick including gate |38|0.021|0.163|
| Verification tick |38|0.043|0.076|
| Verified to next validated operation |15|116.097|196.691|
| Submit to objective verified |23|239.606|1077.454|

One internal cancellation measured 0.061 ms from cancel enqueue through Session interruption. This does not time remote cancellation. Excludes normal UI repaint delay, human review and physical capture. The application default remains 500 ms spacing. No production latency claim.

## Reproduction

Follow [the offline prerequisites](TEST_QUALITY_AUDIT.md) in a disposable checkout with free loopback ports. Run the following sequentially with Python 3.12 and stable Rust. UI replay requires Xvfb, ImageMagick, xwininfo and XTest. It drives only the X server created by the harness. Confirm screenshots manually as coordinates can vary. The Phase 13 scripts and results describe the original tag.

```bash
export LOCALAPPDATA=$(mktemp -d) XDG_CACHE_HOME=$(mktemp -d) CARGO_PROFILE_DEV_DEBUG=0
cargo fmt --check
cargo clippy --locked --offline --all-targets -- -D warnings
cargo check --locked --offline --all-targets
cargo test --locked --offline
python -m unittest -v
cargo test --locked --offline --manifest-path upstream/clients/Cargo.toml -p freefall-client-core -p freefall-windows
cargo test --locked --offline --bin freefall-demo performance_sample -- --ignored --nocapture
cargo run --locked --offline --example event_bench
cargo test --locked --offline --bin freefall-demo production_path -- --nocapture > /tmp/phase14-tests.log
python audit/phase14_metrics.py < /tmp/phase14-tests.log
cargo build --locked --offline
AUDIT_OUTPUT=$(mktemp -d) python audit/phase14.py < audit/phase14.txt
```

## Windows laptop follow-up on 1490acb

Owner screenshots show startup, local Brain connection, offline Notes and bilingual greeting demos, in-app emergency stop during simulation, and return to Idle after restart. Ollama `qwen3-vl:2b-instruct` served both roles through loopback. The Thai open-and-write task verified two actions in 10.4 s. The two-style header task stopped with a provider error. Single-style Thai and English requests both stopped with zero verified actions and the old `unrelated` label. The English trial took 3.2 s, including 1.50 s decision and 1.56 s planner. A local log showed HTTP 200 on the Thai retry. The rejected operation and exact cause remain unknown.

The follow-up build distinguishes wrong objective, unavailable prerequisites and repeated verified effects. The message includes only the fixed operation name. Regression tests supply both Thai and English objectives and check that rejection leaves the workspace unchanged. Physical retest should repeat `format header bold` on the same model and record the new message. Do not submit raw provider output.

The owner retested build 288166d with the same Ollama model. The English task stopped after 7.1 s with zero verified actions and the new workspace prerequisite diagnostic for `format`. The active virtual window was Editor. The follow-up sends a current, objective-bound sheet prerequisite to the planner. It is advisory and goes through the existing independent checks if proposed. The dynamic regression covers focus, range selection and removal of the hint when both prerequisites hold. Live model retest remains pending.

## H23 · Phase 14 Windows follow-up on 81dc0a5

The client substitutes just one currently required sheet step for a valid, matching, unfinished format. It discards the premature action. A fresh ticket and workspace check are required on every turn. Starting from Editor allow four requests for one style and five for two. Existing limits and approval rules remain in force.

Local Windows debug test with loopback qwen3-vl:2b-instruct in both roles, five requests allowed, synthetic text and automated virtual approvals. Run cargo test --locked --offline --bin freefall-demo ollama_headers -- --ignored --nocapture with the model already installed and served locally. English bold completed twice (9.683 s, 4.857 s), then Thai (6.063 s). All four cells A1:D1 verified per run. No physical Office, voice or visual rendering claim. Deterministic tests cover denial of blue after bold and emergency invalidation while pending or awaiting approval.

On a Restricted child process the CMD compile check passed. CleanupTest.cs injected No then Yes for a unique disposable folder. The real Windows Recycle Bin received the folder and restored its marker. An external control remained unchanged. The parent policy was RemoteSigned. Manual double-click, graphical confirmation, Thai activity display and isolated VM uninstall remain pending. The CMD now handles Portable folders only. See [cleanup](../tools/windows/README.md).
