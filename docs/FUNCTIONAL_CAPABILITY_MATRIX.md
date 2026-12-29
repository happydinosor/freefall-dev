# Functional capability matrix

## Phase 14 delta · synthetic evidence

| Capability | Current classification |
|---|---|
| Typed editor, sheet and file operations | Simulation-only. [Application evidence](PHASE14_TEST_RESULTS.md) |
| Real transport and one-turn replanning | Verified working against controlled SSE, live providers pending |
| Objective checks and clarification | Partially implemented. Bounded grammar, fixed safe question, no arbitrary content generation |
| Reviewed and one-shot voice final | Verified working on synthetic tone. Physical speech pending |
| Eco, Balanced, Performance and Custom | Verified working across Linux restarts |
| Markdown and JSON saves | Synthetic pass in PR #15 follow-up |
| Native control and proprietary parity | Locked or unverified |

The following rows describe the frozen Phase 13 baseline.

Classification is per operation. Verified working means observed within the named boundary. No row implies physical Windows validation. [Desktop evidence](HANDS_ON_TESTING.md) · [Paths](RUNTIME_CALL_PATHS.md) · [Adapter cases](PLANNER_INTEGRATION_AUDIT.md) · [Tests](TEST_QUALITY_AUDIT.md).

| Capability | Classification | Evidence and limit |
|---|---|---|
| Linux GUI, wizard, language, light/dark, navigation | Verified working | Replayed all 13 pages in Xvfb. No high DPI validation. |
| Windows ZIP, installer, Unicode extraction, reinstall, interpreter repair | Hardware verification pending | Build checks exercise command-line smoke on runner. No laptop install. |
| Local process startup, auth, ping, teardown, replacement | Verified working | Link, actual children, reconnect matrix and UI restart. |
| AI role slots and non-secret persistence | Verified working | Two synthetic IDs survived restart. No arbitrary named preset library. |
| Models page as routing control | UI-only | Affects demo estimates. AI profiles control actual routing. |
| OpenAI-compatible incremental transport | Verified working | Real HTTP/SSE on loopback through Custom and LM Studio configurations. |
| OpenAI, Anthropic, Gemini, OpenRouter, Ollama, LM Studio, custom server compatibility | Live provider verification pending | Mock adapters and discovery only. No real inference or billing. |
| Model capability discovery | Partially implemented | Provider metadata, manual IDs and user vision declaration. No universal capability proof. |
| Provider switching and fallback | Partially implemented | Explicit role selection. No seamless failover demonstration. |
| Local-only, endpoint validation, budget refusal | Verified working | Controlled invalid URLs and exhausted budget. No packet-level global privacy proof. |
| Cost and token dashboard | Partially implemented | Provider data or unknown, configured estimates and SQLite totals. No invoice validation. |
| Vault storage | Hardware verification pending | Endpoint-bound mock tests. Readiness check only detects API availability. |
| Tone and transcript sample | Fixture-only | Fixed language strings. Cannot score recognition. |
| WAV parsing, VAD, incremental scheduling | Verified working | Synthetic WAV/PCM and tone events. No acoustic accuracy evidence. |
| WASAPI and hot unplug | Hardware verification pending | Mocks and Windows code path only. |
| Local HTTP and cloud transcription | Live provider verification pending | Segment uploads, mock response controls. |
| Bundled faster-whisper execution | Broken | UI option without required distribution dependencies. Static dependency evidence, no Windows import experiment. |
| Persistent local recognizer and native audio streaming | Missing | New process on final decode, chunk-based HTTP. |
| Thai/English address and correction | Partially implemented | Literal rules and invalidation. No semantic correction of a pending objective. |
| Automatic final speech to provider plan | Disconnected | Human Review and Send required. No automatic execution from partials. |
| Speculative model planning | Simulation-only | Tentative Preview hints, no early provider plan. |
| TTS, interruption and echo protection | Hardware verification pending | Mock purge and input exclusion. Installed voices and audio loop unknown. |
| Synthetic screen, mask, preview, pause and erase | Verified working | Masked quarter-width/height region in screenshot. Worker tests cover duplicates and expiry. |
| WGC, monitors, window exclusions, DPI | Hardware verification pending | Native guards inspected. No desktop capture on real devices. |
| Image transport and frame association | Verified working | JPEG sent to local mock and frame matched. GUI one-shot fixture approval. |
| Screen understanding | Live provider verification pending | Canned fixture description and programmed vision response. |
| Read-only UIA | Hardware verification pending | Observe-only UI, one-time consent, no masked inspection. |
| UIA tree to grounded planner targets | Disconnected | ID signal only, simulated target used. |
| Provider decision | Partially implemented | Binary allow/deny and optional exact literal shortcut. |
| Action language | Partially implemented | Four literals in one to four lines. No user parameters. |
| Virtual tasks and desktop effects | Simulation-only | Fixed editor, greeting, Documents, sample draft. |
| Spreadsheet, rename, note management and arbitrary text editing | Missing | Reference office tests do not extend planner grammar. |
| Verification after each action | Simulation-only | Fresh virtual state and scripted goal predicates. No OS observation. |
| Continuous dynamic replanning | Missing | Queue advancement and scripted recovery only. |
| Event priorities, stale IDs, cancellation and action confirmation | Verified working | Synthetic regression tests, captured plan replay, GUI denial. |
| Supervised, autonomous and actual native control | Missing | Intentionally locked. Dormant adapters are unreachable. |
| Global emergency hotkeys and physical takeover | Hardware verification pending | Hook installation and reliability untested. |
| In-app emergency and ordinary demo pause/resume | Verified working | UI and reducer tests. No guarantee for remote work already sent. |
| Real-time agent scenario panel | Simulation-only | Selects local scripts. |
| History, progress and debug | Partially implemented | Usable, but draft state and previous stream can conflict. |
| Eco across restart | Broken | Restores screen settings but reports Custom on relaunch. |
| Performance telemetry | Partially implemented | Queue and stage timing exist. Hardware load comes from last diagnostic sample. |
| Hardware Validation Center | Partially implemented | Guided review and two automated checks. Manual attestations are not measurements. |
| Redacted export | Partially implemented | Diagnostics file observed, validation preview and safe serialization tested. Dual file save not exercised. |
| Overlay, annotation, teaching, native multimodal streaming, persistent memory, Obsidian and MCP | Missing | Future scope only. |
| Competitive parity | Missing | No independently comparable trial. |
