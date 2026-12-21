# Freefall Windows Agent · 0.1.0

A Windows 11 oriented **offline simulation** of a personal desktop assistant. Pick a task, watch each step and decide whether to allow a sensitive preview. No API key, microphone, screen access or actual desktop control is required.

[Windows download and build](docs/WINDOWS_SETUP.md) · [User guide](docs/USER_GUIDE.md) · [Testing](docs/TESTING.md)

## Try the safety boundary

Select **Send sample draft** and press **Start**. At the prompt, deny the request or confirm the simulated delivery to the demo inbox. No mail is sent. Try **Reject elevation** to see a request that confirmation cannot authorize.

The English and Thai interface includes light and dark themes, model profiles, synthetic screen and voice controls, a task timeline and a debug console. Latency, usage and costs are examples. Profiles do not contact providers. All settings reset on exit.

## Development

Clone with submodules, install stable Rust and run `cargo run --locked`. Initial dependency download requires connectivity. Subsequent runs can use `cargo run --locked --offline`. Python is only needed for the upstream fixture tests.

[Architecture](docs/ARCHITECTURE.md) · [Security](docs/SECURITY.md) · [Upstream review](docs/UPSTREAM_ANALYSIS.md) · [Project state](docs/PROJECT_STATE.md) · [Roadmap](ROADMAP.md) · [Changelog](CHANGELOG.md) · [Contributor instructions](AGENTS.md)

Freefall is [MIT licensed](docs/UPSTREAM_LICENSE.txt), Copyright (c) 2026 Freefall contributors. The bundled Noto Sans Thai font carries its [original notices](assets/NOTO-LICENSE.txt). Our [version](VERSION) is independent of upstream.

## Prototype screenshots

Captured on an isolated Linux display. [English confirmation](docs/review.png) · [Thai light theme](docs/thai.png)

![Offline overview](docs/overview.png)
