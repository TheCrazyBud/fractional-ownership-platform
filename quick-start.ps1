# Quick Start - All Services
Write-Host "Starting Co-Ownership Marketplace Platform..." -ForegroundColor Cyan
Write-Host ""

# Start Docker services
Write-Host "[1/3] Starting Docker services (PostgreSQL, Redis, RabbitMQ)..." -ForegroundColor Yellow
docker compose up -d postgres redis rabbitmq

if ($LASTEXITCODE -ne 0) {
    Write-Host "Failed to start Docker services. Make sure Docker Desktop is running." -ForegroundColor Red
    exit 1
}

Write-Host "Docker services started successfully" -ForegroundColor Green
Write-Host ""

# Wait for PostgreSQL
Write-Host "[2/3] Waiting for PostgreSQL to be ready..." -ForegroundColor Yellow
Start-Sleep -Seconds 8
Write-Host "PostgreSQL should be ready" -ForegroundColor Green
Write-Host ""

# Start Backend
Write-Host "[3/3] Starting Backend and Frontend..." -ForegroundColor Yellow
Write-Host ""

# Start backend in new window
Write-Host "Opening Backend terminal..." -ForegroundColor Cyan
Start-Process powershell -ArgumentList "-NoExit", "-Command", "cd '$PWD\backend'; Write-Host 'Backend API Server' -ForegroundColor Cyan; Write-Host 'URL: http://localhost:8080' -ForegroundColor Green; Write-Host ''; cargo run --release"

Start-Sleep -Seconds 3

# Check if frontend dependencies are installed
if (-not (Test-Path "frontend\node_modules")) {
    Write-Host "Installing frontend dependencies (first time only)..." -ForegroundColor Yellow
    Set-Location frontend
    npm install
    Set-Location ..
}

# Start frontend in new window
Write-Host "Opening Frontend terminal..." -ForegroundColor Cyan
Start-Process powershell -ArgumentList "-NoExit", "-Command", "cd '$PWD\frontend'; Write-Host 'Frontend Application' -ForegroundColor Cyan; Write-Host 'URL: http://localhost:3000' -ForegroundColor Green; Write-Host ''; npm run dev"

Write-Host ""
Write-Host "========================================" -ForegroundColor Green
Write-Host "All Services Starting!" -ForegroundColor Green
Write-Host "========================================" -ForegroundColor Green
Write-Host ""
Write-Host "Services:" -ForegroundColor White
Write-Host "  PostgreSQL:  localhost:5432" -ForegroundColor Cyan
Write-Host "  Redis:       localhost:6379" -ForegroundColor Cyan
Write-Host "  RabbitMQ:    localhost:5672" -ForegroundColor Cyan
Write-Host "  Backend API: http://localhost:8080" -ForegroundColor Cyan
Write-Host "  Frontend:    http://localhost:3000" -ForegroundColor Cyan
Write-Host ""
Write-Host "Backend and Frontend are starting in separate windows." -ForegroundColor Yellow
Write-Host "Wait 30-60 seconds for them to fully start." -ForegroundColor Yellow
Write-Host ""
Write-Host "To check status: .\check-services-status.ps1" -ForegroundColor White
Write-Host "To stop all:     .\stop-all-services.ps1" -ForegroundColor White
Write-Host ""
