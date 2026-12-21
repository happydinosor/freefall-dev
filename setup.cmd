@echo off
setlocal
cd /d "%~dp0"
python -m venv .venv || exit /b 1
.venv\Scripts\python.exe -m pip install --disable-pip-version-check -r requirements.txt || exit /b 1
.venv\Scripts\python.exe -B -c "import brain, win32cred; print('Freefall brain dependencies ready')" || exit /b 1
