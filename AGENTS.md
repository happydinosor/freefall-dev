# Working on Freefall Windows Agent

Read docs/PROJECT_STATE.md, docs/SECURITY.md and ROADMAP.md before work. Phase 12 prepares supervised hardware validation of bounded, event-driven simulation and explicitly consented observation. Keep WindowsExecutor locked. No live permit, native input tests or continuous real actions. Physical validation and separate owner approval are required before unlocking. Future phases, packaging optimization, memory and integrations require separate approval. Use synthetic audio for CI. Never log transcripts or auto-download models. Keep native input disabled. Cloud tests must use synthetic frames. Do not store credentials, observations, session tokens or screen data in settings.

- Use a topic branch and a reviewable pull request. Never push directly to main.
- Record local releases in VERSION and CHANGELOG.md. Update README.md and project state together. Keep upstream revisions and compatibility evidence in docs/UPSTREAM_ANALYSIS.md.
- Prefer pinned upstream components. Preserve copyright, permission notices, dependency locks, consent checks, privacy filters, mode restrictions and stop paths. Review safety changes separately.
- Use synthetic media, fake input, fake models and offline transports in Cloud. No paid API calls, personal captures, embedded secrets or real desktop control. Never treat cross-compilation or mocks as Windows hardware validation.
- Check relative documentation links, version consistency and git diff --check. Report exact checks, skipped tests and unresolved assumptions in the PR. Follow the roadmap's test matrix when code exists.

Initialize the pinned upstream submodule. Do not edit its checkout. Run the commands in docs/TESTING.md and keep the Windows workflow in sync. Never invoke the upstream live runner from the demo. Retain the exact action allowlist, generation checks, explicit sensitive confirmation and data-free history. Record changes to dependencies and bundled asset licenses.

Keep the Python service on authenticated loopback. Use fixtures and mock HTTP transports for cloud tests. Preserve the separate request and session generations. Never store credentials in files or include raw responses in telemetry.

## Cloud-first development policy

The Windows 11 laptop is unavailable until December 28, 2026. Use Codex Cloud, Windows CI, isolated virtual displays, synthetic fixtures and mocked hardware. The date is a review milestone. It grants no permissions and clears no validation gates.

1. Preserve previously working functionality and cover it with regression tests.
2. Keep hardware-dependent features behind explicit, default-off feature flags. Document the flag, disabled behavior and rollback. Consent remains a separate requirement.
3. Keep real desktop automation disabled until physical Windows validation is complete and the owner explicitly authorizes it.
4. Maintain a fully functional offline simulation path without credentials, hardware or provider access.
5. Run Windows CI and the regression suites for every version. Link evidence for the exact commit and record failures, skips and unrun checks.
6. Record implementation and actual verification separately.
7. Compilation, virtual displays, CI and mocks never establish physical hardware compatibility.
8. Preserve backward compatibility and document tested migration and rollback paths. Mark untested recovery steps clearly.
9. Never automatically enable or resume screen capture, microphone capture or cloud transmission.
10. Never call paid APIs in automated tests.
11. Keep credentials and personal information out of logs, screenshots, artifacts and the repository. Use sanitized evidence only.

For each relevant change, update [pending hardware cases](docs/HARDWARE_VALIDATION_PENDING.md), [known issues](docs/KNOWN_ISSUES.md), [test matrix](docs/TEST_MATRIX.md), [release history](docs/RELEASE_HISTORY.md), [rollback](docs/ROLLBACK.md) and the [Windows checklist](docs/WINDOWS_VALIDATION_CHECKLIST.md) in the same PR. Use stable case IDs. Add cases before introducing a hardware dependency. Record implementation, cloud and CI results, remaining physical tests, exact steps, expected outcomes, risks and recovery. Retain historical results and invalidate affected passes after relevant changes.

Run test_audit with the full Python suite. Keep the Windows wheel hashes and dependency inventory synchronized. Review open findings in docs/SECURITY_FINDINGS.md before touching trust boundaries.

Never merge a PR or start the next phase without explicit owner approval.

Run cargo test --locked --offline --test desktop with every release. Keep the native executor refusal invariant, one-use confirmations and independent observation checks. No real hook registration, UIA access or input injection in automated tests.

Preserve session and request isolation, bounded channels and per-step verification. Run cargo test --locked --offline --test realtime, python -m unittest -v test_realtime and cargo run --locked --offline --example event_bench. Label bus timings separately from end-to-end hardware latency. Never put raw content on the timeline.

For packaged builds keep the runtime and compiler digests pinned, test the installed executable from a separate directory with system Python absent from PATH, and verify archive files and checksums before upload. Never bundle local data, settings, credentials, development environments or AI weights. Check H19 on packaging changes.

Run the synthetic benchmarks in docs/BENCHMARK_RESULTS.md separately from regressions. Preserve the single audio producer, masked cache bound, direct-route decision check, independent approval and event limits. Performance profiles may not authorize input, increase a spending limit or change providers. Retain both packaging formats and H20 validation.

Keep validation procedures opt-in. Only authenticated runtime responses can pass automatically. Never infer working hardware from enumeration. Reports use fixed instructions and allowlisted evidence. Run test_validation and the full Phase 11 stress matrix, retain installation repair tests and record H22. Preserve both language variants and stop before further development without approval.

## Project memory handoff

Read `memory/project.json` for a compact project status and then the linked local source documents as needed. For substantial work, update this manifest in the same reviewable PR with the actual version, milestone, status, evidence, pending tests and next approved step. The manifest describes the intended state on main; verify merged main before relying on it. Do not include secrets, private media, logs, official documents or personal data. Keep all existing approval and testing gates. No runtime integration or cross-repository write credential is introduced.

If a private Second Brain checkout is explicitly authorized and available through the environment variable `SECOND_BRAIN_VAULT`, read its `AGENTS.md` and `INDEX.md`, then only the Freefall status and relevant evidence. Do not disclose its location or contents in this public repository. If unavailable, use local evidence and report the limitation.
