# Pending Windows validation

## Phase 14 · development

H23 pending. Use synthetic text and a trusted local model. Check two separate format approvals, exact A1:D1 read-back, stale reply rejection and no capture after restart. Stop on a false pass or unexpected transmission. Restore the previous settings and RC per R14. [Evidence](PHASE14_TEST_RESULTS.md) · [Rollback](ROLLBACK.md)

All cases are pending on Windows 11. Use the [matrix](TEST_MATRIX.md) for cloud and Windows CI evidence by ID. Follow the [checklist](WINDOWS_VALIDATION_CHECKLIST.md) in order. Use only synthetic content and a clean test account. Recovery codes refer to [rollback](ROLLBACK.md).

| ID and implementation | Reproduction on the laptop | Expected result | Risk and recovery |
|---|---|---|---|
| H1 · egui, Python supervisor and settings implemented | Extract and install per [setup](WINDOWS_SETUP.md). Launch twice. Toggle Thai, light theme and a mask. Close both windows and reopen once. Run all six [demos](USER_GUIDE.md). | One brain listener. Thai and English legible. Settings survive, capture stays off, Local only returns on. All demo outcomes match the guide. | Driver, runtime or migration failure. R2 then R3. |
| H2 · Credential Manager implemented | Use Custom on an unused loopback URL. Save a disposable dummy value. Inspect only the Freefall entry name in Windows Credential Manager. Restart, select the same profile and remove the key. | Entry persists then disappears. No dummy value in settings or history. | Orphaned credential or disclosure. R4. |
| H3 · WGC window backend implemented | Open a single test Notepad window with a harmless label. Refresh Screen, select it, consent and start. Overlap it with a second app. Pause, resume, resize and close the target. Repeat with a second window in the same process. | Only selected pixels appear. Active indicator visible. Pause freezes. Identity loss or ambiguous geometry stops capture without switching targets. | Adjacent pixels or stale target. R1 then R3. |
| H4 · monitor and physical pixel mapping implemented | Put a second monitor left of primary at 150% scale, primary at 100%. Place distinct test patterns on each. Select each monitor separately, compare corners, then change layout during preview. | Correct origin, resolution and mask alignment. Changed layout must not silently switch scope. | Wrong monitor or offset. R1 and restore display settings. Mark blocked if no second display. |
| H5 · masks, exclusions and desktop checks implemented | Mask the top-left quarter over a test marker. Compare local and frozen JPEG. Stop, exclude notepad and try window and monitor again. Remove test exclusion, restart with harmless content, minimize, then separately lock and unlock Windows during preview. | Red indicator throughout live capture. Mask covers marker. Excluded sources fail closed. No locked or protected content. Verify stop and re-consent after interruptions. | Transient surfaces or missed transitions. R1 immediately. Never bypass a prompt. |
| H6 · adaptive worker implemented | At 960 px and 2 FPS observe a static test window for 60 seconds, then scroll for 60 seconds. Record Task Manager CPU, memory, GPU and app counters. Repeat at 640 px and 1 FPS. | Duplicates rise on static content, change restores sampling, backlog stays bounded and Stop responds. | Battery drain, heat or UI stalls. R1, lower settings, R3 if persistent. |
| H7 · vision adapters implemented | With an approved local model already installed, keep Local only on. Set Vision to loopback and other roles to Fixture. Review a masked synthetic frame and approve once. Wait 61 seconds. | No automatic upload, one approved local request, matching frame ID and expiration. No cloud fallback. | Server relay, unsupported model or GPU exhaustion. R1, stop local server and restore Fixture. |
| H8 · focused Escape and emergency button implemented | Use the four-step fixture. Approve step three. Confirm step four waits separately. Press Escape twice within one second while focused. Repeat using Emergency stop during streaming. | No later step runs. Pending work clears and a fresh task starts cleanly. | Focus loss or late response. R1. Global hooks are absent. |
| H9 · microphone off by default and physical input disabled | With capture off and a blank editor open, run Type a greeting and toggle demo voice. Inspect Windows microphone activity and the editor. | Only virtual text changes. No microphone recording or injected input. | Any unexpected device use blocks acceptance. R1 then R3. Do not enable live controls for this test. |

