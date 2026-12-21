# Freefall Windows Agent · 0.2.0

A bilingual Rust desktop client with a local Python brain. A decision model reviews your instruction, a planner streams a structured proposal and the client simulates one allowlisted change. **Only the desktop is simulated when you select real models. Hosted requests may transmit your text and incur fees.**

[Windows setup and download](docs/WINDOWS_SETUP.md) · [User guide](docs/USER_GUIDE.md) · [Troubleshooting](docs/TROUBLESHOOTING.md)

## First run

Install Python 3.12 and run setup.cmd from the extracted package. Start freefall-demo.exe. Keep Local only enabled and both AI profiles on Fixture. On AI task, enter a Thai or English instruction, select Draft and send. Confirm or deny the preview. No credentials are needed for fixtures. Overview still runs the six original demos even without Python.

![Fixture awaiting local review](docs/ai-task.png)

[Thai light theme](docs/ai-thai.png) · [Providers](docs/PROVIDERS.md) · [Model configuration](docs/MODEL_CONFIGURATION.md) · [Privacy](docs/PRIVACY.md)

## Development

Clone with submodules. Use stable Rust, install requirements.txt in a Python 3.12 virtual environment and run cargo run --locked from the project root. See [tests](docs/TESTING.md), [architecture](docs/ARCHITECTURE.md), [security](docs/SECURITY.md), [project state](docs/PROJECT_STATE.md), [roadmap](ROADMAP.md), [changelog](CHANGELOG.md) and [contributor instructions](AGENTS.md).

[Freefall](docs/UPSTREAM_ANALYSIS.md) is [MIT licensed](docs/UPSTREAM_LICENSE.txt), Copyright (c) 2026 Freefall contributors. See [Noto Sans Thai notices](assets/NOTO-LICENSE.txt). Our [version](VERSION) is independent of upstream.
