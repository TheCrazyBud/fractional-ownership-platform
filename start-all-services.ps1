# Start All Services - Co-Ownership Marketplace Platform
# This script starts all infrastructure and application services

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Starting All Platform Services" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Step 1: Start Docker Infrastructure Services
Write-Host "[1/4] Starting infrastructure services (PostgreSQL, Redis, RabbitMQ)..." -ForegroundColor Yellow
docker compose up -d postgres redis rabbitmq

if ($LASTEXITCODE -ne 0) {
    Write-Host "✗ Failed to start Docker services" -ForegroundColor Red
    Write-Host "Make sure Docker Desktop is running" -ForegroundColor Yellow
    exit 1
}

Write-Host "✓ Infrastructure services started" -ForegroundColor Green
Write-Host ""

# Step 2: Wait for services to be healthy
Write-Host "[2/4] Waiting for services to be ready..." -ForegroundColor Yellow
Start-Sleep -Seconds 5

# Check PostgreSQL
$retries = 0
while ($retries -lt 10) {
    $result = docker exec co-ownership-postgres pg_isready -U postgres 2>&1
    if ($LASTEXITCODE -eq 0) {
        Write-Host "PostgreSQL is ready" -ForegroundColor Green
        break
    }
    $retries++
    Start-Sleep -Seconds 2
}

Write-Host ""

# Step 3: Start Backend API
Write-Host "[3/4] Starting Backend API..." -ForegroundColor Yellow
Write-Host "Backend will be available at: http://localhost:8080" -ForegroundColor Cyan

Start-Process powershell -ArgumentList "-NoExit", "-Command", @"
cd '$PWD\backend'
Write-Host '========================================' -ForegroundColor Cyan
Write-Host 'Backend API Server' -ForegroundColor Cyan
Write-Host '========================================' -ForegroundColor Cyan
Write-Host ''
Write-Host 'Starting backend...' -ForegroundColor Yellow
Write-Host 'API URL: http://localhost:8080' -ForegroundColor Cyan
Write-Host 'Health Check: http://localhost:8080/health' -ForegroundColor Cyan
Write-Host ''
cargo run --release
"@

Write-Host "✓ Backend starting in new window" -ForegroundColor Green
Write-Host ""

# Wait for backend to start
Write-Host "Waiting for backend to initialize..." -ForegroundColor Yellow
Start-Sleep -Seconds 10

# Step 4: Start Frontend
Write-Host "[4/4] Starting Frontend..." -ForegroundColor Yellow
Write-Host "Frontend will be available at: http://localhost:3000" -ForegroundColor Cyan

# Check if node_modules exists
if (-not (Test-Path "frontend\node_modules")) {
    Write-Host "Installing frontend dependencies (first time only)..." -ForegroundColor Yellow
    Set-Location frontend
    npm install
    Set-Location ..
}

Start-Process powershell -ArgumentList "-NoExit", "-Command", @"
cd '$PWD\frontend'
Write-Host '========================================' -ForegroundColor Cyan
Write-Host 'Frontend Application' -ForegroundColor Cyan
Write-Host '========================================' -ForegroundColor Cyan
Write-Host ''
Write-Host 'Starting frontend...' -ForegroundColor Yellow
Write-Host 'App URL: http://localhost:3000' -ForegroundColor Cyan
Write-Host ''
npm run dev
"@

Write-Host "Frontend starting in new window" -ForegroundColor Green
Write-Host ""

# Summary
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "All Services Started!" -ForegroundColor Green
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""
Write-Host "Service Status:" -ForegroundColor White
Write-Host "  ✓ PostgreSQL:  localhost:5432" -ForegroundColor Green
Write-Host "  ✓ Redis:       localhost:6379" -ForegroundColor Green
Write-Host "  ✓ RabbitMQ:    localhost:5672 (UI: http://localhost:15672)" -ForegroundColor Green
Write-Host "  ✓ Backend API: http://localhost:8080" -ForegroundColor Green
Write-Host "  ✓ Frontend:    http://localhost:3000" -ForegroundColor Green
Write-Host ""
Write-Host "Quick Links:" -ForegroundColor White
Write-Host "  • Frontend App:     http://localhost:3000" -ForegroundColor Cyan
Write-Host "  • Backend Health:   http://localhost:8080/health" -ForegroundColor Cyan
Write-Host "  • RabbitMQ UI:      http://localhost:15672 (user: rabbitmq, pass: rabbitmq)" -ForegroundColor Cyan
Write-Host ""
Write-Host "To stop all services:" -ForegroundColor Yellow
Write-Host "  1. Close the Backend and Frontend terminal windows (or press Ctrl+C)" -ForegroundColor White
Write-Host "  2. Run: docker compose down" -ForegroundColor White
Write-Host ""
Write-Host "To view Docker logs:" -ForegroundColor Yellow
Write-Host "  docker compose logs -f" -ForegroundColor White
Write-Host ""
Write-Host "Press any key to exit this script (services will keep running)..."
Read-Host "Press Enter to continue"