Record date, build, device class, actual result, pass/fail/blocked, sanitized evidence and issue ID per row. An unavailable prerequisite is blocked, never passed.

## Voice validation pending · 0.4.0

- H10 WASAPI. With test audio only, enable microphone access, enumerate and select an input. Deny permission first, then allow, hold Talk and release. Enable hands-free separately and unplug the input. Expect a meter only under consent, immediate stop on loss and explicit reselection. Risk is unintended recording. Use R1 and revoke microphone access.
- H11 STT. Use preinstalled small local weights or an offline loopback service. Repeat Thai, English and mixed phrases from the same WAV and microphone. Check latency, corrections and accuracy manually. Interrupt during planning. Expect only the latest reviewed final to enter AI task. Risk is mistranscription or disclosure. Use R1 and switch to Fixture.
- H12 SAPI. Enumerate installed voices and play a short sample at low volume. Cancel mid-sentence and try listening. Expect exclusive playback and no feedback. Risk is audible disclosure. Use R1 and text only.
- H13 Diagnostics. Refresh on Windows, compare CPU, memory and adapter count to Task Manager. Inspect the exported JSON for identifiers. Expect aggregate values only. Risk is accidental disclosure. Keep the report local and discard it if unsafe.

## Desktop adapters · 0.5.0

- H14 · UIA. With harmless test content in a standard account, consent to one foreground read. Check accessible role, bounds, focus and supported patterns. Move focus and repeat. Expect a new identity or rejection. Risk of exposing names. Clear results and follow R1.
- H15 · Global stop and takeover. Enable the Windows safety monitor for one session. Start synthetic work and press Ctrl+Shift+F11, then separately double Escape. Arm intervention and move the mouse or type a key. Expect cancellation with normal input delivery. Conflicts or missing hooks must leave control locked. Disable monitoring and follow R1.
- H16 · Native input and window switching. Verify both control modes are locked, including after restart. Use only the virtual desktop to test movement, typing and release. Real input tests are blocked pending separate approval and a reviewed validation build. Risk of unintended input. Close and follow R1 and R3.

## H17 · Real-time coordination · 0.6.0

Implemented for simulation. On December 28 run mixed speech with fixtures first, then repeat with separately authorized local capture. Pause at approval, start new speech and press Emergency stop during concurrent preview. Expect cleared actions, no old confirmation, no active media and no restart. Risk of late events or delayed hook delivery. Keep execution locked and use R1 then R3. See TEST_MATRIX.md for runner evidence. Physical results pending.

## H18 · Audit changes · 0.6.1

