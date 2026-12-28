"""Enumerate exact baseline sources. Fail on an unclassified tracked file."""

import ast
import hashlib
import json
import re
import subprocess
from pathlib import Path

BASE = "c37f9f25c62a607b0cb97902ac0e700fdf7dfd94"
rows = """.github/workflows/windows.yml|B|1-end. PR and manual dispatch, read-only token, compile and package on Windows. No visible desktop test.
.gitignore|M|Output and developer exclusions, no runtime effect.
.gitmodules|M|Reference URL, gitlink separately pinned.
Cargo.lock|M|Locked resolution and checksums. No package-by-package code review.
Cargo.toml|M|eframe client, pinned upstream paths, target-specific Windows bindings.
VERSION|M|0.6.5 frozen.
benchmarks.py|T|startup includes self-test exit, child stdout readiness, fixed fixture and CPU loop.
brain.py|R|64–144 envelope and endpoints, 146–245 vault and ledger, 246–350 provider schemas, 351–596 dispatch, 599–end authenticated server.
cases.tsv|T|Six fixed inputs including elevation refusal and emergency drill.
examples/event_bench.rs|T|Enqueue, dequeue and emergency queue clear in one thread.
idle_bench.py|T|15 second psutil sample after warmup. Audit used separate display.py sampler.
packaging/build.py|B|30–95 input verification and runtime, 96–180 manifest and hashes, 181–end installed smoke and repair.
packaging/freefall.iss|B|Per-user install, shortcuts, optional startup and existing executable guard.
requirements-windows.lock|M|Hashed wheels. No bundled faster-whisper or CTranslate2.
requirements.txt|M|Development dependencies and platform selectors.
setup.cmd|B|x64 Python 3.12 check, pip hashes, imports. Developer setup only.
src/brain.rs|R|7–121 profiles/defaults, 132–331 transport and routing, 390–end send controls and status.
src/config.rs|R|14–51 migration, 52–117 replacement and persistence. Incomplete preset round trip.
src/dashboard.rs|R|28–end phase names, scenario selector, objective, metric and speech readout.
src/desktop/mod.rs|R|Issue and target schema, 264–427 executor variants, 458–619 authorization and postconditions.
src/desktop/windows.rs|W|26–79 monitoring, 80–end fixed event translation and uninhabited capability. No dispatch test.
src/lib.rs|R|39–84 validation/fixtures, 158–262 state and plan, 282–end execution, approvals and tick.
src/link.rs|R|25–95 queues and worker, 101–161 child lifetime, 162–254 authenticated loop, 255–end data root and tests.
src/main.rs|R|98–145 entry and fonts, 147–323 update and emergency, 324–end pages and metrics.
src/native.rs|W|9–158 desktop, display, window and owner guards, 159–end one-shot UIA.
src/performance.rs|R|Presets, current tuple matching, limits, counters and export.
src/permissions.rs|R|80–165 monitor lifecycle, 166–end policy editing, drill and UIA opt-in. Windows paths static.
src/realtime.rs|R|57–180 bus, 226–360 events, 363–489 session scripts, 490–end reducer.
src/screen.rs|R|58–189 synthetic worker/filter, 198–340 expiry and scheduling, 341–end UI and regression probes.
src/setup.rs|R|6–48 lock and self-test, 51–end three setup screens.
src/validation.rs|R|Step descriptions, 420–529 probe state and sanitized evidence, 530–end manual outcomes and preview.
src/voice.rs|R|49–118 intent hints, 137–260 start/event/reset, 261–end controls, draft review and diagnostics.
stress.py|T|Separate asynchronous fixture soak, standalone office references, Cargo invocation and dashboard.
test_audit.py|T|Protocol freshness, endpoints, dependency failure and killed brain recovery.
test_brain.py|T|Fixture and mixed Unicode cases, no semantic oracle.
test_providers.py|T|HTTP mocks, discovery, vault scope, authentication and shutdown.
test_realtime.py|T|Literal route, deduplication, cancellation, context and audio budgets.
test_stress.py|T|Transport failures, delayed requests and interrupted child startup.
test_validation.py|T|Scoped probes and device-name minimization.
test_vision.py|T|JPEG association and invalid schemas with mocked HTTP.
test_voice.py|T|VAD, buffer, cancellation, HTTP, permission and TTS doubles.
tests/bridge.rs|T|Real child lifecycle plus synthetic approval and frame cases.
tests/desktop.rs|T|Closed schema, lock, focus, expiry, changed target, virtual held state.
tests/offline.rs|T|Six demo cases and pause/deny/replay.
tests/realtime.rs|T|Reducer order, replacement, stale replies and emergency sweep.
tests/stress.rs|T|Accelerated bus, scripted tasks, stop boundaries and explicit recovery.
voice.py|R|31–149 audio sources and authorization, 151–236 STT, 237–369 segmentation, 370–end speech and diagnostics."""


