# Check Platform Services Status

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Platform Services Status" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Check Backend API
Write-Host "Backend API (port 8080):" -ForegroundColor Yellow
try {
    $response = Invoke-WebRequest -Uri "http://localhost:8080/health" -TimeoutSec 3 -UseBasicParsing -ErrorAction Stop
    Write-Host "  Status: Running" -ForegroundColor Green
    Write-Host "  Response: $($response.Content)" -ForegroundColor Gray
} catch {
    Write-Host "  Status: Not responding" -ForegroundColor Red
    Write-Host "  Error: $($_.Exception.Message)" -ForegroundColor Gray
}

Write-Host ""

# Check Frontend
Write-Host "Frontend (port 3000):" -ForegroundColor Yellow
try {
    $response = Invoke-WebRequest -Uri "http://localhost:3000" -TimeoutSec 3 -UseBasicParsing -ErrorAction Stop
    Write-Host "  Status: Running" -ForegroundColor Green
} catch {
    Write-Host "  Status: Not responding" -ForegroundColor Red
    Write-Host "  Error: $($_.Exception.Message)" -ForegroundColor Gray
}

Write-Host ""

# Check ports
Write-Host "Port Status:" -ForegroundColor Yellow
$ports = @(
    @{Port=8080; Service="Backend API"},
    @{Port=3000; Service="Frontend"},
    @{Port=5432; Service="PostgreSQL"}
)

foreach ($portInfo in $ports) {
    $port = $portInfo.Port
    $service = $portInfo.Service
    
    $connection = Get-NetTCPConnection -LocalPort $port -ErrorAction SilentlyContinue
    if ($connection) {
        Write-Host "  Port $port ($service): In use" -ForegroundColor Green
    } else {
        Write-Host "  Port $port ($service): Not in use" -ForegroundColor Red
    }
}

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""
