# Release history

Repository snapshots and CI builds are tracked independently of upstream. No physical Windows results are recorded. The last row is a candidate.

| Version | Source | Change | Evidence | Prior version |
|---|---|---|---|---|
| 0.0.1 | 40b1e40 | README initialization | Repository inspection only | None |
| 0.0.2 | f06975b, PR #2 | Design and license review | Documentation checks only | 0.0.1 |
| 0.1.0 | 7b1fdc6, PR #3 | Offline prototype | [Windows passed](https://github.com/happydinosor/freefall-dev/actions/runs/50777213196) | 0.0.2, no executable |
| 0.2.0 | 24cd152, PR #4 | Text brain and profiles | [Windows passed](https://github.com/happydinosor/freefall-dev/actions/runs/50782703599) | 0.1.0 |
| 0.3.0 | 3aaada3, PR #5 | Screen review and simulated plans | [Windows passed](https://github.com/happydinosor/freefall-dev/actions/runs/50797315439) | 0.2.0 |

For each version append the source commit, changes, workflow, regression results, compatibility impact, prior build and physical case status. Match artifacts to their commit. GitHub artifacts expire. Keep verified copies locally. See [rollback](ROLLBACK.md).
