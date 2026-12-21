# Architecture · 0.2.0

## Two independent task paths

Overview retains the original Rust scripted session, fake JPEG and synthetic transcript. AI task uses a supervised Python service. Both paths terminate at the same typed Preview enum and in-memory desktop summary. No real device backend is constructed.

Rust 2024 and eframe 0.31.1 host the UI. src/link.rs owns the child and authenticated WebSocket on a worker thread. serde_json and tungstenite are now direct dependencies at the existing lockfile versions. Rust waits up to six seconds for a startup token. Heartbeats run every two seconds with a nine-second deadline. Reconnection starts a fresh child after five seconds and never replays work. Port binding prevents duplicate listeners. Shutdown requests a graceful exit before a bounded kill fallback.

## Protocol and model boundary

The client uses the upstream /v1/session path and input.text.append envelope with string request IDs. A paired simulation.configure frame carries role profiles and limits. Settings, heartbeat, stage, delta, metrics, errors, cancellation, shutdown and preview events are local extensions. The full upstream live server is deliberately excluded to avoid exposing real tool and capture capabilities.

brain.py loads pinned upstream adapters and Message types. Python 3.12 uses the pinned httpx, websockets and Windows pywin32 subset. Both roles use streamed provider calls. The decision must return an exact allow or deny object. Only allow reaches planning. Each planner chunk must remain a prefix of one permitted compact JSON object. No dispatch occurs until the stream ends and validation succeeds. The Rust client independently checks generation, state, command, dry-run and confirmation.

## Data and limitations

See [privacy](PRIVACY.md), [billing](MODEL_CONFIGURATION.md) and [security](SECURITY.md). The current contract is a single proposal per instruction. Fixture responses exercise transport and policy without reasoning about intent. The dashboard uses Noto Sans Thai. Rendering and accessibility on Windows remain manual checks.
