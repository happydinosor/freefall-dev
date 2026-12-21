# Offline architecture · 0.1.0

## Implemented path

The standalone Rust binary extends the pinned Windows library by composition. The submodule keeps upstream source and Cargo.lock untouched. Root Cargo.lock resolves our combined graph. Rust 2024 and eframe 0.31.1 use egui with Glow for a small native UI and X11 support for Linux checks. Noto Sans Thai provides embedded glyphs. Test complex shaping and accessibility separately.

The event loop owns one Session. Start assigns a generation. A timer advances at most one state per tick. Stop, denial, emergency interruption and terminal errors discard the pending enum, frame and transcript. An old generation cannot advance or approve a newer session. History holds only session, relative time and state.

- Voice constructs the upstream v1 InputTextAppend payload. Screen uses FakeCapture and compares synthetic JPEG bytes. Neither is interpreted as a command.
- Planning reads a fixed cases.tsv record. The fast decision route can stop or request review. It cannot widen the exact Rust allowlist. Only a Preview enum reaches the virtual desktop summary.
- Windows hook translation and the shared input arbiter process focused Escape events. The client checks DryRun mode. It never calls the native runner.
- Python tests replay the same cases through FakeProvider and FakeDecider. This keeps the package self-contained. There is no Python runtime, socket or live model in the executable. The tests check fixture compatibility, not model quality.

## Future design only

### Proposed Windows 11 architecture

This design is pending approval. [Source findings](UPSTREAM_ANALYSIS.md) identify existing behavior.

## Stack and boundaries

Use Rust for the Windows host and shared client so native input ownership stays in one process. Prototype a thin egui panel for typed events and a small dependency surface. Require a Thai shaping, keyboard navigation and Narrator trial before committing to the toolkit. Keep translated th-TH and en-US resources separate from protocol identifiers.

Keep the upstream Python brain as a supervised local process to reuse model adapters, task state, speech modules and policy. Use the existing v1 transport behind an interface that also accepts in-memory transcripts. Verify session authentication before using real data. The UI submits intents and displays events. Only the guarded client may call device adapters.

## One task

1. Show mode, target, destinations and independent screen and mic switches. Default both off. Start with typed input or explicit push-to-talk.
2. Bind a selected window to its verified process. Apply upstream privacy filtering before comparing tiles in memory. Send the initial permitted frame, then relevant changes. Force refresh on resize, scope change or stale observations. Preserve frame sequence and accessibility references. Never infer target validity from matching pixels.
3. For voice, evaluate WASAPI capture converted to the v1 audio format. Stream chunks to an approved transcription backend. Display partial text but submit only finalized utterances. Test Thai, English and mixed speech independently. Clear buffers on cancellation.
4. Route the goal and permitted context to the planner. Use a separately configured fast model for bounded decisions such as completion or replanning. Validate typed responses and stop on malformed or unavailable decisions. Neither model authorizes actions.
5. Show the proposed step, progress, waiting reason and errors. In dry-run, display a simulation and skip all side effects. Future execution requires the [security checks](SECURITY.md) before each action. Observe the result before advancing. Never retry an uncertain side effect automatically.

## Provider and extension contracts

Store separate provider, model ID, capability requirements and credential reference for each role. Evaluate OpenAI, Anthropic, Gemini, OpenRouter and local Ollama through upstream adapters. Check vision, structured decisions and streaming speech independently. A text model may lack vision or audio. Reject unsupported pairings visibly and never silently switch local traffic to hosted services.

Later, route MCP tools and an Obsidian vault adapter through the same policy and preview. Start with scoped read-only access. Treat returned content as untrusted and keep all extensions disabled until reviewed.
