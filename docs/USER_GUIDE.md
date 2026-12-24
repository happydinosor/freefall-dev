# Using Freefall 0.6.5

Complete [setup](FIRST_RUN_SETUP.md) and run the Notes demo first. Use Debug console for [readiness](DIAGNOSTICS.md) and the manual release link. Quit exits the app. Use Emergency stop before minimizing during any sensitive work. No tray mode or automatic update runs.

## Screen tasks

Follow the [capture guide](SCREEN_CAPTURE.md). In AI task, enter an instruction, select the four-step fixture and scroll to the reviewed image. Send text only skips the frame. Approve & send sends the displayed JPEG once. Check the observation and step history. Confirming step three must leave step four awaiting approval. See [vision](VISION_MODELS.md).

## Text task

Wait for Brain online. Open AI task, type “send sample draft” or “ส่งข้อความตัวอย่าง”, select Draft under Fixture and click Send to listed profiles. Watch decision and planner progress. Verify the exact sample and recipient before confirming. Deny or Stop should leave no result. Fixture follows the selected script regardless of the input. [Configure real providers](MODEL_CONFIGURATION.md) only after reviewing [privacy](PRIVACY.md). Pause is unavailable during a model request. Use Cancel request or Emergency stop.

## Overview demos

Choose English or ไทย and toggle Light in the sidebar. On Overview select a scenario and press Demo. Each stage takes about 1.2 seconds plus any wait for approval. The top bar stays visible on every page. Timestamps are seconds since UI startup. Elapsed time includes pauses. The progress bar indicates the current stage.

| Scenario | Expected result |
|---|---|
| Open Notes | An untitled note appears in the virtual desktop summary. |
| Type a greeting | The summary displays a fixed bilingual greeting. |
| Browse Documents | The virtual location changes to Documents. |
| Send sample draft | Review the sample and recipient. Deny stops the session. Confirm simulation changes only the summary. |
| Reject elevation | An allowlist error appears. Select a different scenario to continue. |
| Emergency drill | A queued preview is cancelled automatically before execution. |

Pause freezes transitions. Resume continues the same session. Stop or Emergency stop discards pending work. Press Escape twice within one second while focused for emergency stop. During simulated execution one Escape also interrupts. Demo creates a fresh run. These controls have no effect outside the demo window.

Change settings between runs. Models selects independent mock profiles for latency, tokens and estimated cost. Voice selects a fixed Thai or English transcript or skips listening. Screen skips or includes a synthetic JPEG. Privacy can require confirmation for all permitted actions. Sensitive previews always require it.

Activity history shows recent transitions across runs. Debug console shows session and pending status. Only the newest 250 transitions are retained in memory. Closing clears live state. [Preferences](CONFIGURATION.md) persist.

## Voice · 0.4.0

Start with [synthetic input](VOICE_CAPTURE.md). A [partial](voice-partial.png) cannot start work. Edit a final addressed to Freefall or ฟรีฟอล, click Review in AI task, then verify the instruction and recipients. For screen context, freeze and review a fresh masked frame first. Use the four-step fixture and approve each sensitive step separately. Start new speech to interrupt. Emergency stop cancels both paths. Original demo voice switches are under Privacy & safety.

## Desktop · 0.5.0

Open [Permissions](PERMISSIONS.md), choose Type สวัสดี Hello and run a virtual test. Switch to Observe only to disable simulation. Use Lost result to try an uncertain outcome. See [stop controls](EMERGENCY_STOP.md) before enabling any Windows observation.

## Real-time agent · 0.6.0

See [real-time walkthrough](REALTIME_AGENT.md) for synthetic scenarios, approved voice tasks, pausing simulated actions and manual correction.

## Performance

Choose [Performance](PERFORMANCE_PROFILES.md) to inspect queue pressure, adjust Eco, Balanced, Performance or Custom tuning and export a timing snapshot. Select CPU and memory to request diagnostics. Start on Balanced and leave the literal shortcut off unless you want exact simulated commands. Stop capture and finish tasks before adjusting profiles.

## 0.6.5

The [validation center](HARDWARE_VALIDATION_CENTER.md) and [physical guide](PHYSICAL_TEST_GUIDE.md) cover manual trials.
