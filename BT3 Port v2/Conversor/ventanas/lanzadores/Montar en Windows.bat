@echo off
cd /d "%~dp0"
powershell -NoProfile -ExecutionPolicy Bypass -File "apps\montar_en_windows.ps1" %*
pause
