# Location: arpadata/scripts/setup.ps1

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "ArpaData - Setup Script" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Check Rust installation
Write-Host "Checking Rust installation..." -ForegroundColor Yellow
$rustVersion = cargo --version 2>$null
if ($LASTEXITCODE -eq 0) {
    Write-Host "✅ Rust installed: $rustVersion" -ForegroundColor Green
} else {
    Write-Host "❌ Rust not found. Installing..." -ForegroundColor Red
    Write-Host "Please visit: https://rustup.rs/" -ForegroundColor Yellow
    exit 1
}

# Check Python installation
Write-Host "Checking Python installation..." -ForegroundColor Yellow
$pythonVersion = python --version 2>$null
if ($LASTEXITCODE -eq 0) {
    Write-Host "✅ Python installed: $pythonVersion" -ForegroundColor Green
} else {
    Write-Host "⚠️  Python not found. Code validation may not work." -ForegroundColor Yellow
}

# Check Node.js installation
Write-Host "Checking Node.js installation..." -ForegroundColor Yellow
$nodeVersion = node --version 2>$null
if ($LASTEXITCODE -eq 0) {
    Write-Host "✅ Node.js installed: $nodeVersion" -ForegroundColor Green
} else {
    Write-Host "⚠️  Node.js not found. JavaScript validation may not work." -ForegroundColor Yellow
}

# Create directories
Write-Host ""
Write-Host "Creating project directories..." -ForegroundColor Yellow
$dirs = @("data", "output", "logs", "temp")
foreach ($dir in $dirs) {
    if (!(Test-Path $dir)) {
        New-Item -ItemType Directory -Path $dir | Out-Null
        Write-Host "✅ Created: $dir" -ForegroundColor Green
    } else {
        Write-Host "✓ Exists: $dir" -ForegroundColor Gray
    }
}

# Copy .env.example to .env if not exists
Write-Host ""
Write-Host "Setting up environment..." -ForegroundColor Yellow
if (!(Test-Path ".env")) {
    Copy-Item ".env.example" ".env"
    Write-Host "✅ Created .env file" -ForegroundColor Green
    Write-Host "   Please review and update configuration" -ForegroundColor Cyan
} else {
    Write-Host "✓ .env file already exists" -ForegroundColor Gray
}

# Install sqlx-cli
Write-Host ""
Write-Host "Installing sqlx-cli..." -ForegroundColor Yellow
cargo install sqlx-cli --no-default-features --features sqlite 2>$null
if ($LASTEXITCODE -eq 0) {
    Write-Host "✅ sqlx-cli installed" -ForegroundColor Green
} else {
    Write-Host "⚠️  sqlx-cli installation skipped" -ForegroundColor Yellow
}

# Build project
Write-Host ""
Write-Host "Building project..." -ForegroundColor Yellow
cargo build --release
if ($LASTEXITCODE -eq 0) {
    Write-Host "✅ Build successful" -ForegroundColor Green
} else {
    Write-Host "❌ Build failed" -ForegroundColor Red
    exit 1
}

# Check LM Studio
Write-Host ""
Write-Host "Checking LM Studio..." -ForegroundColor Yellow
$response = Invoke-WebRequest -Uri "http://localhost:1234/v1/models" -ErrorAction SilentlyContinue
if ($response.StatusCode -eq 200) {
    Write-Host "✅ LM Studio is running" -ForegroundColor Green
} else {
    Write-Host "⚠️  LM Studio not detected at http://localhost:1234" -ForegroundColor Yellow
    Write-Host "   Please start LM Studio before using the application" -ForegroundColor Cyan
}

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Setup Complete!" -ForegroundColor Green
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""
Write-Host "To start the application:" -ForegroundColor Yellow
Write-Host "  .\start.bat" -ForegroundColor White
Write-Host ""
Write-Host "To start in development mode:" -ForegroundColor Yellow
Write-Host "  .\start_dev.bat" -ForegroundColor White
Write-Host ""
