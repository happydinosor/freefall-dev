# Freefall Windows Agent

Personal Windows 11 desktop assistant · [0.0.2](VERSION) · Phase 1 research

The goal is to let a user describe a task in Thai or English, review the proposed steps and stay in control of any desktop actions. This repository contains design documents only. There is no application to install or run.

**Recommendation for review** — extend the [Freefall](https://github.com/walidboulanouar/freefall) Windows preview with a thin desktop interface. Keep its local planning service and guarded Rust client. Start with simulated tasks in dry-run mode.

- [Upstream findings and licensing](docs/UPSTREAM_ANALYSIS.md) explain what can be reused and where the preview stops.
- [Architecture](docs/ARCHITECTURE.md) follows a task from capture to review.
- [Security](docs/SECURITY.md) defines consent, interruption and data boundaries.
- [Roadmap and test plan](ROADMAP.md) define the next approval gate.
- [Project state](docs/PROJECT_STATE.md), [change history](CHANGELOG.md) and [contributor instructions](AGENTS.md) track development in Codex Cloud.

Upstream versions are recorded separately. See the [original MIT notice](docs/UPSTREAM_LICENSE.txt).
