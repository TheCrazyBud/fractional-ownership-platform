# Build and Start Multi-Instance Backend
# This script builds the backend locally first, then starts Docker containers

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Multi-Instance Backend Build & Start" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Step 1: Build backend locally
Write-Host "[1/4] Building Rust backend locally..." -ForegroundColor Yellow
Push-Location backend
$buildResult = cargo build --release 2>&1
$buildExitCode = $LASTEXITCODE
Pop-Location

if ($buildExitCode -ne 0) {
    Write-Host "❌ Backend build failed!" -ForegroundColor Red
    Write-Host $buildResult
    exit 1
}

Write-Host "✅ Backend built successfully" -ForegroundColor Green
Write-Host ""

# Step 2: Update docker-compose to use prebuilt binary
Write-Host "[2/4] Preparing Docker configuration..." -ForegroundColor Yellow

# Create a temporary docker-compose file that uses the prebuilt binary
$dockerComposeContent = Get-Content docker-compose.scaled.yml -Raw
$dockerComposeContent = $dockerComposeContent -replace 'dockerfile: Dockerfile', 'dockerfile: Dockerfile.prebuilt'
$dockerComposeContent | Set-Content docker-compose.scaled.prebuilt.yml

Write-Host "✅ Docker configuration ready" -ForegroundColor Green
Write-Host ""

# Step 3: Start services in WSL
Write-Host "[3/4] Starting multi-instance platform in WSL..." -ForegroundColor Yellow
wsl bash -c "cd '/mnt/d/Fractional Ownership' && docker-compose -f docker-compose.scaled.prebuilt.yml up -d"

if ($LASTEXITCODE -ne 0) {
    Write-Host "❌ Failed to start Docker services!" -ForegroundColor Red
    exit 1
}

Write-Host "✅ Services started" -ForegroundColor Green
Write-Host ""

# Step 4: Wait for services to be healthy
Write-Host "[4/4] Waiting for services to be healthy..." -ForegroundColor Yellow
Start-Sleep -Seconds 10

# Check service status
Write-Host ""
Write-Host "Service Status:" -ForegroundColor Cyan
wsl bash -c "cd '/mnt/d/Fractional Ownership' && docker-compose -f docker-compose.scaled.prebuilt.yml ps"

Write-Host ""
Write-Host "========================================" -ForegroundColor Green
Write-Host "✅ Multi-Instance Platform Started!" -ForegroundColor Green
Write-Host "========================================" -ForegroundColor Green
Write-Host ""
Write-Host "Services running:" -ForegroundColor Cyan
Write-Host "  • Nginx Load Balancer: http://localhost:8080" -ForegroundColor White
Write-Host "  • Backend Instance 1: (internal)" -ForegroundColor White
Write-Host "  • Backend Instance 2: (internal)" -ForegroundColor White
Write-Host "  • Backend Instance 3: (internal)" -ForegroundColor White
Write-Host "  • PostgreSQL: localhost:5432" -ForegroundColor White
Write-Host "  • Redis: localhost:6379" -ForegroundColor White
Write-Host "  • RabbitMQ: localhost:5672 (Management: http://localhost:15672)" -ForegroundColor White
Write-Host ""
Write-Host "Next steps:" -ForegroundColor Yellow
Write-Host "  1. Test services: .\test-all-services-multi-instance.ps1" -ForegroundColor White
Write-Host "  2. Monitor load balancer: .\monitor-load-balancer.ps1" -ForegroundColor White
Write-Host "  3. View logs: wsl bash -c `"cd '/mnt/d/Fractional Ownership' && docker-compose -f docker-compose.scaled.prebuilt.yml logs -f`"" -ForegroundColor White
Write-Host ""
