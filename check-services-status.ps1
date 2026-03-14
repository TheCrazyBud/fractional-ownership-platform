# Check Status of All Platform Services

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Platform Services Status Check" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Check Docker services
Write-Host "Docker Services:" -ForegroundColor Yellow
Write-Host ""

$dockerServices = @("co-ownership-postgres", "co-ownership-redis", "co-ownership-rabbitmq")

foreach ($service in $dockerServices) {
    try {
        $status = docker inspect -f '{{.State.Status}}' $service 2>$null
        if ($status -eq "running") {
            Write-Host "  ✓ $service : Running" -ForegroundColor Green
        } else {
            Write-Host "  ✗ $service : $status" -ForegroundColor Red
        }
    } catch {
        Write-Host "  ✗ $service : Not found" -ForegroundColor Red
    }
}

Write-Host ""

# Check Backend API
Write-Host "Backend API:" -ForegroundColor Yellow
try {
    $response = Invoke-WebRequest -Uri "http://localhost:8080/health" -TimeoutSec 2 -UseBasicParsing
    if ($response.StatusCode -eq 200) {
        Write-Host "  ✓ Backend API (port 8080): Running" -ForegroundColor Green
        Write-Host "    Response: $($response.Content)" -ForegroundColor Gray
    }
} catch {
    Write-Host "  ✗ Backend API (port 8080): Not responding" -ForegroundColor Red
}

Write-Host ""

# Check Frontend
Write-Host "Frontend:" -ForegroundColor Yellow
try {
    $response = Invoke-WebRequest -Uri "http://localhost:3000" -TimeoutSec 2 -UseBasicParsing
    if ($response.StatusCode -eq 200) {
        Write-Host "  ✓ Frontend (port 3000): Running" -ForegroundColor Green
    }
} catch {
    Write-Host "  ✗ Frontend (port 3000): Not responding" -ForegroundColor Red
}

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan

# Check ports
Write-Host ""
Write-Host "Port Status:" -ForegroundColor Yellow
$ports = @(
    @{Port=5432; Service="PostgreSQL"},
    @{Port=6379; Service="Redis"},
    @{Port=5672; Service="RabbitMQ"},
    @{Port=15672; Service="RabbitMQ UI"},
    @{Port=8080; Service="Backend API"},
    @{Port=3000; Service="Frontend"}
)

foreach ($portInfo in $ports) {
    $port = $portInfo.Port
    $service = $portInfo.Service
    
    $connection = Get-NetTCPConnection -LocalPort $port -ErrorAction SilentlyContinue
    if ($connection) {
        Write-Host "  ✓ Port $port ($service): In use" -ForegroundColor Green
    } else {
        Write-Host "  ✗ Port $port ($service): Not in use" -ForegroundColor Red
    }
}

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""
