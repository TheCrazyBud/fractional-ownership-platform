# Test All Services Across Multiple Backend Instances
# Comprehensive service testing for scaled deployment

param(
    [string]$BaseUrl = "http://localhost:8080",
    [int]$RequestsPerService = 10,
    [switch]$Verbose
)

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Multi-Instance Service Testing" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Service endpoints to test
$services = @(
    @{ Name = "Health Check"; Endpoint = "/health"; Method = "GET"; ExpectedStatus = 200 }
    @{ Name = "User Registration"; Endpoint = "/api/users/register"; Method = "POST"; ExpectedStatus = 201; Body = @{ email = "test@example.com"; password = "Test123!@#"; wallet_address = "TestWallet123" } }
    @{ Name = "User Login"; Endpoint = "/api/auth/login"; Method = "POST"; ExpectedStatus = 200; Body = @{ email = "test@example.com"; password = "Test123!@#" } }
    @{ Name = "Asset Listing"; Endpoint = "/api/assets"; Method = "GET"; ExpectedStatus = 200 }
    @{ Name = "Market Orders"; Endpoint = "/api/market/orders"; Method = "GET"; ExpectedStatus = 200 }
    @{ Name = "Governance Proposals"; Endpoint = "/api/governance/proposals"; Method = "GET"; ExpectedStatus = 200 }
    @{ Name = "User Profile"; Endpoint = "/api/users/profile"; Method = "GET"; ExpectedStatus = 200 }
    @{ Name = "Compliance Status"; Endpoint = "/api/compliance/status"; Method = "GET"; ExpectedStatus = 200 }
    @{ Name = "Revenue Distribution"; Endpoint = "/api/revenue/distributions"; Method = "GET"; ExpectedStatus = 200 }
    @{ Name = "Booking Schedule"; Endpoint = "/api/bookings"; Method = "GET"; ExpectedStatus = 200 }
    @{ Name = "Damage Reports"; Endpoint = "/api/damage/reports"; Method = "GET"; ExpectedStatus = 200 }
    @{ Name = "Notifications"; Endpoint = "/api/notifications"; Method = "GET"; ExpectedStatus = 200 }
)

# Check if platform is running
Write-Host "Checking platform availability..." -ForegroundColor Yellow
try {
    $response = Invoke-WebRequest -Uri "$BaseUrl/health" -UseBasicParsing -TimeoutSec 5 -ErrorAction Stop
    Write-Host "OK Platform is responding" -ForegroundColor Green
    Write-Host ""
} catch {
    Write-Host "X Platform is not responding at $BaseUrl" -ForegroundColor Red
    Write-Host ""
    Write-Host "To start the multi-instance platform:" -ForegroundColor Yellow
    Write-Host "  1. Ensure Docker Desktop is running" -ForegroundColor Gray
    Write-Host "  2. Run: .\start-platform-scaled.ps1" -ForegroundColor Gray
    Write-Host ""
    exit 1
}

# Test results storage
$allResults = @()
$backendDistribution = @{}

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Testing Services" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

