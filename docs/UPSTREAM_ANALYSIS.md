# Upstream review

## Evidence and scope

Inspected [walidboulanouar/freefall at 67d375713405aab12cea4bc5eadab121d822af71](https://github.com/walidboulanouar/freefall/tree/67d375713405aab12cea4bc5eadab121d822af71) by reading source and documentation. Paths below refer to that snapshot. Both pyproject.toml and clients/Cargo.toml declare upstream **0.3.0**. This is a manifest version, independent of our VERSION. No release binaries or runtime behavior were verified.

[MIT license](UPSTREAM_LICENSE.txt) — Copyright (c) 2026 Freefall contributors. The original notice is reproduced verbatim. Retain the copyright and permission text with copies or substantial portions, including distributions. Preserve file notices and review third-party licenses separately before bundling. No upstream implementation was imported.

## What the snapshot contains

| Evidence | Finding | Reuse decision |
|---|---|---|
| README.md, src/freefall/server/session.py, providers/, decide/ under src/freefall | Python planning service with separate decision backends, provider adapters and fakes. config.py includes a local Ollama endpoint. | Keep the Python service. Validate model capabilities by role. The Rust clients/brain workspace contains gate, lines and pycompat crates, insufficient evidence of a full service replacement. |
| protocol/README.md and protocol/freefall-protocol.v1.json | One loopback WebSocket per session at ws://127.0.0.1:8765/v1/session. JSON envelopes plus binary media with a 13-byte header. | Reuse v1 schema, examples and clients/protocol. Avoid a parallel command format. |
| clients/core/src/{backend,fakes,session,privacy,consent,safety}.rs | Shared Rust session, fake devices, capture planning and user interruption logic. | Exercise these before adding UI. Retain src/freefall/safety gates on the service side too. |
| clients/windows/src/win/{capture,ax,input}.rs, hooks.rs in clients/windows/src | Windows Graphics Capture, UI Automation, tagged SendInput and keyboard/mouse hooks. | Retain native backends and process checks. Isolate them from mock builds. |
| clients/core/src/session.rs and protocol schema | Frame path sends JPEG with changed_rect unset. Accessibility tables can signal unchanged. Audio input is defined as PCM16 mono at 24 kHz. | Measure pixel changes separately. A wire format alone does not establish Windows streaming transcription or Thai accuracy. |

## Build dependencies

Python ≥3.11 with exact pins including httpx 0.29.0, MCP 1.30.0 and Windows-only pywin32 312. Check scripts/brain-lock-windows.txt before packaging. Rust edition 2024, declared minimum 1.85, windows crate 0.62.2 and clients/Cargo.lock. Makefile and CI specify Rust 1.98.1. Verify availability and locked builds before adoption. The Windows packaging directory includes WiX MSI scripts. Defer distribution and signing.

## Windows preview limits

The Windows README describes a terminal client. Dry-run defaults to full-screen capture unless private scope is selected. Private binding uses PID and creation time, rejects ambiguous WindowsTerminal and ApplicationFrameHost targets and stays on the selected monitor. Moving the target between monitors requires restarting the session. Background actions require private scope.

The runner explicitly refuses drive pending consent UI and real Windows validation (clients/core/src/runner.rs). Double Escape can miss input targeting elevated windows. Takeover applies during command execution or held input and excludes guide and background modes. The protocol README also marks Windows drawing pending. Do not infer Mac feature parity from the top-level README.

## Maintenance choice

Extend the Rust workspace through a small UI adapter. This keeps privacy, coordinate handling, held-key cleanup and protocol changes on one path. Costs include tracking internal Rust APIs and packaging Python alongside Rust. A separate native client could evolve its UI independently but would need its own session, binding and safety regression coverage if it bypassed the core. Reconsider a separate shell over a narrow Rust bridge only if the core cannot expose cancellable events without extensive patches.

For each refresh, record the new SHA, compare license, lockfiles, protocol and safety diffs, then replay the same fixtures before accepting it. Keep local patches small and separately reviewable.

## Phase 3 adoption

The 0.2.0 client keeps the original gitlink. It now uses upstream Python OpenAICompatibleProvider, AnthropicProvider, GeminiProvider, FakeProvider and Message alongside the existing Rust Windows library. The text-only service reuses a v1 subset with private extensions. See [architecture](ARCHITECTURE.md). The initial assessment above records the Phase 1 baseline.

## Phase 4 reuse

The gitlink remains at 67d375713405aab12cea4bc5eadab121d822af71. Our project version now coincides with the inspected upstream manifest version. Releases remain independent. src/native.rs uses WinCapture, window probes and the shared CapturePlan without installing input hooks. The stricter single-window guard is documented in [Screen capture](SCREEN_CAPTURE.md).

## Voice · 0.4.0

The upstream pin and MIT notice are unchanged. Reuse freefall.audio.vad.EnergyVAD and rms_dbfs. The client owns device selection, session cancellation and consent to avoid starting the upstream live runner.

## Desktop · 0.5.0

Reused PlannedEvent, InputArbiter, the tagged hook monitor, WinInput, TargetBinding, probe helpers and UIA roles from the same pin. A separate bounded reader avoids action patterns and value access. The upstream live runner is never started.

## Real-time agent · 0.6.0

The real-time reducer wraps the existing pinned core, audio VAD, provider adapters, safety monitor and WinInput refusal path. No upstream source, licensing or dependency version changed.
