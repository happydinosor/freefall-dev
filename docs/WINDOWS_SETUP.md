# Windows 11 x64 setup · 0.6.5

End users should follow [installation](INSTALLATION.md), [first run](FIRST_RUN_SETUP.md) and [offline demos](USER_GUIDE.md). Extract the complete portable ZIP and launch Freefall.exe or use the standard-user installer. No separate Python setup is needed. Read the [manual update guide](UPDATE_AND_ROLLBACK.md).

## Developers only

For source builds install Python 3.12 x64, Git, stable Rust MSVC and Visual Studio C++ Build Tools with Windows SDK. In a short local directory use PowerShell.

```powershell
git clone --recurse-submodules --branch feature/performance https://github.com/happydinosor/freefall-dev.git
cd freefall-dev
.\setup.cmd
cargo fetch --locked
cargo run --locked --offline
```

Use main after merge. Windows release builds require [the packaged runtime layout](PACKAGING.md). Do not copy a release executable into a source checkout.

## Voice · 0.4.0

After setup follow [voice input](VOICE_CAPTURE.md) with Fixture first. No weights are installed. Check [diagnostics](DIAGNOSTICS.md) before microphone tests.

## Desktop · 0.5.0

Start in Simulation and follow the [virtual guide](DESKTOP_AUTOMATION.md). Use only the standard account. Native execution has no enable option. Leave monitoring and UIA disabled until the [physical checklist](WINDOWS_VALIDATION_CHECKLIST.md).

## Real-time agent · 0.6.0

Choose Real-time agent → Run offline after verifying setup. Keep hardware switches off. Follow the [H17 checklist](WINDOWS_VALIDATION_CHECKLIST.md) before any device-dependent tests.
