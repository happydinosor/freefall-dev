# Review gate · 0.6.4

**Simulation review only.** No production or physical qualification. Require all applicable checks on the same head before release. A missing result stays pending.

| Gate | Evidence and decision |
|---|---|
| Safety | Linux lock, schema, confirmation, replay, privacy, local-only and stop tests passed. No new native route or known unresolved critical or blocking high issue identified in this change. Prior [audit limitations](SECURITY_FINDINGS.md) remain. |
| Reliability | [Stress checks](STRESS_TEST_RESULTS.md) passed. Overflow is rejected or coalesced. Stale work cannot continue in exercised cases. More endurance and platform work remains. |
| Performance | [Tail and idle concerns](PERFORMANCE_REGRESSIONS.md) remain open. No laptop performance claims. |
| Windows | Require a successful [head workflow](https://github.com/happydinosor/freefall-dev/actions/workflows/windows.yml?query=branch%3Afeature%2Freliability), portable and installer smoke, repaired runtime, manifest, inventory and both hashes. See PR for immutable run evidence. Verify downloads separately. |
| Hardware | Pending [December checklist](WINDOWS_VALIDATION_CHECKLIST.md). Native control remains locked regardless of CI outcome. |

Block on any reachable native execution, missing consent, stale action, uncontrolled retry, failed cancellation, critical or release-blocking high finding, CI failure or package mismatch. Stop testing, preserve aggregate evidence and [roll back](ROLLBACK.md). Require explicit approval for further development.