def git(*args):
    return subprocess.check_output(["git", *args])


def inventory():
    tracked = git("ls-tree", "-r", "--name-only", BASE).decode().splitlines()
    sources = {
        p
        for p in tracked
        if not p.startswith(("docs/", "assets/"))
        and not p.endswith(".md")
        and p != "upstream"
    }
    table = [
        "# Frozen source coverage",
        "",
        f"Baseline {BASE}. Every tracked non-document source, fixture, build file and manifest is inventoried. R means runtime path inspection, W means Windows-only static review, B means build path review, T means test method and assertions sampled, M means metadata inspection. Paths are linked to the frozen revision. This is file and functional-path coverage, not an assertion of line-by-line review, branch coverage or proof of correctness.",
        "",
        "File | Lines | Scope | Inspected area and boundary",
        "---|---:|---|---",
    ]
    index = {}
    for row in rows.splitlines():
        path, kind, notes = row.split("|")
        sources.remove(path)
        data = git("show", BASE + ":" + path)
        lines = data.decode().splitlines()
        symbols = {}
        if path.endswith(".py"):
            for node in ast.walk(ast.parse(data)):
                if isinstance(
                    node, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)
                ):
                    symbols[node.lineno] = node.name
        if path.endswith(".rs"):
            for i, line in enumerate(lines, 1):
                match = re.search(r"\b(?:fn|enum|trait|struct) (\w+)", line)
                if match:
                    symbols[i] = match[1]
        index[path] = {
            "lines": len(lines),
            "sha256": hashlib.sha256(data).hexdigest(),
            "symbols": symbols,
        }
        table.append(
            f"[{path}](https://github.com/happydinosor/freefall-dev/blob/{BASE}/{path}) | {len(lines)} | {kind} | {notes}"
        )
    assert not sources, sources
    table += [
        "",
        f"{len(index)} entries. [Reproducible line index and source hashes](../audit/evidence/sources.json) use Python AST definitions and Rust declaration matches. Rebuild with python audit/coverage.py.",
        "",
        "Excluded from first-party source totals are Markdown, docs samples and reports, licensed Noto font assets and the upstream gitlink at 67d375713405aab12cea4bc5eadab121d822af71. Upstream provider transport, VAD and capture interfaces were consulted at their integration boundaries. Vendored and package-manager dependencies were not audited internally.",
        "",
        "Audit additions are separate. audit/display.py drives isolated X11, replay.py and workflow.txt reproduce the app run, timing.txt measures UI changes, probe.py supplies the loopback transport and soak, matrix.py and productivity.py exercise the adapter, worker.py counts requested spawns, results.py aggregates and coverage.py builds this index. tests/audit.rs replays captured proposals and times gate stages. The workflow adds that Rust test.",
    ]
    Path("docs/SOURCE_COVERAGE.md").write_text("\n".join(table) + "\n")
    Path("audit/evidence/sources.json").write_text(json.dumps(index, indent=2) + "\n")


if __name__ == "__main__":
    inventory()
