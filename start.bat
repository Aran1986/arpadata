@echo off
echo ========================================
echo ArpaData Factory - Quick Start
echo ========================================
echo.

echo Checking Python...
python --version
if errorlevel 1 (
    echo ERROR: Python not found!
    pause
    exit
)

echo.
echo Installing dependencies...
pip install transformers torch flask numpy --quiet

echo.
echo Starting ArpaData Factory...
python main.py

pause
