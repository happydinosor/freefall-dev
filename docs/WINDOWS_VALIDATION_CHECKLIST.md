# Windows 11 validation · December 28, 2026

Use the [case procedures](HARDWARE_VALIDATION_PENDING.md), [known issues](KNOWN_ISSUES.md) and [test matrix](TEST_MATRIX.md). Record actual results alongside each ID. The scheduled date alone does not authorize device access.

- [ ] Confirm the laptop is available, identify the reviewed commit in [release history](RELEASE_HISTORY.md), back up settings and prepare [rollback](ROLLBACK.md).
- [ ] H1–H2 · Test startup, settings and dummy credential deletion.
- [ ] H8–H9 · Verify cancellation and absence of real input and microphone recording before native tests.
- [ ] H3–H6 · Confirm the default-off capture flag and separate consent gate before native checks. If the flag is absent, mark native checks blocked. Use synthetic content only.
- [ ] H7 · Verify local inference only if approved and available. Otherwise record blocked.

Use harmless fixtures, a standard account and no hosted credentials. All boxes are pending physical validation.

- [ ] Compare the inner ZIP hash with CI. Extract to a short path, run setup.cmd and start the app.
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
