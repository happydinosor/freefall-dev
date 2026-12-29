# Install Freefall 0.6.5 · Windows 11 x64

Development package 0.6.6-dev.1 uses the same per-user application ID. Installing can replace the older installation. To retain the hardware RC, prefer the portable ZIP in a new folder. Create portable.flag beside Freefall.exe before first launch to isolate its settings and use synthetic data only. See the development README. The historical RC steps follow.

This unsigned hardware-validation candidate includes its Python runtime. Use a standard user account. No development tools, model files, pip commands or cloud account are needed.

1. Open the reviewed [Windows workflow run](https://github.com/happydinosor/freefall-dev/actions/workflows/windows.yml?query=branch%3Afeature%2Fvalidation). Confirm the commit and a successful job. Download the Freefall-0.6.5-windows-x64 artifact. GitHub may require sign-in for artifact downloads. Extract the outer archive.
2. Choose one distribution below. In PowerShell run the appropriate command in the extracted folder and compare its SHA-256 against **both** the corresponding .sha256 file and the workflow notice. Stop on a mismatch.
3. Respect SmartScreen and security warnings. No publisher signature is provided. A digest verifies consistency with the workflow and does not establish publisher identity. Do not disable protections or run as administrator.

```powershell
Get-FileHash .\Freefall-0.6.5-Portable-x64.zip -Algorithm SHA256
Get-FileHash .\Freefall-0.6.5-Setup-x64.exe -Algorithm SHA256
```

**Portable.** Extract the entire inner ZIP into an empty, trusted, short folder. Open Freefall.exe. Keep runtime, upstream, scripts, assets and notices together. See [portable data](PORTABLE_MODE.md).

**Installed.** Close any running copy. Launch the verified Setup executable and review the destination. The default is %LOCALAPPDATA%\Programs\Freefall. Setup shows progress and creates a Start Menu shortcut. Desktop and visible launch at sign-in are optional and initially unchecked. Open Freefall from Start. Use Windows Settings → Apps → Installed apps to uninstall. User data and vault entries are preserved. Do not install over a portable copy.

Follow [first run](FIRST_RUN_SETUP.md). For a broken extraction or upgrade see [recovery](UPDATE_AND_ROLLBACK.md). The laptop trial is pending December 28, 2026. No native execution permission is granted.

Follow [the physical guide](PHYSICAL_TEST_GUIDE.md) and [Thai quick start](QUICK_START_TH.md). After extraction verify build-manifest.json shows hardware-validation-candidate and the reviewed commit. Use Hardware validation before optional devices. Skip cloud tests by default.
