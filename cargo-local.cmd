@echo off
setlocal
cd /d "%~dp0"
if exist "%~dp0.tools\rust\bin\cargo.exe" (
    set "PATH=%~dp0.tools\rust\bin;%PATH%"
    set "CARGO_HOME=%~dp0.tools\cargo"
)
cargo.exe %*
exit /b %errorlevel%
