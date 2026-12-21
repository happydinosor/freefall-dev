# Working on Freefall Windows Agent

Read docs/PROJECT_STATE.md, docs/SECURITY.md and ROADMAP.md before work. Stop after Phase 1 until the owner approves Phase 2.

- Use a topic branch and a reviewable pull request. Never push directly to main.
- Record local releases in VERSION and CHANGELOG.md. Update README.md and project state together. Keep upstream revisions and compatibility evidence in docs/UPSTREAM_ANALYSIS.md.
- Prefer pinned upstream components. Preserve copyright, permission notices, dependency locks, consent checks, privacy filters, mode restrictions and stop paths. Review safety changes separately.
- Use synthetic media, fake input, fake models and offline transports in Cloud. No paid API calls, personal captures, embedded secrets or real desktop control. Never treat cross-compilation or mocks as Windows hardware validation.
- Check relative documentation links, version consistency and git diff --check. Report exact checks, skipped tests and unresolved assumptions in the PR. Follow the roadmap's test matrix when code exists.
