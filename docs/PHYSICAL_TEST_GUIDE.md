# December 28, 2026 · First Windows 11 x64 validation

[ภาษาไทย](QUICK_START_TH.md) · [Wizard](HARDWARE_VALIDATION_CENTER.md) · [Install](INSTALLATION.md) · [Rollback](UPDATE_AND_ROLLBACK.md)

Use a standard account and empty test workspace. Save work elsewhere, hide notifications and close personal apps. Start disconnected, leave local-only enabled, device access off and permissions on Simulation. Use only the bundled docs/samples files. Never type a personal password into a test. Record unavailable tests separately. Failure means the expected result was missed. Skip dependent stages until resolved. Stop the whole run on surprise capture, transmission, stale work, unrequested input, failed stop or an integrity mismatch.

| Stage | Prerequisite and procedure | Pass criteria | Stop or defer |
|---|---|---|---|
| A · Install and launch | Match approved head and digests. Extract the full portable archive to a fresh writable directory with Thai text and spaces. Launch Freefall.exe. Later repeat with the per-user installer after exiting portable. | Version 0.6.5, visible window, bundled 3.12.16 and authenticated Brain. No external Python, admin prompt or automatic capture. | Respect security warnings. Stop on mismatch, startup loop or missing runtime. Re-extract a verified copy. |
| B · Offline demo | After A, run checks 1–6 and disk. Run Open Notes, Type a greeting and Browse Documents from Overview. Deny a pending draft. Manually inspect sample files. | Simulated progress completes. No real app or file changes. No replay. Compare machine details against Task Manager and Explorer. | Stop on side effects. Defer hardware steps with unavailable dependencies. |
| C · Local models | After B, use an installed model server on loopback. Verify IDs, then configure decision and planner. Check vault readiness without a key. | Correct listener and model list, expected provider only. | Skip unavailable server. Stop on remote routing or surprise download. |
| D · Speech | After B with a local STT engine, select a microphone. Give permission for each short push-to-talk test. Try Thai, English and mixed prompts from the wizard. Stop input before sample TTS. | Indicator, meter, understandable final text and interruptible playback. Partials cannot act. | Stop on feedback, hidden capture, wrong device or wrong destination. Record language errors separately. |
| E · Screen privacy | After B, compare display count, DPI and preview across monitors. Open only card.txt. Consent to its window. Pause and stop. Set a mask over ORANGE before restarting. | Selected frame only. Masked word absent on every preview. Stop clears activity. | Stop on leak, wrong window, stale image or missing indicator. No transmission. |
| F · Vision and UIA | After C and E, review a fresh masked frame, approve only a local vision request. For UIA use a separate clean unmasked sample window, Observe only, pause and consent once. Switch to it within three seconds. | BLUE 42 identified without hidden data. Read-only roles and focus align. Return to Simulation. | Skip unsupported vision or UIA independently. Stop on unexpected input or unapproved destination. |
| G · Stop and intervention | After B and before endurance, run the emergency drill. Press Esc during a second simulation and repeat at confirmation. Separately opt into global monitoring only for a safe sample session. Try Ctrl+Shift+F11, double Esc and armed takeover separately. | Pending work clears, recording stops and a late response cannot resume. Restart with flags off. Record each physical control independently. | If any control misses, quit and block further tests. No real input injection permitted. |
| H · Endurance | After G, use Balanced on AC with Task Manager open. Follow the schedule below. | Stable handles, memory and bounded queues. Visible responsive stop each time. | Stop on thermal warnings, continuing growth, hung UI, crashes or delayed cancellation. |
| I · Optional cloud | Only with separate user approval, verified endpoint and prices, a positive request cap and low spending cap. Use synthetic text only. Keep devices off. Check one provider manually, then restore local-only. | Correct destination and limits. Review reported usage or mark unknown. | Skip by default. Do not proceed with missing price evidence or unclear charges. No silent fallback. |
| J · Readiness review | Review redacted reports and outstanding items. Confirm supervised and restricted profiles remain locked. | Written decision with blockers, gaps and evidence. All native control stays disabled. | Any reachable native route blocks release. Future controlled input needs separate implementation and approval. |

## Sample materials

Use [Thai](samples/thai.txt), [English](samples/english.txt), [a synthetic spreadsheet](samples/sheet.csv), [folder and mixed phrase](samples/Projects/Flight/sample.txt) and [recognition card](samples/card.txt). Open manually in a plain editor. No task writes to these files. Use the simulated desktop for action verification and interruption.

## Hardware and local inference

Compare actual core count and available GiB with Task Manager. Target Ryzen AI 7 350 and Radeon 860M are identification hints. Other hardware may show as other. A missing WMI result is unavailable. Neither GPU nor NPU acceleration is established. Start with CPU and one small installed text model for both roles. Compare model working set plus context and Windows headroom with available RAM. If paging starts, use Eco, shorten context or unload the model. Test vision separately only if the provider advertises image support. Do not assume shared graphics memory is additional RAM. No automatic downloads.

Use [provider instructions](PROVIDERS.md) for Ollama at 127.0.0.1 port 11434 or LM Studio at 127.0.0.1 port 1234. A port response alone proves no model capability. Check the configured model IDs and endpoint before sending any data.

## Physical endurance record

1. **15 minutes.** Take idle readings at 0 and 5 minutes. Repeat the offline tasks, stop and restart. At 10 and 15 minutes record process-tree CPU, working set, handles, queue depth and errors. Keep a separate record per package.
2. **One hour.** After a stable short run, repeat every 15 minutes. Include one approved local workload at a time. Verify cancellation before each change. Compare quiet intervals for sustained growth.
3. **Longer.** Only after review, try four hours, then eight supervised hours. Log every 30 minutes including power source, thermal symptoms and reconnects. Never leave capture unattended. Record real elapsed time, interruptions and abort reasons. Test battery separately without changing Windows power policy.

Export the [redacted report](VALIDATION_REPORT_FORMAT.md) before exit. Manual timings and global stop outcomes need separate notes. No outcome authorizes native execution.
