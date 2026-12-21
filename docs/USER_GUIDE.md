# Using the offline prototype

Choose English or ไทย and toggle Light in the sidebar. On Overview select a scenario and press Start. Each stage takes about 1.2 seconds plus any wait for approval. The top bar stays visible on every page. Timestamps are seconds since UI startup. Elapsed time includes pauses. The progress bar indicates the current stage.

| Scenario | Expected result |
|---|---|
| Open Notes | An untitled note appears in the virtual desktop summary. |
| Type a greeting | The summary displays a fixed bilingual greeting. |
| Browse Documents | The virtual location changes to Documents. |
| Send sample draft | Review the sample and recipient. Deny stops the session. Confirm simulation changes only the summary. |
| Reject elevation | An allowlist error appears. Select a different scenario to continue. |
| Emergency drill | A queued preview is cancelled automatically before execution. |

Pause freezes transitions. Resume continues the same session. Stop or Emergency stop discards pending work. Press Escape twice within one second while focused for emergency stop. During simulated execution one Escape also interrupts. Start creates a fresh run. These controls have no effect outside the demo window.

Change settings between runs. Models selects independent mock profiles for latency, tokens and estimated cost. Voice selects a fixed Thai or English transcript or skips listening. Screen skips or includes a synthetic JPEG. Privacy can require confirmation for all permitted actions. Sensitive previews always require it.

Activity history shows recent transitions across runs. Debug console shows session and pending status. Only the newest 250 transitions are retained in memory. Close the window to reset everything.
