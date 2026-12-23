# Portable binaries and data

Freefall.exe resolves the runtime and scripts relative to itself. Extract first. Do not start inside a ZIP, copy only the executable or mix folders from different builds. Local drives, spaces and Thai names are intended to work. Avoid network shares, deep paths and directories writable by other accounts.

| Purpose | Default | Explicit portable data |
|---|---|---|
| Settings, welcome marker, aggregate usage, manual diagnostics export | %LOCALAPPDATA%\Freefall | Data next to Freefall.exe |
| Instance lock | %LOCALAPPDATA%\Freefall\instance.lock | Same user lock on Windows |
| Credentials | Windows Credential Manager | Same vault, never transferred |
| Temporary settings | Same directory as settings.json | Same rule |
| Cache and logs | No persistent application log or media cache. Runtime and OS components may use user TEMP. | Same behavior |

Close all copies. In the extracted folder create an empty file named **portable.flag** before launch. For example, use `New-Item -ItemType File portable.flag` in PowerShell. The Data folder must be writable. Remove the marker while closed to return to the user profile. Neither operation migrates or deletes data. On removable media protect settings and reports from loss. This is not trace-free operation. Portable and installed copies cannot run concurrently for the same user.

Use [backup and restore](UPDATE_AND_ROLLBACK.md) to move reviewed settings. Never place keys in URLs or model names. Keep the default mode when using the installer.
