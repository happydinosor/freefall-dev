# Windows 11 setup

## Download a CI build

1. Sign in to GitHub. Open the Phase 2 PR checks or [Windows offline prototype runs](https://github.com/happydinosor/freefall-dev/actions/workflows/windows.yml). Choose a successful run for the commit under review. If the workflow needs approval or no artifact remains, build from source.
2. Download **freefall-demo-windows-x64** from Artifacts. Extract the entire ZIP and keep its notices. The executable is under target/release.
3. Run freefall-demo.exe as a normal user. It is an unsigned test build. Respect Windows warnings and organization policies. If blocked, use an approved local build. Do not elevate or disable protection.

## Build from source

Install Git, Rust stable via rustup (x64 MSVC), Visual Studio Build Tools with Desktop development with C++ and a Windows SDK. Use a short writable project path. Python 3.12 is optional for tests. In PowerShell before merge, run

```powershell
git clone --branch feature/offline-prototype --recurse-submodules https://github.com/happydinosor/freefall-dev.git
cd freefall-dev
git submodule status
rustup default stable
cargo fetch --locked
cargo build --locked --offline --release
.\target\release\freefall-demo.exe
```

After merge use main instead. For an existing checkout run `git submodule update --init`. Expect upstream 67d3757. Build preparation needs internet access. The executable embeds its font and scenarios and runs offline without Python or a separate server.

If graphics initialization fails, check that the graphics driver supports OpenGL and retry in a local Windows session. Report the commit, OS version and sanitized error. See [test steps](TESTING.md).
