# Test Load Balancing
# Sends concurrent requests to verify load distribution

param(
    [int]$Requests = 100,
    [int]$Concurrent = 10
)

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Load Balancing Test" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""
Write-Host "Configuration:" -ForegroundColor Yellow
Write-Host "  Total Requests: $Requests" -ForegroundColor White
Write-Host "  Concurrent:     $Concurrent" -ForegroundColor White
Write-Host ""

# Check if the platform is running
Write-Host "Checking platform status..." -ForegroundColor Yellow
try {
    $response = Invoke-WebRequest -Uri "http://localhost:8080/health" -UseBasicParsing -TimeoutSec 5
    if ($response.StatusCode -eq 200) {
        Write-Host "OK Platform is running" -ForegroundColor Green
    }
} catch {
    Write-Host "X Platform is not responding" -ForegroundColor Red
    Write-Host "  Please start the platform first:" -ForegroundColor Yellow
    Write-Host "  .\start-platform-scaled.ps1" -ForegroundColor Gray
    exit 1
}

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Running Load Test" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Create a job script block
$scriptBlock = {
    param($url, $requestId)
    
    try {
        $response = Invoke-WebRequest -Uri $url -UseBasicParsing -TimeoutSec 10
        return @{
            Success = $true
            StatusCode = $response.StatusCode
            ResponseTime = $response.Headers['X-Response-Time']
            Backend = $response.Headers['X-Backend-Instance']
            RequestId = $requestId
        }
    } catch {
        return @{
            Success = $false
            Error = $_.Exception.Message
            RequestId = $requestId
        }
    }
}

# Track results
$results = @()
$jobs = @()
$startTime = Get-Date

Write-Host "Sending $Requests requests with $Concurrent concurrent connections..." -ForegroundColor Yellow
Write-Host ""

# Send requests in batches
for ($i = 0; $i -lt $Requests; $i++) {
    # Start a new job
    $job = Start-Job -ScriptBlock $scriptBlock -ArgumentList "http://localhost:8080/health", $i
    $jobs += $job
    
    # Wait if we've reached the concurrent limit
    if ($jobs.Count -ge $Concurrent) {
        $completed = Wait-Job -Job $jobs -Any
        $result = Receive-Job -Job $completed
        $results += $result
        $jobs = $jobs | Where-Object { $_.Id -ne $completed.Id }
        Remove-Job -Job $completed
        
        # Progress indicator
        $progress = [math]::Round(($results.Count / $Requests) * 100, 1)
        Write-Host "`rProgress: $progress% ($($results.Count)/$Requests)" -NoNewline -ForegroundColor Cyan
    }
}

# Wait for remaining jobs
Write-Host ""
Write-Host "Waiting for remaining requests..." -ForegroundColor Yellow
foreach ($job in $jobs) {
    Wait-Job -Job $job | Out-Null
    $result = Receive-Job -Job $job
    $results += $result
    Remove-Job -Job $job
}

$endTime = Get-Date
$duration = ($endTime - $startTime).TotalSeconds

Write-Host ""
Write-Host "========================================" -ForegroundColor Green
Write-Host "Test Complete!" -ForegroundColor Green
Write-Host "========================================" -ForegroundColor Green
Write-Host ""

# Analyze results
$successful = ($results | Where-Object { $_.Success -eq $true }).Count
$failed = ($results | Where-Object { $_.Success -eq $false }).Count
$successRate = [math]::Round(($successful / $results.Count) * 100, 2)

Write-Host "Results Summary:" -ForegroundColor Yellow
Write-Host ""
Write-Host "Total Requests:    $($results.Count)" -ForegroundColor White
Write-Host "Successful:        $successful" -ForegroundColor Green
Write-Host "Failed:            $failed" -ForegroundColor $(if ($failed -gt 0) { "Red" } else { "Green" })
Write-Host "Success Rate:      $successRate%" -ForegroundColor White
Write-Host "Total Duration:    $([math]::Round($duration, 2)) seconds" -ForegroundColor White
Write-Host "Requests/Second:   $([math]::Round($results.Count / $duration, 2))" -ForegroundColor White
Write-Host ""

# Backend distribution
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Load Distribution" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

$backendCounts = $results | Where-Object { $_.Success -eq $true } | 
    Group-Object -Property Backend | 
    Select-Object Name, Count

if ($backendCounts) {
    foreach ($backend in $backendCounts) {
        $percentage = [math]::Round(($backend.Count / $successful) * 100, 2)
        Write-Host "$($backend.Name): " -NoNewline -ForegroundColor Yellow
        Write-Host "$($backend.Count) requests ($percentage%)" -ForegroundColor White
    }
} else {
    Write-Host "No backend distribution data available" -ForegroundColor Gray
}

Write-Host ""
Write-Host "========================================" -ForegroundColor Yellow
Write-Host "Performance Metrics" -ForegroundColor Yellow
Write-Host "========================================" -ForegroundColor Yellow
Write-Host ""

if ($successful -gt 0) {
    $avgResponseTime = ($results | Where-Object { $_.Success -eq $true } | 
        Measure-Object -Property ResponseTime -Average).Average
    
    if ($avgResponseTime) {
        Write-Host "Average Response Time: $([math]::Round($avgResponseTime, 2)) ms" -ForegroundColor White
    }
}

Write-Host ""
Write-Host "Test completed successfully!" -ForegroundColor Green
Write-Host ""
