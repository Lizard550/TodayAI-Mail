@echo off
setlocal enabledelayedexpansion

cd /d "%~dp0"

set "BIN=target\release\todaygmail-bot.exe"
set "ACTION=%~1"
if "%ACTION%"=="" set "ACTION=run"

if not exist "%BIN%" (
  echo building release binary...
  cargo build --release
  if errorlevel 1 (
    echo build failed
    exit /b 1
  )
)

if /i "%ACTION%"=="build" (
  cargo build --release
  goto :eof
)

if /i "%ACTION%"=="run" (
  "%BIN%" run
  goto :eof
)

rem Full cli commands forward every argument to the binary.
for %%C in (login login-verify accounts list refresh remove inbox get connect disconnect backup restore audit model probe) do (
  if /i "%ACTION%"=="%%C" (
    "%BIN%" %*
    goto :eof
  )
)

if /i "%ACTION%"=="tunnel" (
  "%BIN%" tunnel start
  goto :eof
)

if /i "%ACTION%"=="status" (
  "%BIN%" tunnel status
  goto :eof
)

if /i "%ACTION%"=="bg" (
  start "today gmail" /min cmd /c ""%BIN%" run > todaygmail.log 2>&1"
  echo started in background, log todaygmail.log
  goto :eof
)

if /i "%ACTION%"=="stop" goto :kill
if /i "%ACTION%"=="kill" goto :kill

echo usage: run.bat build^|run^|login^|login-verify^|accounts^|list^|refresh^|remove^|inbox^|get^|connect^|disconnect^|backup^|restore^|audit^|model^|probe^|tunnel^|status^|bg^|stop [tunnel]
goto :eof

:kill
if /i "%~2"=="tunnel" (
  "%BIN%" tunnel stop
  goto :eof
)
tasklist /fi "imagename eq todaygmail-bot.exe" | find /i "todaygmail-bot.exe" >nul && (
  taskkill /f /im todaygmail-bot.exe >nul
  echo today gmail stopped
) || echo no today gmail process was running
