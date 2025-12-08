# Location: arpadata/scripts/clean.ps1

Write-Host "Cleaning project..." -ForegroundColor Cyan

# Clean cargo build
Write-Host "Removing target directory..." -ForegroundColor Yellow
if (Test-Path "target") {
    Remove-Item -Recurse -Force "target"
    Write-Host "✅ Removed target/" -ForegroundColor Green
}

# Clean logs
Write-Host "Cleaning logs..." -ForegroundColor Yellow
if (Test-Path "logs") {
    Remove-Item -Recurse -Force "logs\*" -ErrorAction SilentlyContinue
    Write-Host "✅ Cleaned logs/" -ForegroundColor Green
}

# Clean temp
Write-Host "Cleaning temp files..." -ForegroundColor Yellow
if (Test-Path "temp") {
    Remove-Item -Recurse -Force "temp\*" -ErrorAction SilentlyContinue
    Write-Host "✅ Cleaned temp/" -ForegroundColor Green
}

Write-Host ""
Write-Host "✅ Clean complete!" -ForegroundColor Green
