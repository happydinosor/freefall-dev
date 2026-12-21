# Working on Freefall Windows Agent

Read docs/PROJECT_STATE.md, docs/SECURITY.md and ROADMAP.md before work. Phase 4 permits consent-based screen review with simulated execution only. Phase 5 requires owner approval. Keep native input disabled. Cloud tests must use synthetic frames. Do not store credentials, observations, session tokens or screen data in settings.

- Use a topic branch and a reviewable pull request. Never push directly to main.
- Record local releases in VERSION and CHANGELOG.md. Update README.md and project state together. Keep upstream revisions and compatibility evidence in docs/UPSTREAM_ANALYSIS.md.
- Prefer pinned upstream components. Preserve copyright, permission notices, dependency locks, consent checks, privacy filters, mode restrictions and stop paths. Review safety changes separately.
- Use synthetic media, fake input, fake models and offline transports in Cloud. No paid API calls, personal captures, embedded secrets or real desktop control. Never treat cross-compilation or mocks as Windows hardware validation.
- Check relative documentation links, version consistency and git diff --check. Report exact checks, skipped tests and unresolved assumptions in the PR. Follow the roadmap's test matrix when code exists.

Initialize the pinned upstream submodule. Do not edit its checkout. Run the commands in docs/TESTING.md and keep the Windows workflow in sync. Never invoke the upstream live runner from the demo. Retain the exact action allowlist, generation checks, explicit sensitive confirmation and data-free history. Record changes to dependencies and bundled asset licenses.

Keep the Python service on authenticated loopback. Use fixtures and mock HTTP transports for cloud tests. Preserve the separate request and session generations. Never store credentials in files or include raw responses in telemetry.
