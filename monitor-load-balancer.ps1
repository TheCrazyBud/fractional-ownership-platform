# Monitor Load Balancer Performance
# Shows real-time statistics for backend instances

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Load Balancer Monitor" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

function Get-ContainerStats {
    param($containerName)
    
    $stats = docker stats $containerName --no-stream --format "{{.CPUPerc}},{{.MemUsage}},{{.NetIO}}" 2>&1
    if ($LASTEXITCODE -eq 0) {
        $parts = $stats -split ','
        return @{
            CPU = $parts[0]
            Memory = $parts[1]
            Network = $parts[2]
        }
    }
    return $null
}

function Get-NginxStats {
    try {
        $response = Invoke-WebRequest -Uri "http://localhost:8080/nginx-status" -UseBasicParsing -TimeoutSec 2
        return $response.Content
    } catch {
        return "Unable to fetch Nginx stats"
    }
}

function Get-BackendHealth {
    param($port)
    
    try {
        $response = Invoke-WebRequest -Uri "http://localhost:$port/health" -UseBasicParsing -TimeoutSec 2
        if ($response.StatusCode -eq 200) {
            return "Healthy"
        }
    } catch {
        return "Unhealthy"
    }
    return "Unknown"
}

# Main monitoring loop
$iteration = 0
while ($true) {
    Clear-Host
    
    Write-Host "========================================" -ForegroundColor Cyan
    Write-Host "Load Balancer Monitor - Iteration $iteration" -ForegroundColor Cyan
    Write-Host "Time: $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss')" -ForegroundColor Gray
    Write-Host "========================================" -ForegroundColor Cyan
    Write-Host ""
    
    # Nginx Stats
    Write-Host "Nginx Load Balancer Status:" -ForegroundColor Yellow
    Write-Host ""
    $nginxStats = Get-NginxStats
    Write-Host $nginxStats -ForegroundColor White
    Write-Host ""
    
    # Backend Instances
    Write-Host "========================================" -ForegroundColor Cyan
    Write-Host "Backend Instances" -ForegroundColor Cyan
    Write-Host "========================================" -ForegroundColor Cyan
    Write-Host ""
    
    $backends = @(
        @{name="Backend 1"; container="co-ownership-backend-1"},
        @{name="Backend 2"; container="co-ownership-backend-2"},
        @{name="Backend 3"; container="co-ownership-backend-3"}
    )
    
    foreach ($backend in $backends) {
        Write-Host "$($backend.name):" -ForegroundColor Yellow
        
        # Container status
        $status = docker inspect -f '{{.State.Status}}' $backend.container 2>&1
        if ($status -eq "running") {
            Write-Host "  Status:  " -NoNewline -ForegroundColor Gray
            Write-Host "Running" -ForegroundColor Green
            
            # Get stats
            $stats = Get-ContainerStats $backend.container
            if ($stats) {
                Write-Host "  CPU:     $($stats.CPU)" -ForegroundColor Gray
                Write-Host "  Memory:  $($stats.Memory)" -ForegroundColor Gray
                Write-Host "  Network: $($stats.Network)" -ForegroundColor Gray
            }
        } else {
            Write-Host "  Status:  " -NoNewline -ForegroundColor Gray
            Write-Host "$status" -ForegroundColor Red
        }
        Write-Host ""
    }
    
    # Infrastructure Services
    Write-Host "========================================" -ForegroundColor Cyan
    Write-Host "Infrastructure Services" -ForegroundColor Cyan
    Write-Host "========================================" -ForegroundColor Cyan
    Write-Host ""
    
    $infrastructure = @(
        @{name="PostgreSQL"; container="co-ownership-postgres"},
        @{name="Redis"; container="co-ownership-redis"},
        @{name="RabbitMQ"; container="co-ownership-rabbitmq"}
    )
    
    foreach ($service in $infrastructure) {
        $status = docker inspect -f '{{.State.Status}}' $service.container 2>&1
        Write-Host "$($service.name): " -NoNewline -ForegroundColor Gray
        if ($status -eq "running") {
            Write-Host "Running" -ForegroundColor Green
        } else {
            Write-Host "$status" -ForegroundColor Red
        }
    }
    
    Write-Host ""
    Write-Host "========================================" -ForegroundColor Yellow
    Write-Host "Press Ctrl+C to exit" -ForegroundColor Yellow
    Write-Host "Refreshing in 5 seconds..." -ForegroundColor Gray
    Write-Host "========================================" -ForegroundColor Yellow
    
    Start-Sleep -Seconds 5
    $iteration++
}
