# Stop and manual takeover

Emergency stop cancels the active session, pending approvals, planner, voice operations, UIA review and screen worker. It clears pending simulation input. Already transmitted bytes cannot be recalled. Start a fresh task after resolving the cause. A single Escape in the focused app triggers emergency stop. The transport disconnects and drops queued work. A fresh child may reconnect without restoring the operation.

Windows has an optional global safety monitor under Permissions. Explicitly enable it to register Ctrl+Shift+F11 and listen for double Escape. Arm takeover separately to stop on a key press, button, wheel or burst of three pointer moves in 250 ms. This includes interaction with Freefall. The upstream low-level hooks always forward events. They ignore Freefall-tagged input and do not collect typed text. Other injected events may be treated as intervention. The registered chord is reserved while enabled.

Emergency stop disarms monitoring. If registration fails, keep the window-local button available and check shortcut conflicts. The UI polls signals, so a stalled event loop can delay cancellation. Windows may remove hooks silently. Do not rely on this as a validated global watchdog. The locked native adapter uses upstream held-input tracking and attempts release after posting. Synthetic interruption clears mock modifiers and buttons. No system-wide release of unrelated user keys is performed.

## Real-time agent · 0.6.0

Emergency stop bypasses normal event pacing. Pending proposals, voice and planner requests are cancelled. Stale replies cannot restart the loop. A blocked UI or transport call can delay stop delivery. The synthetic drill tests reducer cancellation only.
