# Quick Service Test - Tests services if platform is already running
# This script tests all backend services without starting Docker

param(
    [string]$BaseUrl = "http://localhost:8080",
    [int]$RequestsPerService = 5
)

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Quick Service Test" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Check if platform is running
Write-Host "Checking if platform is running at $BaseUrl..." -ForegroundColor Yellow
try {
    $response = Invoke-WebRequest -Uri "$BaseUrl/health" -UseBasicParsing -TimeoutSec 5 -ErrorAction Stop
    Write-Host "OK Platform is responding" -ForegroundColor Green
    Write-Host ""
} catch {
    Write-Host "X Platform is not running" -ForegroundColor Red
    Write-Host ""
    Write-Host "The platform needs to be started first." -ForegroundColor Yellow
    Write-Host ""
    Write-Host "Options:" -ForegroundColor Cyan
    Write-Host "  1. Start with Docker (multi-instance):" -ForegroundColor White
    Write-Host "     wsl bash -c 'cd /mnt/d/Fractional\ Ownership && docker-compose -f docker-compose.scaled.yml up -d'" -ForegroundColor Gray
    Write-Host ""
    Write-Host "  2. Start single instance (if compiled):" -ForegroundColor White
    Write-Host "     cd backend && cargo run --release" -ForegroundColor Gray
    Write-Host ""
    Write-Host "Note: Docker build takes 10-15 minutes on first run" -ForegroundColor Yellow
    Write-Host ""
    exit 1
}

# Run the comprehensive test
.\test-all-services-multi-instance.ps1 -BaseUrl $BaseUrl -RequestsPerService $RequestsPerService -Verbose
