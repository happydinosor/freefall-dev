# Verify each simulated step

1. The gate snapshots a virtual observation and issues one proposal. A reviewed image ID may constrain the overall plan.
2. Before applying, compare the session, proposal, timing, permissions, focus, element, process instance, dialog state, layout and observation. Reject a changed target even if its label looks identical.
3. Read a fresh synthetic state. Require an advancing observation ID, valid foreground and focus, and the expected effect. Compare editor text, destination, folder, wheel delta, pointer or draft state where applicable.
4. Record Verified, Failed or Uncertain. Missing observations and unexpected dialogs never count as success. Only Verified allows a new proposal against the new state. Any failure drops the remaining queue and approvals.

For a negative test, run Lost result. The simulator may already have changed. Inspect the timeline, then start a new run. There is no implicit retry, payment, undo, continuous replanning or autonomous verification loop. Simulated checks make no claims about real application state.

## Real-time agent · 0.6.0

The [real-time reducer](EVENT_PROTOCOL.md) checks the latest virtual state between transitions. A result must be verified before the reducer requests the next observation. A changed snapshot stops work without replay.