Implemented stricter consent validation, action-bound approval and emergency transport disconnect. Linux synthetic and process tests passed. Check the exact [Windows run](https://github.com/happydinosor/freefall-dev/actions/workflows/windows.yml?query=branch%3Aaudit%2Fsecurity-reliability) before use. No physical result. Recheck H1–H17 because startup, approvals, cancellation and activation boundaries changed.

On December 28, 2026 verify the ZIP and install in a new folder. Use local-only Fixture profiles and a synthetic tone and screen. Prepare two sample drafts. Approve the first, wait for the second, press Escape and reconnect. Expect an empty preview, inactive capture, no second change and no automatic resume. Repeat with the optional monitor only after consent, then close and confirm the child exits. Record delays and any residual worker. A stalled OS call or prior transmission can outlive stop. Keep real input locked. Apply the [0.6.1 rollback](ROLLBACK.md) on unexpected activity.

## H19 · Portable and installed startup · 0.6.2

Implementation includes a private Windows runtime, lock, user setup, hardware inventory, manifest and installer. Linux verified the debug smoke path and rendered the wizard. Review [Windows workflow evidence](https://github.com/happydinosor/freefall-dev/actions/workflows/windows.yml?query=branch%3Afeature%2Fportable) for the exact commit before testing. Physical results pending December 28, 2026.

1. Use a standard Windows 11 x64 account without Python or developer tools. Verify both hashes separately. Stop at an unexpected publisher or security warning. Extract into an empty local directory containing Thai and spaces. Launch from a different working directory and repeat on a second drive.
2. Expect one visible app, no elevation, connected brain and no capture, cloud traffic or control. Confirm a second launch cannot run another instance. Test both languages, themes, offline Notes, Quit, restart, a moved portable extraction, and portable.flag with a fresh folder. Compare memory, GPU and display reporting with Windows. Check diagnostics for personal data before sharing.
3. With synthetic content only, repeat H18. Test minimize and focus loss during explicitly authorized previews. Expect stop and no automatic resume. Confirm the worker exits on Quit.
4. Install per user, leave startup off, inspect shortcuts, repeat setup and uninstall. Test startup only by separate opt-in. Preserve a disposable settings backup. Verify rollback and absence of orphan processes. Record storage, font, permission, runtime and shortcut problems. Follow [update and rollback](UPDATE_AND_ROLLBACK.md) on failure. Do not unlock real control.

## H20 · Performance profiles · 0.6.3

Implemented CPU processing, masked cache, bounded audio admission, editable tuning and timing snapshots. [Cloud results](BENCHMARK_RESULTS.md) use synthetic inputs. Check the [Windows workflow](https://github.com/happydinosor/freefall-dev/actions/workflows/windows.yml?query=branch%3Afeature%2Fperformance) for the exact reviewed commit. Physical checks remain pending.

On December 28, 2026 verify both packages on the Ryzen laptop under a standard account. Keep Local only, Fixture roles and the execution lock. Start with a fresh data folder. For each profile repeat ten launches, record first usable window and first heartbeat independently, then sample the UI and child processes separately in Task Manager over five idle minutes. Use synthetic screen and tone first. Check masks and stable-frame suppression, mixed Thai and English drafts, independent approvals and cancellation while the fixture is streaming. With separate consent repeat H3–H17 and measure physical speech onset to cancellation and the last observable effect with independent timestamps. Compare connected and battery operation without changing system power policy. Check whether Eco overflows or Performance raises tail latency. Inspect exports privately. Expect no automatic recording, no external requests and no actual input. Stop on unexplained activity, restore Balanced and follow [rollback](ROLLBACK.md). Retain cleared results only for the exact build and device.

## H21 · Reliability · 0.6.4

Developer harness and synthetic reporting implemented. Linux [results](STRESS_TEST_RESULTS.md) passed. See the Phase 11 PR for head-specific Windows results. All physical tests pending. Follow the [ordered checklist](WINDOWS_VALIDATION_CHECKLIST.md) for both packages, including H19/H20 and prior device cases. Expect fail-closed restart, no active capture, visible stops, bounded queues and stable resources. Watch for leaks, idle load, startup tails and delayed device cessation. On failure use [rollback](ROLLBACK.md). Earlier cases remain open.

## H22 · 0.6.5 candidate

Scoped probes and guided evidence implemented. Linux [measurements](RELEASE_CANDIDATE.md) and UI checks passed. Use the Phase 12 PR for exact Windows run results. All prior hardware cases remain pending. [Stages A–J](PHYSICAL_TEST_GUIDE.md) specify prerequisites, exact samples, expected results and stop conditions for each device and package. Main risks include incorrect device selection, permission state, false listener detection, leaked frames and delayed stops. On failure stop, close and [restore the prior version](UPDATE_AND_ROLLBACK.md).

H23 pending. Double-click Cleanup on a Restricted profile using a disposable copy. Verify Thai combining marks in Verified Write visually. Test uninstall only in an isolated VM. [Evidence](PHASE14_TEST_RESULTS.md)

### Phase 15 stabilization

See [Phase 15 laptop procedure and evidence boundaries](PHASE15_STABILIZATION_TH.md). Retest multi-style formatting, approval denial, Thai clipboard handoff and optional local voice lifecycle on the exact build. Portable excludes the optional speech engine and weights. If validation fails, use the previously verified Portable build and retain its separate settings directory. No change to the frozen hardware candidate.

H15.1 · [Ollama structured output and physical retest](PHASE15_1_TH.md) · Windows laptop acceptance pending.

H15.2 · [Planner isolation](PLANNER_ISOLATION.md) · [Windows retest](PLANNER_BENCHMARK_TH.md) pending.

H15.3 · [Opt-in planner and Windows acceptance](PHASE15_3_TH.md) pending.

[H15.4 · Hybrid planner and review deadlines](PHASE15_4_TH.md) · opt-in local simulation, physical acceptance pending. Roll back to the separate 3c7b656e folder.
