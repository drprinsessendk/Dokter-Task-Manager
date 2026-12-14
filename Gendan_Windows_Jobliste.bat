@echo off
setlocal
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0Jobliste_Integration.ps1" -Mode Restore
set "RC=%ERRORLEVEL%"
echo.
pause
exit /b %RC%
