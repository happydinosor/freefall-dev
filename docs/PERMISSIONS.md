# Agent Permission Center

| Profile | Available operations |
|---|---|
| Simulation | Default. Local virtual actions with session gates |
| Observe only | No task dispatch. Existing capture, UIA and audio each require their own consent |
| Supervised control | Locked |
| Restricted autonomous control | Locked |

In Permissions, uncheck Editor or Files to remove a virtual app. Expand Action permissions to remove individual action types. Both the existing target and destination must be permitted. Changes are disabled during a session and copied into the next session. Settings are transient. Switching modes never grants recording or network permission.

Default ceilings are eight actions and three minutes per session, with 300 ms between dispatches. Existing model plans remain limited to four. A denied or stale step closes the session. Ask before every preview remains available under Privacy & safety for the original tasks. The virtual test button explicitly runs one selected drill. No button enables native control.

## Real-time agent · 0.6.0

The real-time loop requires Simulation. Observe only cannot start model execution or virtual drills. Review draft asks for a local one-use approval. Hard refusals still override any confirmation.
