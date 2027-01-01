# Windows 11 validation · December 28, 2026

## Phase 14 · development

H23 optional development check after the frozen baseline. Use a separate profile. Keep native locked. Follow the provider example, deny the second action and verify no objective credit. Retry and inspect both styles. Test voice opt-in with synthetic input and restart with devices off. Stop on any wrong effect, destination or resumed work. Record build, latency and profile. Use R14 to revert. [Evidence](PHASE14_TEST_RESULTS.md) · [Rollback](ROLLBACK.md)

Start with [stages A–J](PHYSICAL_TEST_GUIDE.md). Record package, build, result and stop reason separately per stage. Stage J is a review only. H22 supersedes earlier sequencing while retaining individual checks.

Use the [case procedures](HARDWARE_VALIDATION_PENDING.md), [known issues](KNOWN_ISSUES.md) and [test matrix](TEST_MATRIX.md). Record actual results alongside each ID. The scheduled date alone does not authorize device access.

- [ ] Confirm the laptop is available, identify the reviewed commit in [release history](RELEASE_HISTORY.md), back up settings and prepare [rollback](ROLLBACK.md).
- [ ] H1–H2 · Test startup, settings and dummy credential deletion.
- [ ] H8–H9 · Verify cancellation and absence of real input and microphone recording before native tests.
- [ ] H3–H6 · Confirm the default-off capture flag and separate consent gate before native checks. If the flag is absent, mark native checks blocked. Use synthetic content only.
- [ ] H7 · Verify local inference only if approved and available. Otherwise record blocked.

Use harmless fixtures, a standard account and no hosted credentials. All boxes are pending physical validation.

- [ ] Compare the inner ZIP hash with CI. Extract to a short path, launch Freefall.exe and start the app.
- [ ] Verify the brain connects, capture is off and Local only is checked. Switch languages and themes, set masks, restart and check that consent does not return.
- [ ] Run the six Overview demos and a four-step Fixture plan. Confirm the first draft, deny the second and verify cancellation.
- [ ] Start synthetic preview. Check the mask in the final review, duplicate count, send interval and expiration. Verify no external requests or screenshot files.
- [ ] Select a harmless window and check WGC border and red indicator. Test pause, resume, minimize, Stop, closing the target, changing its geometry and opening a second window. Check for adjacent pixels or unexpected content.
- [ ] Use displays at different DPI scales, including a negative origin. Move the window and change monitor layout. Stop and refresh on ambiguity.
- [ ] Add an exclusion for the test app. Verify monitor and window capture refuse affected frames. Verify lock and restricted-desktop transitions fail closed without elevation.
- [ ] Measure CPU, RAM, GPU and frame latency on integrated graphics. Check long static sessions, rapid changes and slow inference.
- [ ] Test an approved local vision server separately. Confirm only reviewed masked images arrive, screen instructions cannot authorize a step, and emergency cancellation invalidates late results.

Record OS, graphics driver, commit, test conditions and sanitized outcomes. Do not attach real screen content or keys.


## Closeout

- [ ] Stop capture, remove test credentials, restore display settings and restart with safe defaults.
- [ ] Rehearse rollback in a separate directory. Record pass, fail or blocked for each case with the actual tested commit.
- [ ] Stop on unexpected capture, disclosure, injected input or failed cancellation. Follow R1 and record an issue before continuing.
- [ ] Submit the evidence for owner review. No automatic merge, automation enablement or phase transition.

## Voice · 0.4.0

- [ ] H10 · Deny and restore microphone permission. Verify default off after restart, device selection, release, focus loss, disconnect, timeout and emergency stop.
- [ ] H11 · Compare Thai, English and mixed WAV results with consented local microphone speech. Measure latency and errors. Interrupt a pending four-step plan and reject stale confirmations. Keep cloud blocked.
- [ ] H12 · Try installed SAPI voices at low volume. Interrupt playback and check for feedback or unintended transcription.
- [ ] H13 · Verify detected counts, export locally, check for identifying data and delete the report. Rehearse rollback. Record blocked cases separately.

## Desktop · 0.5.0

