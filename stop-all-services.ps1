# Stop All Services - Co-Ownership Marketplace Platform

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Stopping All Platform Services" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Stop Docker services
Write-Host "Stopping Docker services..." -ForegroundColor Yellow
docker compose down

if ($LASTEXITCODE -eq 0) {
    Write-Host "✓ Docker services stopped" -ForegroundColor Green
} else {
    Write-Host "⚠ Failed to stop Docker services (they may not be running)" -ForegroundColor Yellow
}

Write-Host ""

# Kill processes on specific ports
Write-Host "Checking for processes on application ports..." -ForegroundColor Yellow

$ports = @(8080, 3000)

foreach ($port in $ports) {
    $connections = Get-NetTCPConnection -LocalPort $port -ErrorAction SilentlyContinue
    
    if ($connections) {
        foreach ($conn in $connections) {
            $processId = $conn.OwningProcess
            try {
                $process = Get-Process -Id $processId -ErrorAction Stop
                Write-Host "  Stopping process on port $port (PID: $processId, Name: $($process.Name))..." -ForegroundColor Yellow
                Stop-Process -Id $processId -Force
                Write-Host "  ✓ Process stopped" -ForegroundColor Green
            } catch {
                Write-Host "  ⚠ Could not stop process $processId" -ForegroundColor Yellow
            }
        }
    } else {
        Write-Host "  ✓ Port $port is free" -ForegroundColor Green
    }
}

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "All Services Stopped" -ForegroundColor Green
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""
Write-Host "Note: If you have Backend or Frontend running in separate terminal windows," -ForegroundColor Yellow
Write-Host "please close those windows manually or press Ctrl+C in each." -ForegroundColor Yellow
Write-Host ""
