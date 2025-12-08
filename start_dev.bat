@echo off
echo ========================================
echo ArpaData - Development Mode
echo ========================================
echo.

REM Set development environment
set RUST_LOG=debug
set RUST_BACKTRACE=1

REM Create directories
if not exist "data" mkdir data
if not exist "output" mkdir output

echo Starting in development mode...
echo Log level: DEBUG
echo.

cargo run

pause