- [ ] H14 · On a harmless test window compare local UIA role, bounds, identity and focus with the reviewed frame. Check mask refusal, cancellation and stale results.
- [ ] H15 · With explicit consent, check registration conflict, Ctrl+Shift+F11, double Escape and armed takeover. Verify input still reaches the foreground test app and no transmission continues.
- [ ] H16 · Verify both control profiles remain locked through restart. Run the virtual fault drills. Do not issue real input. Record any proposed active tests as blocked pending separate approval.
- [ ] Repeat Closeout after these checks. December 28 is a review date only.

## Real-time agent · 0.6.0

- [ ] H17 · Run Thai + English, Review draft, Lost verification and Emergency during input offline. Confirm each draft separately and test replacement during planning.
- [ ] With separate explicit permissions on a test desktop, interrupt a plan with speech, change the reviewed window and test emergency cancellation during simultaneous activity. Check that media stops, approvals expire, and restart restores no work. Record timing, failures and rollback. Do not enable physical input.

- [ ] H18 · Repeat the [audit stop and reconnect case](HARDWARE_VALIDATION_PENDING.md) after verifying the current build SHA-256. Confirm only fresh approvals work, record shutdown delays, rehearse rollback and rerun H1–H17. Leave native input locked regardless of outcome.
- [ ] H19 · Follow [the Windows installation rehearsal](HARDWARE_VALIDATION_PENDING.md) on December 28, 2026. Test a clean account without Python, a second drive, Thai paths, wizard, readiness, restore, installation, startup opt-in, upgrade, uninstall and safe failure. Repeat H1–H18 with this distribution. Keep real execution locked.
- [ ] H20 · On December 28, 2026 follow [the profile trial](HARDWARE_VALIDATION_PENDING.md) and [measurement boundaries](BENCHMARK_RESULTS.md). Repeat H1–H19. Record missed targets and actual device configuration. No benchmark result authorizes native execution.

## Prioritized December 28, 2026 sequence · H21

1. **P0 Integrity.** Standard account on a disposable profile. Back up settings. Match commit, manifest and both package hashes. Stop on any mismatch or security warning. Run portable and installer separately and follow H19 for repair, uninstall and rollback.
2. **P0 Isolation.** Disconnect network, select Local only, verify capture off, native profiles locked and no restored task after restart. With synthetic fixtures cancel at planning, confirmation and verification. Repeat stop, attempt stale confirmation and check queues clear without resumption. Exercise physical stop indicators only under approved conditions. Stop on any unexpected access.
3. **P1 Devices.** Follow prior case IDs for displays, DPI, masks, synthetic windows, vault and audio. Obtain separate consent per device. Test disconnect, feedback and recovery without cloud transmission. Keep OS controls and permissions intact.
4. **P1 Performance.** Record OS, driver, CPU, RAM and display power state. Repeat H20 across profiles on battery and AC. Measure process tree idle CPU, RSS, handles, startup, queue and tails. Run one hour supervised first. Extend to four and eight real hours only if stable. Record sampling intervals, failures and stop latency.
5. **P2 Tasks.** Repeat the paired [benchmark plan](BENCHMARK_STRATEGY.md) with synthetic files and record unsupported cases. Export only aggregates. Revoke consent, close and confirm no orphan processes. Restore backup if needed. No phase or execution unlock follows automatically.

H23. Set cap 5. Run English bold twice and Thai once. Verify A1:D1. Deny blue after approving bold. Check no full completion. Use a disposable Portable folder to verify No, Yes, Restore and an external control file. [Evidence](PHASE14_TEST_RESULTS.md)

### Phase 15 stabilization

See [Phase 15 laptop procedure and evidence boundaries](PHASE15_STABILIZATION_TH.md). Retest multi-style formatting, approval denial, Thai clipboard handoff and optional local voice lifecycle on the exact build. Portable excludes the optional speech engine and weights. If validation fails, use the previously verified Portable build and retain its separate settings directory. No change to the frozen hardware candidate.

H15.1 · [Ollama structured output and physical retest](PHASE15_1_TH.md) · Windows laptop acceptance pending.

H15.2 · [Planner isolation](PLANNER_ISOLATION.md) · [Windows retest](PLANNER_BENCHMARK_TH.md) pending.

H15.3 · [Opt-in planner and Windows acceptance](PHASE15_3_TH.md) pending.

[H15.4 · Hybrid planner and review deadlines](PHASE15_4_TH.md) · opt-in local simulation, physical acceptance pending. Roll back to the separate 3c7b656e folder.