foreach ($service in $services) {
    Write-Host "Testing: $($service.Name)" -ForegroundColor Yellow
    
    $serviceResults = @{
        ServiceName = $service.Name
        TotalRequests = $RequestsPerService
        Successful = 0
        Failed = 0
        BackendInstances = @{}
        Errors = @()
        ResponseTimes = @()
    }
    
    for ($i = 0; $i -lt $RequestsPerService; $i++) {
        try {
            $url = "$BaseUrl$($service.Endpoint)"
            $startTime = Get-Date
            
            if ($service.Method -eq "POST" -and $service.Body) {
                $body = $service.Body | ConvertTo-Json
                $response = Invoke-WebRequest -Uri $url -Method POST -Body $body -ContentType "application/json" -UseBasicParsing -TimeoutSec 10 -ErrorAction Stop
            } else {
                $response = Invoke-WebRequest -Uri $url -Method $service.Method -UseBasicParsing -TimeoutSec 10 -ErrorAction Stop
            }
            
            $endTime = Get-Date
            $responseTime = ($endTime - $startTime).TotalMilliseconds
            
            # Track backend instance
            $backendInstance = $response.Headers['X-Backend-Instance']
            if (-not $backendInstance) {
                $backendInstance = "unknown"
            }
            
            if (-not $serviceResults.BackendInstances.ContainsKey($backendInstance)) {
                $serviceResults.BackendInstances[$backendInstance] = 0
            }
            $serviceResults.BackendInstances[$backendInstance]++
            
            if (-not $backendDistribution.ContainsKey($backendInstance)) {
                $backendDistribution[$backendInstance] = 0
            }
            $backendDistribution[$backendInstance]++
            
            $serviceResults.ResponseTimes += $responseTime
            
            # Check if status code matches expected
            if ($response.StatusCode -eq $service.ExpectedStatus -or $response.StatusCode -in @(200, 201, 204)) {
                $serviceResults.Successful++
                if ($Verbose) {
                    Write-Host "  Request $($i+1): OK (${responseTime}ms, Backend: $backendInstance)" -ForegroundColor Green
                }
            } else {
                $serviceResults.Failed++
                $serviceResults.Errors += "Unexpected status code: $($response.StatusCode)"
                if ($Verbose) {
                    Write-Host "  Request $($i+1): Unexpected status $($response.StatusCode)" -ForegroundColor Yellow
                }
            }
            
        } catch {
            $serviceResults.Failed++
            $errorMsg = $_.Exception.Message
            $serviceResults.Errors += $errorMsg
            
            if ($Verbose) {
                Write-Host "  Request $($i+1): FAILED - $errorMsg" -ForegroundColor Red
            }
        }
        
        # Small delay between requests
        Start-Sleep -Milliseconds 100
    }
    
    # Calculate statistics
    $successRate = [math]::Round(($serviceResults.Successful / $serviceResults.TotalRequests) * 100, 2)
    $avgResponseTime = if ($serviceResults.ResponseTimes.Count -gt 0) {
        [math]::Round(($serviceResults.ResponseTimes | Measure-Object -Average).Average, 2)
    } else { 0 }
    
    # Display results
    Write-Host "  Results: " -NoNewline -ForegroundColor White
    if ($serviceResults.Successful -eq $serviceResults.TotalRequests) {
        Write-Host "OK $($serviceResults.Successful)/$($serviceResults.TotalRequests) successful" -ForegroundColor Green
    } elseif ($serviceResults.Successful -gt 0) {
        Write-Host "PARTIAL $($serviceResults.Successful)/$($serviceResults.TotalRequests) successful" -ForegroundColor Yellow
    } else {
        Write-Host "FAILED All requests failed" -ForegroundColor Red
    }
    
    Write-Host "  Success Rate: $successRate%" -ForegroundColor White
    Write-Host "  Avg Response Time: ${avgResponseTime}ms" -ForegroundColor White
    
    # Show backend distribution for this service
    if ($serviceResults.BackendInstances.Count -gt 0) {
        Write-Host "  Backend Distribution:" -ForegroundColor Cyan
        foreach ($backend in $serviceResults.BackendInstances.Keys) {
            $count = $serviceResults.BackendInstances[$backend]
            $percentage = [math]::Round(($count / $serviceResults.Successful) * 100, 1)
            Write-Host "    - $backend : $count requests ($percentage%)" -ForegroundColor Gray
        }
    }
    
    # Show errors if any
    if ($serviceResults.Errors.Count -gt 0 -and $Verbose) {
        Write-Host "  Errors:" -ForegroundColor Red
        $serviceResults.Errors | Select-Object -Unique | ForEach-Object {
            Write-Host "    - $_" -ForegroundColor Gray
        }
    }
    
    Write-Host ""
    $allResults += $serviceResults
}

# Overall summary
Write-Host "========================================" -ForegroundColor Green
Write-Host "Test Summary" -ForegroundColor Green
Write-Host "========================================" -ForegroundColor Green
Write-Host ""

$totalRequests = ($allResults | Measure-Object -Property TotalRequests -Sum).Sum
$totalSuccessful = ($allResults | Measure-Object -Property Successful -Sum).Sum
$totalFailed = ($allResults | Measure-Object -Property Failed -Sum).Sum
$overallSuccessRate = [math]::Round(($totalSuccessful / $totalRequests) * 100, 2)

Write-Host "Total Services Tested: $($services.Count)" -ForegroundColor White
Write-Host "Total Requests: $totalRequests" -ForegroundColor White
Write-Host "Successful: $totalSuccessful" -ForegroundColor Green
Write-Host "Failed: $totalFailed" -ForegroundColor $(if ($totalFailed -gt 0) { "Red" } else { "Green" })
Write-Host "Overall Success Rate: $overallSuccessRate%" -ForegroundColor White
Write-Host ""

# Backend distribution summary
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Overall Backend Distribution" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

if ($backendDistribution.Count -gt 0) {
    foreach ($backend in $backendDistribution.Keys | Sort-Object) {
        $count = $backendDistribution[$backend]
        $percentage = [math]::Round(($count / $totalSuccessful) * 100, 2)
        Write-Host "$backend : " -NoNewline -ForegroundColor Yellow
        Write-Host "$count requests ($percentage%)" -ForegroundColor White
    }
} else {
    Write-Host "No backend distribution data available" -ForegroundColor Gray
}

Write-Host ""

# Service-by-service summary
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Service-by-Service Results" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

foreach ($result in $allResults) {
    $status = if ($result.Successful -eq $result.TotalRequests) {
        "OK"
    } elseif ($result.Successful -gt 0) {
        "PARTIAL"
    } else {
        "FAILED"
    }
    
    $color = switch ($status) {
        "OK" { "Green" }
        "PARTIAL" { "Yellow" }
        "FAILED" { "Red" }
    }
    
    Write-Host "$($result.ServiceName): " -NoNewline -ForegroundColor White
    Write-Host "$status ($($result.Successful)/$($result.TotalRequests))" -ForegroundColor $color
}

Write-Host ""
Write-Host "========================================" -ForegroundColor Green
Write-Host "Testing Complete!" -ForegroundColor Green
Write-Host "========================================" -ForegroundColor Green
Write-Host ""

# Exit with appropriate code
if ($totalFailed -eq 0) {
    exit 0
} else {
    exit 1
}
