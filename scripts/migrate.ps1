# Location: arpadata/scripts/migrate.ps1

Write-Host "Running database migrations..." -ForegroundColor Cyan

# Check if database exists
if (!(Test-Path "data\factory.db")) {
    Write-Host "Creating database..." -ForegroundColor Yellow
    sqlx database create --database-url "sqlite://data/factory.db"
}

# Run migrations
Write-Host "Applying migrations..." -ForegroundColor Yellow
sqlx migrate run --database-url "sqlite://data/factory.db"

if ($LASTEXITCODE -eq 0) {
    Write-Host "✅ Migrations completed successfully" -ForegroundColor Green
} else {
    Write-Host "❌ Migration failed" -ForegroundColor Red
    exit 1
}
