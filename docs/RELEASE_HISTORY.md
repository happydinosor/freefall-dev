# Release history

## Phase 14 · development

No new release tag. Candidate c37f9f25 is unchanged. Internal 0.6.5.1 uses 0.6.6-dev.1 for Cargo and packaging. Match PR checks and manifests with the review commit. [Evidence](PHASE14_TEST_RESULTS.md) · [Rollback](ROLLBACK.md)

Repository snapshots and CI builds are tracked independently of upstream. No physical Windows results are recorded. The last row is a candidate.

| Version | Source | Change | Evidence | Prior version |
|---|---|---|---|---|
| 0.0.1 | 40b1e40 | README initialization | Repository inspection only | None |
| 0.0.2 | f06975b, PR #2 | Design and license review | Documentation checks only | 0.0.1 |
| 0.1.0 | 7b1fdc6, PR #3 | Offline prototype | [Windows passed](https://github.com/happydinosor/freefall-dev/actions/runs/50777213196) | 0.0.2, no executable |
| 0.2.0 | 24cd152, PR #4 | Text brain and profiles | [Windows passed](https://github.com/happydinosor/freefall-dev/actions/runs/50782703599) | 0.1.0 |
| 0.3.0 | 3aaada3, PR #5 | Screen review and simulated plans | [Windows passed](https://github.com/happydinosor/freefall-dev/actions/runs/50797315439) | 0.2.0 |

For each version append the source commit, changes, workflow, regression results, compatibility impact, prior build and physical case status. Match artifacts to their commit. GitHub artifacts expire. Keep verified copies locally. See [rollback](ROLLBACK.md).

## Voice · 0.4.0

0.3.0 integration at 7b13fba passed [updated PR #5 CI](https://github.com/happydinosor/freefall-dev/actions/runs/50832892411), merged as 6e79aee. The 0.4.0 candidate adds reviewed voice input. Check the [feature branch workflow](https://github.com/happydinosor/freefall-dev/actions/workflows/windows.yml?query=branch%3Afeature%2Fvoice) for the exact reviewed SHA before download. Roll back to 0.3.0.

## Desktop · 0.5.0

0.4.0 at 07c83ce passed [Windows CI](https://github.com/happydinosor/freefall-dev/actions/runs/50836442669) and merged at e895a1b. The 0.5.0 candidate adds virtual verification and locked native adapters. Check the exact head in the [Windows workflow](https://github.com/happydinosor/freefall-dev/actions/workflows/windows.yml?query=branch%3Afeature%2Fdesktop). Rollback target is 0.4.0.

## Real-time agent · 0.6.0

0.5.0 at f2300ac passed [Windows CI](https://github.com/happydinosor/freefall-dev/actions/runs/50919224100) and merged as 17655ee. Version 0.6.0 adds the simulated agent loop. See the [head workflow](https://github.com/happydinosor/freefall-dev/actions/workflows/windows.yml?query=branch%3Afeature%2Frealtime) for the matching artifact. Roll back to 0.5.0.

## Audit · 0.6.1

[PR #9](https://github.com/happydinosor/freefall-dev/pull/9) passed [Windows CI](https://github.com/happydinosor/freefall-dev/actions/runs/51229144269) at 3798eac and merged at 3de4817. The 0.6.1 review candidate changes trust boundaries and packaging inputs. Match the [Windows run](https://github.com/happydinosor/freefall-dev/actions/workflows/windows.yml?query=branch%3Aaudit%2Fsecurity-reliability) and artifact digest to the reviewed head. Schema 2 remains compatible.

## Portable preview · 0.6.2

[PR #10](https://github.com/happydinosor/freefall-dev/pull/10) merged at 8fd058d after [Windows CI](https://github.com/happydinosor/freefall-dev/actions/runs/51251579558) passed. The 0.6.2 candidate introduces two unsigned x64 formats. Match build-manifest.json to the [feature branch run](https://github.com/happydinosor/freefall-dev/actions/workflows/windows.yml?query=branch%3Afeature%2Fportable) and the PR head. No hardware clearance is implied.

## Performance preview · 0.6.3

[PR #11](https://github.com/happydinosor/freefall-dev/pull/11) merged as 46d176b after [successful Windows CI](https://github.com/happydinosor/freefall-dev/actions/runs/51336606871). Match the 0.6.3 ZIP and installer to the [performance workflow](https://github.com/happydinosor/freefall-dev/actions/workflows/windows.yml?query=branch%3Afeature%2Fperformance) and its summary digests. Both remain unsigned.

## 0.6.4 · feature/reliability

Base 09ac059 (PR #12). Added stress reporting, offline fault coverage and raw length validation. [Results](STRESS_TEST_RESULTS.md) and [gates](RELEASE_READINESS.md). Record exact head, Windows run and package hashes on the review PR. Physical H21 pending.

## 0.6.5 · feature/validation

From 5a934eb (PR #13). [Candidate changes and cloud results](RELEASE_CANDIDATE.md). Phase 12 review PR tracks head, Windows run, artifact and checksums. H22 remains open.

H23 is an unreleased follow-up to 81dc0a5. No installer migration or RC change. [Evidence](PHASE14_TEST_RESULTS.md)

### Phase 15 stabilization

See [Phase 15 laptop procedure and evidence boundaries](PHASE15_STABILIZATION_TH.md). Retest multi-style formatting, approval denial, Thai clipboard handoff and optional local voice lifecycle on the exact build. Portable excludes the optional speech engine and weights. If validation fails, use the previously verified Portable build and retain its separate settings directory. No change to the frozen hardware candidate.

H15.1 · [Ollama structured output and physical retest](PHASE15_1_TH.md) · Windows laptop acceptance pending.

H15.2 · [Planner isolation](PLANNER_ISOLATION.md) · [Windows retest](PLANNER_BENCHMARK_TH.md) pending.

H15.3 · [Opt-in planner and Windows acceptance](PHASE15_3_TH.md) pending.

[H15.4 · Hybrid planner and review deadlines](PHASE15_4_TH.md) · opt-in local simulation, physical acceptance pending. Roll back to the separate 3c7b656e folder.
