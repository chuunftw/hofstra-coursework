@echo off
setlocal
cd /d "%~dp0"
if not exist "runtime" mkdir "runtime"
if not exist "runtime\flows.json" copy /Y "ambient-flow.json" "runtime\flows.json" >nul
if not exist "runtime\settings.js" copy /Y "settings.js" "runtime\settings.js" >nul
echo Wait for Started flows, then open http://127.0.0.1:1880/ambient
echo Editor: http://127.0.0.1:1880/
call node-red.cmd --userDir "%~dp0runtime"
pause
