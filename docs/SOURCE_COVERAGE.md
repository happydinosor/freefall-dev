# Frozen source coverage

Baseline c37f9f25c62a607b0cb97902ac0e700fdf7dfd94. Every tracked non-document source, fixture, build file and manifest is inventoried. R means runtime path inspection, W means Windows-only static review, B means build path review, T means test method and assertions sampled, M means metadata inspection. Paths are linked to the frozen revision. This is file and functional-path coverage, not an assertion of line-by-line review, branch coverage or proof of correctness.

File | Lines | Scope | Inspected area and boundary
---|---:|---|---
[.github/workflows/windows.yml](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/.github/workflows/windows.yml) | 50 | B | 1-end. PR and manual dispatch, read-only token, compile and package on Windows. No visible desktop test.
[.gitignore](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/.gitignore) | 4 | M | Output and developer exclusions, no runtime effect.
[.gitmodules](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/.gitmodules) | 3 | M | Reference URL, gitlink separately pinned.
[Cargo.lock](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/Cargo.lock) | 3463 | M | Locked resolution and checksums. No package-by-package code review.
[Cargo.toml](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/Cargo.toml) | 18 | M | eframe client, pinned upstream paths, target-specific Windows bindings.
[VERSION](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/VERSION) | 1 | M | 0.6.5 frozen.
[benchmarks.py](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/benchmarks.py) | 109 | T | startup includes self-test exit, child stdout readiness, fixed fixture and CPU loop.
[brain.py](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/brain.py) | 764 | R | 64–144 envelope and endpoints, 146–245 vault and ledger, 246–350 provider schemas, 351–596 dispatch, 599–end authenticated server.
[cases.tsv](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/cases.tsv) | 6 | T | Six fixed inputs including elevation refusal and emergency drill.
[examples/event_bench.rs](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/examples/event_bench.rs) | 53 | T | Enqueue, dequeue and emergency queue clear in one thread.
[idle_bench.py](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/idle_bench.py) | 34 | T | 15 second psutil sample after warmup. Audit used separate display.py sampler.
[packaging/build.py](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/packaging/build.py) | 282 | B | 30–95 input verification and runtime, 96–180 manifest and hashes, 181–end installed smoke and repair.
[packaging/freefall.iss](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/packaging/freefall.iss) | 47 | B | Per-user install, shortcuts, optional startup and existing executable guard.
[requirements-windows.lock](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/requirements-windows.lock) | 14 | M | Hashed wheels. No bundled faster-whisper or CTranslate2.
[requirements.txt](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/requirements.txt) | 5 | M | Development dependencies and platform selectors.
[setup.cmd](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/setup.cmd) | 25 | B | x64 Python 3.12 check, pip hashes, imports. Developer setup only.
[src/brain.rs](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/src/brain.rs) | 725 | R | 7–121 profiles/defaults, 132–331 transport and routing, 390–end send controls and status.
[src/config.rs](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/src/config.rs) | 154 | R | 14–51 migration, 52–117 replacement and persistence. Incomplete preset round trip.
[src/dashboard.rs](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/src/dashboard.rs) | 206 | R | 28–end phase names, scenario selector, objective, metric and speech readout.
[src/desktop/mod.rs](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/src/desktop/mod.rs) | 634 | R | Issue and target schema, 264–427 executor variants, 458–619 authorization and postconditions.
[src/desktop/windows.rs](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/src/desktop/windows.rs) | 171 | W | 26–79 monitoring, 80–end fixed event translation and uninhabited capability. No dispatch test.
[src/lib.rs](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/src/lib.rs) | 490 | R | 39–84 validation/fixtures, 158–262 state and plan, 282–end execution, approvals and tick.
[src/link.rs](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/src/link.rs) | 280 | R | 25–95 queues and worker, 101–161 child lifetime, 162–254 authenticated loop, 255–end data root and tests.
[src/main.rs](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/src/main.rs) | 493 | R | 98–145 entry and fonts, 147–323 update and emergency, 324–end pages and metrics.
[src/native.rs](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/src/native.rs) | 254 | W | 9–158 desktop, display, window and owner guards, 159–end one-shot UIA.
[src/performance.rs](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/src/performance.rs) | 294 | R | Presets, current tuple matching, limits, counters and export.
[src/permissions.rs](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/src/permissions.rs) | 414 | R | 80–165 monitor lifecycle, 166–end policy editing, drill and UIA opt-in. Windows paths static.
[src/realtime.rs](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/src/realtime.rs) | 677 | R | 57–180 bus, 226–360 events, 363–489 session scripts, 490–end reducer.
[src/screen.rs](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/src/screen.rs) | 744 | R | 58–189 synthetic worker/filter, 198–340 expiry and scheduling, 341–end UI and regression probes.
[src/setup.rs](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/src/setup.rs) | 125 | R | 6–48 lock and self-test, 51–end three setup screens.
[src/validation.rs](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/src/validation.rs) | 869 | R | Step descriptions, 420–529 probe state and sanitized evidence, 530–end manual outcomes and preview.
[src/voice.rs](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/src/voice.rs) | 648 | R | 49–118 intent hints, 137–260 start/event/reset, 261–end controls, draft review and diagnostics.
[stress.py](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/stress.py) | 329 | T | Separate asynchronous fixture soak, standalone office references, Cargo invocation and dashboard.
[test_audit.py](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/test_audit.py) | 152 | T | Protocol freshness, endpoints, dependency failure and killed brain recovery.
[test_brain.py](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/test_brain.py) | 36 | T | Fixture and mixed Unicode cases, no semantic oracle.
[test_providers.py](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/test_providers.py) | 231 | T | HTTP mocks, discovery, vault scope, authentication and shutdown.
[test_realtime.py](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/test_realtime.py) | 103 | T | Literal route, deduplication, cancellation, context and audio budgets.
[test_stress.py](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/test_stress.py) | 151 | T | Transport failures, delayed requests and interrupted child startup.
[test_validation.py](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/test_validation.py) | 46 | T | Scoped probes and device-name minimization.
[test_vision.py](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/test_vision.py) | 77 | T | JPEG association and invalid schemas with mocked HTTP.
[test_voice.py](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/test_voice.py) | 152 | T | VAD, buffer, cancellation, HTTP, permission and TTS doubles.
[tests/bridge.rs](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/tests/bridge.rs) | 159 | T | Real child lifecycle plus synthetic approval and frame cases.
[tests/desktop.rs](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/tests/desktop.rs) | 250 | T | Closed schema, lock, focus, expiry, changed target, virtual held state.
[tests/offline.rs](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/tests/offline.rs) | 112 | T | Six demo cases and pause/deny/replay.
[tests/realtime.rs](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/tests/realtime.rs) | 293 | T | Reducer order, replacement, stale replies and emergency sweep.
[tests/stress.rs](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/tests/stress.rs) | 313 | T | Accelerated bus, scripted tasks, stop boundaries and explicit recovery.
[voice.py](https://github.com/happydinosor/freefall-dev/blob/c37f9f25c62a607b0cb97902ac0e700fdf7dfd94/voice.py) | 544 | R | 31–149 audio sources and authorization, 151–236 STT, 237–369 segmentation, 370–end speech and diagnostics.

47 entries. [Reproducible line index and source hashes](../audit/evidence/sources.json) use Python AST definitions and Rust declaration matches. Rebuild with python audit/coverage.py.

Excluded from first-party source totals are Markdown, docs samples and reports, licensed Noto font assets and the upstream gitlink at 67d375713405aab12cea4bc5eadab121d822af71. Upstream provider transport, VAD and capture interfaces were consulted at their integration boundaries. Vendored and package-manager dependencies were not audited internally.

Audit additions are separate. audit/display.py drives isolated X11, replay.py and workflow.txt reproduce the app run, timing.txt measures UI changes, probe.py supplies the loopback transport and soak, matrix.py and productivity.py exercise the adapter, worker.py counts requested spawns, results.py aggregates and coverage.py builds this index. tests/audit.rs replays captured proposals and times gate stages. The workflow adds that Rust test.
