@echo off
cd /d "%~dp0"
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0deploy_dgx.ps1" -HostAlias tigers2020@spark-4a04
echo.
echo Done. Log: deploy_log.txt - you can close this window.
pause
