# Phase 13 investigation log

Times in UTC. Baseline c37f9f25. See audit/evidence for machine-readable records.

- Dec 27 17:31. Verified annotated tag against origin, branched, built debug and started regressions.
- +80 s. Started independent one-hour soak on port 18766 while using the production port for UI testing. First few minutes included wizard, all pages, simulated capture, pause, emergency stop, profile persistence, actual HTTP adapter and sensitive confirmation. Xvfb initially lacked keyboard focus. Explicitly focused only the isolated window and retried.
- +3600.119 s of soak. Clean terminal record, three controlled reconnects, zero failed assertions. The interactive session was interrupted by the usage limit while a demo confirmation was pending. No inference about what happened to that prompt.
- Dec 28 07:45. Resumed after environment restart. Rechecked remote tag, local branch, images, completed regression logs and terminal sample. The gap is not uptime. Remaining work includes adapter matrix, timing, source map, UI replay and CI.
- Dec 28 07:47 (+2 min since resume). Matrix complete with normal port, six cold children, successive requests, failures and audio. UI title pixel measurements and idle sample started.
- 07:50 (+5 min). Replayed workflow from a fresh temporary profile, confirmed denial and clean exit. Added replay and execution timing tests. Collected separated request and productivity results.
- 07:54 (+9 min). Finished source inventory and repeated regressions. Synthetic frame submission stopped with no X focus. After explicit test-window focus it completed. Retained evidence of both outcomes. A shifted control temporarily resumed synthetic preview. Stopped using the banner, then completed draft handoff.
- Dec 28 08:01 (+16 min since resume). Completed evidence review, call paths, capability and task classification, voice design and priorities. Linux regression rerun passed 61 Rust, 43 Python and 191 upstream tests. All benchmark runs ended. Remaining check is Windows CI for the review commit. Record its final status and exact SHA in the PR to avoid changing the checked commit.
