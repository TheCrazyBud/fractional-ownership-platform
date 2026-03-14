# Start Multi-Instance Backend in WSL and Test All Services
# This script starts the scaled platform using Docker in WSL and tests all services

param(
    [int]$RequestsPerService = 10,
    [switch]$Verbose
)

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Multi-Instance Backend Startup & Test" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Check if WSL is available
Write-Host "Checking WSL availability..." -ForegroundColor Yellow
try {
    $wslCheck = wsl --list --quiet 2>&1
    if ($LASTEXITCODE -ne 0) {
        throw "WSL not available"
    }
    Write-Host "OK WSL is available" -ForegroundColor Green
} catch {
    Write-Host "X WSL is not available" -ForegroundColor Red
    Write-Host "  Please ensure WSL is installed and configured" -ForegroundColor Yellow
    exit 1
}

Write-Host ""

# Check if Docker is running in WSL
Write-Host "Checking Docker in WSL..." -ForegroundColor Yellow
try {
    $dockerCheck = wsl docker info 2>&1
    if ($LASTEXITCODE -ne 0) {
        Write-Host "X Docker is not running in WSL" -ForegroundColor Red
        Write-Host "  Starting Docker in WSL..." -ForegroundColor Yellow
        wsl sudo service docker start
        Start-Sleep -Seconds 5
        
        $dockerCheck = wsl docker info 2>&1
        if ($LASTEXITCODE -ne 0) {
            throw "Could not start Docker"
        }
    }
    Write-Host "OK Docker is running in WSL" -ForegroundColor Green
} catch {
    Write-Host "X Could not start Docker in WSL" -ForegroundColor Red
    Write-Host "  Please start Docker manually in WSL:" -ForegroundColor Yellow
    Write-Host "  wsl sudo service docker start" -ForegroundColor Gray
    exit 1
}

Write-Host ""

# Get the Windows path and convert to WSL path
Write-Host "Converting paths for WSL..." -ForegroundColor Yellow
$windowsPath = (Get-Location).Path
$wslPath = wsl wslpath -a "'$windowsPath'" 2>&1
Write-Host "Windows Path: $windowsPath" -ForegroundColor Gray
Write-Host "WSL Path: $wslPath" -ForegroundColor Gray
Write-Host ""

# Stop any existing containers
Write-Host "Stopping existing containers..." -ForegroundColor Yellow
wsl bash -c "cd '$wslPath' && docker-compose -f docker-compose.scaled.yml down 2>/dev/null || true"
Write-Host ""

# Start the scaled platform
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Starting Multi-Instance Platform" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

Write-Host "Building and starting services..." -ForegroundColor Yellow
Write-Host "This may take several minutes on first run..." -ForegroundColor Gray
Write-Host ""

$startCommand = @"
cd '$wslPath' && \
docker-compose -f docker-compose.scaled.yml up -d --build
"@

wsl bash -c $startCommand

if ($LASTEXITCODE -ne 0) {
    Write-Host ""
    Write-Host "X Failed to start platform" -ForegroundColor Red
    exit 1
}

Write-Host ""
Write-Host "OK Services started" -ForegroundColor Green
Write-Host ""

# Wait for services to be healthy
Write-Host "Waiting for services to be healthy..." -ForegroundColor Yellow
Write-Host ""

$maxWaitTime = 180  # 3 minutes
$waitInterval = 5
$elapsed = 0

$services = @("postgres", "redis", "rabbitmq", "backend-1", "backend-2", "backend-3", "nginx")

while ($elapsed -lt $maxWaitTime) {
    $allHealthy = $true
    
    foreach ($service in $services) {
        $healthCheck = wsl bash -c "cd '$wslPath' && docker-compose -f docker-compose.scaled.yml ps $service --format json 2>/dev/null" | ConvertFrom-Json
        
        if ($healthCheck.Health -ne "healthy" -and $healthCheck.State -ne "running") {
            $allHealthy = $false
            Write-Host "  Waiting for $service... (State: $($healthCheck.State), Health: $($healthCheck.Health))" -ForegroundColor Gray
        }
    }
    
    if ($allHealthy) {
        Write-Host ""
        Write-Host "OK All services are healthy!" -ForegroundColor Green
        break
    }
    
    Start-Sleep -Seconds $waitInterval
    $elapsed += $waitInterval
    
    if ($elapsed -ge $maxWaitTime) {
        Write-Host ""
        Write-Host "! Services did not become healthy within $maxWaitTime seconds" -ForegroundColor Yellow
        Write-Host "  Continuing with tests anyway..." -ForegroundColor Gray
    }
}

Write-Host ""

# Show running containers
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Running Containers" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

wsl bash -c "cd '$wslPath' && docker-compose -f docker-compose.scaled.yml ps"

Write-Host ""
Write-Host ""

# Wait a bit more for nginx to be fully ready
Write-Host "Waiting for load balancer to be ready..." -ForegroundColor Yellow
Start-Sleep -Seconds 10
Write-Host ""

# Test the platform
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Testing All Services" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Run the comprehensive service test
if ($Verbose) {
    .\test-all-services-multi-instance.ps1 -RequestsPerService $RequestsPerService -Verbose
} else {
    .\test-all-services-multi-instance.ps1 -RequestsPerService $RequestsPerService
}

$testExitCode = $LASTEXITCODE

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Container Logs (Last 20 lines)" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

foreach ($backend in @("backend-1", "backend-2", "backend-3")) {
    Write-Host "--- $backend ---" -ForegroundColor Yellow
    wsl bash -c "cd '$wslPath' && docker-compose -f docker-compose.scaled.yml logs --tail=20 $backend"
    Write-Host ""
}

Write-Host ""
Write-Host "========================================" -ForegroundColor Green
Write-Host "Complete!" -ForegroundColor Green
Write-Host "========================================" -ForegroundColor Green
Write-Host ""
Write-Host "Platform is running at: http://localhost:8080" -ForegroundColor Cyan
Write-Host ""
Write-Host "To view logs:" -ForegroundColor Yellow
Write-Host "  wsl bash -c 'cd $wslPath && docker-compose -f docker-compose.scaled.yml logs -f'" -ForegroundColor Gray
Write-Host ""
Write-Host "To stop the platform:" -ForegroundColor Yellow
Write-Host "  wsl bash -c 'cd $wslPath && docker-compose -f docker-compose.scaled.yml down'" -ForegroundColor Gray
Write-Host ""

exit $testExitCode
