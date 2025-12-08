@echo off
echo ========================================
echo ArpaData Code Factory - Starting...
echo ========================================
echo.

REM Check if LM Studio is running
echo Checking LM Studio connection...
curl -s http://localhost:1234/v1/models > nul 2>&1
if %errorlevel% neq 0 (
    echo [WARNING] LM Studio not detected at http://localhost:1234
    echo Please start LM Studio before using code generation features
    echo.
)

REM Create data directory
if not exist "data" mkdir data

REM Run the application
echo Starting ArpaData server...
echo.
cargo run --release

pause
