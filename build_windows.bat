@echo off
setlocal
cargo build --release
if errorlevel 1 exit /b 1
echo Built: target\release\majestic_poker_assistant.exe
