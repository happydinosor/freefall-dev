# Rollback and compatibility

## R14 · development back to hardware RC

Close the app and use separate directories or accounts for development and validation. Before switching, back up settings.json locally with access restricted. Schema 3 preserves bounded tuning and pacing. Old schema 1 and 2 load but cannot recover missing fields. The RC cannot read schema 3. Restore the matching pre-upgrade backup or move settings aside for fresh defaults. Use the original verified v0.6.5-rc.1 ZIP and keep the newer copy for recovery. Never copy vault secrets. Confirm local-only, devices off and simulation lock. Physical downgrade remains pending.

These procedures are pending a Windows rehearsal. Preserve the previous verified package and its matching settings before upgrading. Never install over a working directory. Do not commit backups.

## R1 · Stop and contain

Use Emergency stop, then Screen → Stop & erase if available. Close Freefall if the indicator remains. Verify the app and its own brain process exited. Do not terminate unrelated Python processes. Disconnect networking if unexpected transmission is suspected. Cancellation cannot retract transmitted data.

## R2 · Restore settings

With the app closed, copy the Freefall folder under %LOCALAPPDATA% to a protected local backup. Rename settings.json to settings.json.disabled and relaunch for safe defaults. Restore only settings compatible with the target build while closed. Preserve usage.db and the vault. Do not reset spending history to clear limits.

## R3 · Return to a prior build

1. Follow R1 and R2. Pick the prior commit from [release history](RELEASE_HISTORY.md). For 0.3.0 use [0.2.0 CI](https://github.com/happydinosor/freefall-dev/actions/runs/50782703599). Verify its inner ZIP against that run's checksum. If expired, build the recorded commit in a fresh clone with its pinned submodule and its own instructions.
2. Extract to a separate directory. Run that version's setup.cmd if supplied. Never reuse a newer virtual environment. Version 0.2.0 predates settings.json. Leave newer settings backed up. Version 0.1.0 offers offline demos only.
3. Launch with no hosted credentials configured. Confirm capture off, Local only where available, and run Open Notes, rejected elevation and Emergency stop. If any check fails, close the app and record a blocker. Restore the newer build only after review.

## R4 · Credential recovery

Remove the specific test entry through AI profiles or Windows Credential Manager. Never export credentials. Revoke any exposed real credential at its provider. Record only the affected service and outcome.

For each release document incompatible changes, the previous package and the actual rollback rehearsal result. A local rollback never requires rewriting Git history.

## Voice · 0.4.0

For H10–H13 stop voice, disable WASAPI and speech, return to Fixture and delete any unwanted diagnostics export. Revoke desktop microphone access if necessary. Apply R1–R3 with the [0.3.0 workflow](https://github.com/happydinosor/freefall-dev/actions/runs/50832892411). Both use schema 2. Downgrade rehearsal pending.

## Desktop · 0.5.0

For H14–H16 use Emergency stop, close Freefall and verify the optional hotkey registration is gone. Apply R1–R3 with the [0.4.0 build](https://github.com/happydinosor/freefall-dev/actions/runs/50836442669) or rebuild e895a1b. Both versions read schema 2. No permissions persist. Physical downgrade rehearsal remains pending.

## Real-time agent · 0.6.0

H17 uses R1, R2 and R3. Close both processes. Extract the verified [0.5.0 package](https://github.com/happydinosor/freefall-dev/actions/runs/50919224100) separately or rebuild 17655ee. Schema 2 is compatible. No queue is restored. Repeat the original demos before using providers. Physical rehearsal remains pending.

## Audit · 0.6.1

For H18 stop and close the app, verify the child has exited and back up settings privately. Follow R1–R3 with a fresh extraction of the [0.6.0 build](https://github.com/happydinosor/freefall-dev/actions/runs/51229144269) or rebuild 3de4817. Never mix child, executable, locks or virtual environments between versions. Both read schema 2. Remove invalid settings from the active directory only after backup. Recheck local-only, capture off, Fixture and locked native mode. The older build lacks the audit fixes. Restrict rollback to isolated offline fixtures. Physical rehearsal pending.

## Portable release · 0.6.2

For H19 follow [manual recovery](UPDATE_AND_ROLLBACK.md) and R1–R3. Prior baseline 8fd058d is the [0.6.1 distribution](https://github.com/happydinosor/freefall-dev/actions/runs/51251579558). It requires Python 3.12 x64 and setup.cmd. Keep the prior version separate. Restore reviewed settings only. No physical rehearsal yet.

## Performance · 0.6.3

For H20 switch to Balanced while idle, disable literal routing and restart. Restore earlier screen settings separately. If needed stop all sessions, quit, back up reviewed schema 2 settings and follow [manual recovery](UPDATE_AND_ROLLBACK.md) using [0.6.2](https://github.com/happydinosor/freefall-dev/actions/runs/51336606871) or rebuild 46d176b. Use separate portable folders or uninstall before downgrading. No credential transfer. Physical downgrade rehearsal pending.

## 0.6.4 → 0.6.3

Stop, exit and confirm the child exited. Back up non-secret settings. Use the prior verified 0.6.3 build from [run 51355816768](https://github.com/happydinosor/freefall-dev/actions/runs/51355816768) if still available, or rebuild 09ac059. Verify its own hashes. Extract separately or uninstall preserving data before reinstall. Schema unchanged. Restore only reviewed settings, keep local-only and run the offline stop demo. Earlier versions lack raw padded-input length checks.

## 0.6.5

Follow [candidate recovery](UPDATE_AND_ROLLBACK.md) to return to 0.6.4.

H23 recovery. Restore the selected folder from Recycle Bin, verify Data and reports, and return to the separate RC folder. Never reuse the development profile for RC testing. [Evidence](PHASE14_TEST_RESULTS.md)

### Phase 15 stabilization

See [Phase 15 laptop procedure and evidence boundaries](PHASE15_STABILIZATION_TH.md). Retest multi-style formatting, approval denial, Thai clipboard handoff and optional local voice lifecycle on the exact build. Portable excludes the optional speech engine and weights. If validation fails, use the previously verified Portable build and retain its separate settings directory. No change to the frozen hardware candidate.

H15.1 · [Ollama structured output and physical retest](PHASE15_1_TH.md) · Windows laptop acceptance pending.

H15.2 · [Planner isolation](PLANNER_ISOLATION.md) · [Windows retest](PLANNER_BENCHMARK_TH.md) pending.

H15.3 · [Opt-in planner and Windows acceptance](PHASE15_3_TH.md) pending.

[H15.4 · Hybrid planner and review deadlines](PHASE15_4_TH.md) · opt-in local simulation, physical acceptance pending. Roll back to the separate 3c7b656e folder.
