@echo off
cd /d "%~dp0"
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0install_msvc_and_build.ps1"
echo.
echo Done. Log: build_log.txt / trunk_log.txt - you can close this window.
pause
