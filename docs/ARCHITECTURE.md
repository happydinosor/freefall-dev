# Architecture · 0.6.2

See [packaging](PACKAGING.md) for the private Windows runtime, application lock and portable data. The loopback protocol and schema 2 remain compatible.
## Screen path

The UI owns the source, review image and consent state. A request-driven Rust worker owns WinCapture. Bounded channels carry capture requests and filtered JPEG results. The preview decodes exactly those bytes. Only an explicit approval adds a base64 JPEG to the authenticated simulation configuration frame. WebSocket input is bounded to two million bytes. The upstream Frame goes to Vision only. Observation text is treated as untrusted context.

The new direct dependencies are image for JPEG processing, base64 for transport, serde and tempfile for atomic settings, and the same Windows bindings as upstream for desktop and DPI checks. The screen path needs no extra Python packages. See [processing limits](PERFORMANCE.md).

## Task paths

Overview retains the original Rust scripted session, fake JPEG and synthetic transcript. AI task uses a supervised Python service. Both paths terminate at the same typed Preview enum and in-memory desktop summary. No native desktop execution backend is selected. Capture and voice have separate consent paths.

Rust 2024 and eframe 0.31.1 host the UI. src/link.rs owns the child and authenticated WebSocket on a worker thread. serde_json and tungstenite are now direct dependencies at the existing lockfile versions. Rust waits up to ten seconds for a startup token. Heartbeats run every two seconds with a nine-second deadline. Reconnection starts a fresh child after five seconds and never replays work. After three starts without a heartbeat the supervisor waits for manual retry. Port binding prevents duplicate listeners. Shutdown requests a graceful exit before a bounded kill fallback.

## Protocol and model boundary

The client uses the upstream /v1/session path and input.text.append envelope with string request IDs. A paired simulation.configure frame carries role profiles and limits. Settings, heartbeat, stage, delta, metrics, errors, cancellation, shutdown and preview events are local extensions. The full upstream live server is deliberately excluded to avoid exposing real tool and capture capabilities.

brain.py loads pinned upstream adapters and Message types. Python 3.12 uses the pinned httpx, websockets and Windows pywin32 subset. Both roles use streamed provider calls. The decision must return an exact allow or deny object. Only allow reaches planning. Each planner chunk must remain a prefix of one permitted compact JSON object. No dispatch occurs until the stream ends and validation succeeds. The Rust client independently checks generation, state, command, dry-run and confirmation.

## Data and limitations

See [privacy](PRIVACY.md), [billing](MODEL_CONFIGURATION.md) and [security](SECURITY.md). Plans contain one to four constrained proposals. Rust validates the complete batch before starting and gates each typed step independently. Fixture responses exercise transport and policy without reasoning about intent. The dashboard uses Noto Sans Thai. Rendering and accessibility on Windows remain manual checks.

## Voice · 0.4.0

Voice uses an independent generation on the authenticated socket. The Python input callback timestamps PCM with a monotonic clock inside one capture session. The bridge wraps level, speech, partial and final events in voice request IDs and wall times. Each speech onset advances the segment and invalidates pending work. Task IDs and timestamps bind observations and proposals to a separate request, with frame IDs for vision. The Rust gate owns execution. No continuous action loop runs.

The upstream energy detector is reused. Windows sounddevice 0.5.2 provides a WASAPI callback and psutil 7.0.0 provides aggregate resource data. Existing pywin32 supplies SAPI and WMI. Optional faster-whisper stays outside the base install.

## Desktop · 0.5.0

Session wraps AI proposals and original demo intents with the [typed engine](DESKTOP_AUTOMATION.md). Each step binds its own synthetic observation. Windows adapters reuse windows 0.62.2 with COM, Accessibility, keyboard, window management and SystemInformation bindings. No new runtime package or upstream change.

## Real-time agent · 0.6.0

The Rust UI drains bounded Python bridge events and advances a single session reducer on a monotonic clock. Existing screen and audio workers retain raw media ownership. See [event protocol](EVENT_PROTOCOL.md) and [context](WORKING_CONTEXT.md). No dependency or upstream pin changed.
