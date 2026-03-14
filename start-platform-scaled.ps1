# Start Co-Ownership Platform with Load Balancing
# Multiple backend instances behind Nginx load balancer

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Co-Ownership Platform - Scaled Deployment" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Check if Docker is running
Write-Host "Checking Docker..." -ForegroundColor Yellow
$dockerRunning = docker info 2>&1 | Out-Null
if ($LASTEXITCODE -ne 0) {
    Write-Host "X Docker is not running" -ForegroundColor Red
    Write-Host "  Please start Docker Desktop and try again" -ForegroundColor Yellow
    exit 1
}
Write-Host "OK Docker is running" -ForegroundColor Green
Write-Host ""

# Create nginx logs directory
if (!(Test-Path "nginx-logs")) {
    New-Item -ItemType Directory -Path "nginx-logs" | Out-Null
    Write-Host "OK Created nginx-logs directory" -ForegroundColor Green
}

# Stop any existing containers
Write-Host "Stopping existing containers..." -ForegroundColor Yellow
docker-compose -f docker-compose.scaled.yml down 2>&1 | Out-Null
Write-Host "OK Containers stopped" -ForegroundColor Green
Write-Host ""

# Start the scaled platform
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Starting Scaled Platform" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

Write-Host "Starting infrastructure services..." -ForegroundColor Yellow
docker-compose -f docker-compose.scaled.yml up -d postgres redis rabbitmq solana-test-validator

Write-Host ""
Write-Host "Waiting for infrastructure to be ready..." -ForegroundColor Yellow
Start-Sleep -Seconds 10

Write-Host ""
Write-Host "Building and starting backend instances..." -ForegroundColor Yellow
docker-compose -f docker-compose.scaled.yml up -d --build backend-1 backend-2 backend-3

Write-Host ""
Write-Host "Waiting for backend instances to be ready..." -ForegroundColor Yellow
Start-Sleep -Seconds 15

Write-Host ""
Write-Host "Starting Nginx load balancer..." -ForegroundColor Yellow
docker-compose -f docker-compose.scaled.yml up -d nginx

Write-Host ""
Write-Host "Waiting for load balancer to be ready..." -ForegroundColor Yellow
Start-Sleep -Seconds 5

Write-Host ""
Write-Host "========================================" -ForegroundColor Green
Write-Host "Platform Started Successfully!" -ForegroundColor Green
Write-Host "========================================" -ForegroundColor Green
Write-Host ""

# Check service status
Write-Host "Service Status:" -ForegroundColor White
Write-Host ""

$services = @(
    @{name="PostgreSQL"; container="co-ownership-postgres"; port="5432"},
    @{name="Redis"; container="co-ownership-redis"; port="6379"},
    @{name="RabbitMQ"; container="co-ownership-rabbitmq"; port="5672"},
    @{name="Solana Validator"; container="co-ownership-solana"; port="8899"},
    @{name="Backend Instance 1"; container="co-ownership-backend-1"; port="8080"},
    @{name="Backend Instance 2"; container="co-ownership-backend-2"; port="8080"},
    @{name="Backend Instance 3"; container="co-ownership-backend-3"; port="8080"},
    @{name="Nginx Load Balancer"; container="co-ownership-nginx"; port="80"}
)

foreach ($service in $services) {
    $status = docker inspect -f '{{.State.Status}}' $service.container 2>&1
    if ($status -eq "running") {
        Write-Host "  OK $($service.name)" -ForegroundColor Green
    } else {
        Write-Host "  X $($service.name) - $status" -ForegroundColor Red
    }
}

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Access Points" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""
Write-Host "Load Balanced API:" -ForegroundColor White
Write-Host "  http://localhost:8080" -ForegroundColor Cyan
Write-Host ""
Write-Host "Infrastructure:" -ForegroundColor White
Write-Host "  PostgreSQL:        localhost:5432" -ForegroundColor Gray
Write-Host "  Redis:             localhost:6379" -ForegroundColor Gray
Write-Host "  RabbitMQ UI:       http://localhost:15672" -ForegroundColor Gray
Write-Host "  Solana RPC:        http://localhost:8899" -ForegroundColor Gray
Write-Host ""
Write-Host "Monitoring:" -ForegroundColor White
Write-Host "  Nginx Status:      http://localhost:8080/nginx-status" -ForegroundColor Gray
Write-Host "  Health Check:      http://localhost:8080/health" -ForegroundColor Gray
Write-Host ""

Write-Host "========================================" -ForegroundColor Yellow
Write-Host "Load Balancing Configuration" -ForegroundColor Yellow
Write-Host "========================================" -ForegroundColor Yellow
Write-Host ""
Write-Host "Algorithm:         Least Connections" -ForegroundColor White
Write-Host "Backend Instances: 3" -ForegroundColor White
Write-Host "Max Fails:         3 per instance" -ForegroundColor White
Write-Host "Fail Timeout:      30 seconds" -ForegroundColor White
Write-Host "Rate Limiting:     100 req/s (API), 10 req/s (Auth)" -ForegroundColor White
Write-Host ""

Write-Host "========================================" -ForegroundColor Yellow
Write-Host "Useful Commands" -ForegroundColor Yellow
Write-Host "========================================" -ForegroundColor Yellow
Write-Host ""
Write-Host "View all logs:" -ForegroundColor White
Write-Host "  docker-compose -f docker-compose.scaled.yml logs -f" -ForegroundColor Gray
Write-Host ""
Write-Host "View backend logs:" -ForegroundColor White
Write-Host "  docker-compose -f docker-compose.scaled.yml logs -f backend-1 backend-2 backend-3" -ForegroundColor Gray
Write-Host ""
Write-Host "View nginx logs:" -ForegroundColor White
Write-Host "  docker-compose -f docker-compose.scaled.yml logs -f nginx" -ForegroundColor Gray
Write-Host ""
Write-Host "Scale backend instances:" -ForegroundColor White
Write-Host "  docker-compose -f docker-compose.scaled.yml up -d --scale backend-1=5" -ForegroundColor Gray
Write-Host ""
Write-Host "Stop platform:" -ForegroundColor White
Write-Host "  docker-compose -f docker-compose.scaled.yml down" -ForegroundColor Gray
Write-Host ""
Write-Host "Restart a backend instance:" -ForegroundColor White
Write-Host "  docker-compose -f docker-compose.scaled.yml restart backend-1" -ForegroundColor Gray
Write-Host ""

Write-Host "Platform is ready for load testing!" -ForegroundColor Green
Write-Host ""
