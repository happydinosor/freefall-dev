# Windows 11 x64 setup

Use the [Windows validation checklist](WINDOWS_VALIDATION_CHECKLIST.md) after setup. Capture defaults off. The [configuration guide](CONFIGURATION.md) explains runtime detection.

## Download and verify

1. Install 64-bit Python 3.12 from python.org with Python on PATH. Verify with `python --version`.
2. Sign in to GitHub and choose a successful [Windows AI simulation workflow](https://github.com/happydinosor/freefall-dev/actions/workflows/windows.yml) for your reviewed commit. Download the Freefall-0.6.1-windows-x64 artifact. Extract the outer archive.
3. In that directory run `Get-FileHash .\Freefall-0.6.1-windows-x64.zip -Algorithm SHA256` in PowerShell. Compare with the workflow summary and .sha256 file. Stop on a mismatch.
4. Extract the inner ZIP to a short user-owned path. Keep the executable, brain.py, voice.py, upstream and notices together. Review setup.cmd and run `.\setup.cmd` in a normal terminal. It creates .venv and downloads the hash-locked Python wheels in requirements-windows.lock. Do not bypass security warnings or elevate this unsigned prototype.
5. Launch `.\freefall-demo.exe`. The brain starts automatically. Wait for Brain online. Run the [fixture check](USER_GUIDE.md) before configuring any provider. See [credentials](MODEL_CONFIGURATION.md).

## Build from source

Install Git, stable Rust for MSVC, Visual Studio Build Tools with Desktop development with C++ and a Windows SDK. Use PowerShell in a short writable directory.

```powershell
git clone --recurse-submodules --branch audit/security-reliability https://github.com/happydinosor/freefall-dev.git
cd freefall-dev
git submodule status
.\setup.cmd
cargo fetch --locked
cargo run --locked --offline
```

Use main after merge. For an existing checkout run `git submodule update --init`. Debug builds use the source root. Release builds require the adjacent .venv created by setup.cmd. For release builds copy target/release/freefall-demo.exe alongside brain.py before starting it. See [testing](TESTING.md).

## Voice · 0.4.0

After setup follow [voice input](VOICE_CAPTURE.md) with Fixture first. No weights are installed. Check [diagnostics](DIAGNOSTICS.md) before microphone tests.

## Desktop · 0.5.0

Start in Simulation and follow the [virtual guide](DESKTOP_AUTOMATION.md). Use only the standard account. Native execution has no enable option. Leave monitoring and UIA disabled until the [physical checklist](WINDOWS_VALIDATION_CHECKLIST.md).

## Real-time agent · 0.6.0

Choose Real-time agent → Run offline after verifying setup. Keep hardware switches off. Follow the [H17 checklist](WINDOWS_VALIDATION_CHECKLIST.md) before any device-dependent tests.
