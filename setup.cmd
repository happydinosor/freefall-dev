@echo off
setlocal
cd /d "%~dp0"
if not exist brain.py goto missing
if not exist upstream\src\freefall\types.py goto missing
if not exist .venv\Scripts\python.exe (
    where py >nul 2>&1
    if errorlevel 1 (
        python -m venv .venv || goto runtime
    ) else (
        py -3.12 -m venv .venv || python -m venv .venv || goto runtime
    )
)
set "PY=.venv\Scripts\python.exe"
"%PY%" -c "import sys; sys.exit(sys.version_info[:2] != (3,12) or sys.maxsize <= 2**32)" || goto runtime
"%PY%" -m pip install --disable-pip-version-check --only-binary=:all: --require-hashes -r requirements-windows.lock || exit /b 1
"%PY%" -m pip check || exit /b 1
"%PY%" -B -c "import brain,win32cred,sounddevice,psutil; print('Freefall brain dependencies ready')" || exit /b 1
exit /b 0
:missing
echo Missing files. Extract the entire ZIP or initialize the upstream submodule.
exit /b 1
:runtime
echo Install Python 3.12 x64 and use a fresh extraction directory.
exit /b 1
