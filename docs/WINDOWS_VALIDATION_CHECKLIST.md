# Windows 11 manual validation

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
