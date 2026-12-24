# Manual updates and recovery

Debug console → Check releases on GitHub opens the public repository in the default browser only on request. Preview artifacts may exist solely on the [workflow page](https://github.com/happydinosor/freefall-dev/actions/workflows/windows.yml). Compare the version and commit in Freefall and build-manifest.json against the intended build. No automatic version check, download or execution occurs. Ordinary offline use needs no GitHub account.

1. Stop tasks and quit all copies. Keep the last verified build and checksums. Privately back up only reviewed settings.json from the [active data folder](PORTABLE_MODE.md). Check model identifiers, masks, exclusions and endpoint paths for sensitive information. Do not transfer the vault, lock, diagnostics or usage database.
2. Verify the new [distribution](INSTALLATION.md). Extract a portable upgrade into a new folder or run the newer per-user installer for the same AppId. Review shortcut choices again. A pre-0.6.2 ZIP is a portable distribution with a different runtime. Never install into it.
3. Launch with Fixture first. Check local-only, no capture and locked execution. Schema 1 migrates through the existing schema 2 parser. Invalid settings block replacement. With the app closed, set aside the damaged file and restore a compatible private backup or restart with defaults.
4. If setup fails, allow Inno Setup to undo its installation transaction. Verify the prior executable and version before use. Power loss, external changes and shortcut state may require manual repair. If needed uninstall the damaged version, preserve user data and install the prior verified package separately. For 0.6.1 follow [rollback](ROLLBACK.md), including that version's Python prerequisite. No cross-version installer trial has occurred on the laptop.

Uninstall retains settings by design. Delete personal files or Credential Manager entries only as a separate deliberate user action. No automated user-data purge is provided.

## Candidate rollback to 0.6.4

Emergency stop, quit and confirm child exit. Save only reviewed non-secret settings and the redacted report separately. Use the [previous successful workflow](https://github.com/happydinosor/freefall-dev/actions/runs/51574360714) if available or rebuild 5a934eb. Verify the previous hashes first. Use a fresh portable folder or uninstall the candidate preserving data before installing the earlier build. Do not overlay runtime files. Settings schema unchanged. Restore reviewed settings only. Confirm Local only, disabled capture and simulation stop. Earlier builds have no validation center. Keep credentials in Credential Manager.
