# Platform Status Check Script
# Checks if all services are running correctly

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Platform Status Check" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Check Backend
Write-Host "Checking Backend API (http://localhost:8080)..." -ForegroundColor Yellow
try {
    $response = Invoke-WebRequest -Uri "http://localhost:8080/health" -TimeoutSec 5 -UseBasicParsing
    if ($response.StatusCode -eq 200) {
        Write-Host "✓ Backend API is running" -ForegroundColor Green
        Write-Host "  Response: $($response.Content)" -ForegroundColor Gray
    }
} catch {
    Write-Host "✗ Backend API is not responding" -ForegroundColor Red
    Write-Host "  Make sure backend is running: cd backend && cargo run" -ForegroundColor Yellow
}

Write-Host ""

# Check Frontend
Write-Host "Checking Frontend (http://localhost:3000)..." -ForegroundColor Yellow
try {
    $response = Invoke-WebRequest -Uri "http://localhost:3000" -TimeoutSec 5 -UseBasicParsing
    if ($response.StatusCode -eq 200) {
        Write-Host "✓ Frontend is running" -ForegroundColor Green
    }
} catch {
    Write-Host "✗ Frontend is not responding" -ForegroundColor Red
    Write-Host "  Make sure frontend is running: cd frontend && npm run dev" -ForegroundColor Yellow
}

Write-Host ""

# Check PostgreSQL
Write-Host "Checking PostgreSQL..." -ForegroundColor Yellow
try {
    $pgCheck = psql -U postgres -c "SELECT 1" 2>&1
    if ($LASTEXITCODE -eq 0) {
        Write-Host "✓ PostgreSQL is running" -ForegroundColor Green
    } else {
        Write-Host "✗ PostgreSQL connection failed" -ForegroundColor Red
    }
} catch {
    Write-Host "✗ PostgreSQL is not installed or not in PATH" -ForegroundColor Red
    Write-Host "  Install from: https://www.postgresql.org/download/windows/" -ForegroundColor Yellow
}

Write-Host ""

# Check Database
Write-Host "Checking Database (co_ownership_marketplace)..." -ForegroundColor Yellow
try {
    $dbCheck = psql -U postgres -d co_ownership_marketplace -c "SELECT COUNT(*) FROM _sqlx_migrations" 2>&1
    if ($LASTEXITCODE -eq 0) {
        Write-Host "✓ Database exists and migrations are applied" -ForegroundColor Green
    } else {
        Write-Host "✗ Database not found or migrations not run" -ForegroundColor Red
        Write-Host "  Run: cd backend && sqlx database create && sqlx migrate run" -ForegroundColor Yellow
    }
} catch {
    Write-Host "✗ Cannot check database" -ForegroundColor Red
}

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Summary" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""
Write-Host "Services:" -ForegroundColor White
Write-Host "  Backend API:  http://localhost:8080" -ForegroundColor Cyan
Write-Host "  Frontend:     http://localhost:3000" -ForegroundColor Cyan
Write-Host "  PostgreSQL:   localhost:5432" -ForegroundColor Cyan
Write-Host ""
Write-Host "To start services, run: .\start-platform.ps1" -ForegroundColor Yellow
Write-Host ""
