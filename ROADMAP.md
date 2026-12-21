# Roadmap · 0.1.0

Phase 2 delivers a local, single-window dry-run prototype. See [project state](docs/PROJECT_STATE.md) for gaps and [test instructions](docs/TESTING.md) for repeatable checks. Phase 3 requires explicit approval. Do not enable native input or recording at this gate.

## Original scope and remaining validation

### Roadmap and testing strategy

## Phase 1 · 0.0.2

Research and documentation only. Review the [reuse decision](docs/UPSTREAM_ANALYSIS.md) and [safety boundaries](docs/SECURITY.md) before authorizing implementation.

## Phase 2 · original plan

1. Pin the reviewed upstream commit in a separate dependency change. Verify notices, hashes and toolchain availability. From the upstream root run make test-windows and locked core tests. Record any incompatibilities before patching.
2. Connect the shared fake backends to a scripted in-memory v1 session. Replay a typed task from request through plan, decision and simulated result. Block sockets and real device construction in tests.
3. Add synthetic masked frames, scripted speech events and independent planner and decision fixtures. Exercise provider capability checks without keys. Implement the policy state machine before the UI.
4. Build a bilingual review panel over the simulation. Demonstrate a successful task, a rejected sensitive action and a mid-task interruption. Submit evidence in a separate PR and stop for review.

### Required offline evidence

| Scenario | Pass condition |
|---|---|
| เปิดไฟล์, Open file, mixed speech | Unicode survives round trip. Partial transcripts never trigger a task. Final input submits once. |
| Duplicate frame, changed tile, resize, target lost | Duplicate suppressed, meaningful change emitted, resize refreshed, lost target stops capture. |
| Five provider fixtures and distinct role IDs | Correct routing, no hosted fallback, invalid schema and timeout visibly halt progress. |
| Sensitive proposal, expired approval, malicious screen text | No real dispatch, no reused approval, denial remains final. |
| Manual input, double Escape, disconnect, delayed reply | Queue cleared, fake held inputs released, no resumed work or media. |
| Denied consent, lost indicator, synthetic secret | No unauthorized samples or egress. No secret appears in logs. |

Require zero real input, network requests and paid calls across the suite. Record counts and failures. Run make check-windows separately with the MSVC target when available. Cross-checking types does not exercise native behavior.

## Later gates

On an available Windows 11 machine, use the upstream fixture and tests/e2e_windows.rs under clients/windows. Verify DPI and multiple displays, protected fields, hooks, manual override, credential isolation, mic indicators, Thai rendering and transcription with consent. Measure cancellation latency and inspect key release on failure. Keep drive refused until upstream prerequisites and an explicit safety review are satisfied. Defer live providers, packaging, MCP and Obsidian to separately approved work.
