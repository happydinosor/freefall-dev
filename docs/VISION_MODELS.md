# Vision and observations

AI profiles now has a third independent role. The Vision service receives one reviewed JPEG and a fixed layout description prompt. Decision and Planner receive your instruction plus the derived layout, which can contain visible text. They do not receive the image bytes. All three roles may be different providers. Check each endpoint before approving.

Use Fixture for all roles to try the interface without inference. Its layout and plan are scripted. Fixture does not analyze pixels. For a real model, use [provider setup](PROVIDERS.md), choose a model with image input and test discovery. The client reads input modality metadata where available. Text-only listings block images. If metadata is missing, verify image support independently and check the capability box. The assertion resets on restart or model changes.

The Python bridge constructs upstream Frame objects. OpenAI-compatible services use the image content path, Anthropic uses image blocks and Gemini uses inline image data. Support varies by endpoint and model. Model listings alone do not prove image inference works.

The vision response must contain a printable summary and up to 12 short element descriptions. The client labels it untrusted and associates it with the reviewed frame. The planner streams up to four newline-delimited compact action objects. Only complete validated plans reach the simulator. Every step uses the same immutable observation, rechecks session state and receives a separate safety decision. A draft always requires a fresh click. A new frame, expiration or cancellation invalidates pending work.

## Voice · 0.4.0

A reviewed voice draft uses the same AI task entry as typed text. No microphone audio goes to Vision. Approve a fresh image separately.

## Desktop · 0.5.0

When a reviewed frame has a vision summary, [UIA](WINDOWS_UI_AUTOMATION.md) can show local semantic rows beside it. No accessibility text is transmitted. The simulation always verifies against fresh synthetic state.

## Real-time agent · 0.6.0

One approved image is one vision stage. A full image route requires the three-stage allowance. The reducer keeps frame identifiers and uses synthetic state for action verification.
