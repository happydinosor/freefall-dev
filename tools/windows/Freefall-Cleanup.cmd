@echo off
setlocal
set "work=%TEMP%\FreefallCleanup-%RANDOM%-%RANDOM%"
mkdir "%work%" || exit /b 1
"%SystemRoot%\Microsoft.NET\Framework64\v4.0.30319\csc.exe" /nologo /target:winexe /reference:Microsoft.VisualBasic.dll /reference:System.Web.Extensions.dll /out:"%work%\Cleanup.exe" "%~dp0Freefall-Cleanup.cs"
if errorlevel 1 (
  pause
  exit /b 1
)
if /i "%~1"=="--check" goto cleanup
start "" /wait "%work%\Cleanup.exe"
:cleanup
set "result=%errorlevel%"
del "%work%\Cleanup.exe"
rmdir "%work%"
exit /b %result%
