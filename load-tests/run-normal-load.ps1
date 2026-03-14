# Quick start script for running normal load test (PowerShell)

$ErrorActionPreference = "Stop"

Write-Host "==========================================" -ForegroundColor Cyan
Write-Host "Normal Load Test - Quick Start" -ForegroundColor Cyan
Write-Host "==========================================" -ForegroundColor Cyan
Write-Host ""

# Check if k6 is installed
try {
    $k6Version = k6 version 2>&1
    Write-Host "✅ k6 is installed ($k6Version)" -ForegroundColor Green
} catch {
    Write-Host "❌ k6 is not installed" -ForegroundColor Red
    Write-Host ""
    Write-Host "Please install k6:"
    Write-Host "  Windows: choco install k6"
    Write-Host "  Or download from: https://k6.io/docs/getting-started/installation/"
    exit 1
}

Write-Host ""

# Check if backend is running
$baseUrl = if ($env:BASE_URL) { $env:BASE_URL } else { "http://localhost:8080" }
Write-Host "Checking backend service at $baseUrl..."

try {
    $response = Invoke-WebRequest -Uri "$baseUrl/health" -Method Get -TimeoutSec 5 -ErrorAction Stop
    Write-Host "✅ Backend service is running" -ForegroundColor Green
} catch {
    Write-Host "⚠️  Backend service is not responding at $baseUrl" -ForegroundColor Yellow
    Write-Host "   Make sure the backend is running before starting the test"
    Write-Host ""
    $continue = Read-Host "Continue anyway? (y/N)"
    if ($continue -ne "y" -and $continue -ne "Y") {
        exit 1
    }
}

Write-Host ""
Write-Host "==========================================" -ForegroundColor Cyan
Write-Host "Test Configuration" -ForegroundColor Cyan
Write-Host "==========================================" -ForegroundColor Cyan
Write-Host "Concurrent Users: 100"
Write-Host "Test Duration:    30 minutes"
Write-Host "Ramp-up:          5 minutes"
Write-Host "Ramp-down:        5 minutes"
Write-Host "Total Time:       40 minutes"
Write-Host ""
Write-Host "User Behavior Mix:"
Write-Host "  - 70% Browse assets"
Write-Host "  - 20% Make investments"
Write-Host "  - 10% Check portfolio"
Write-Host ""
Write-Host "Performance Targets:"
Write-Host "  - Response time (p95): < 2 seconds"
Write-Host "  - Response time (p99): < 5 seconds"
Write-Host "  - Error rate:          < 1%"
Write-Host "  - Check pass rate:     > 95%"
Write-Host ""
Write-Host "==========================================" -ForegroundColor Cyan
Write-Host ""

# Create results directory if it doesn't exist
if (-not (Test-Path "results")) {
    New-Item -ItemType Directory -Path "results" | Out-Null
}

# Ask for confirmation
$start = Read-Host "Start the normal load test? (y/N)"
if ($start -ne "y" -and $start -ne "Y") {
    Write-Host "Test cancelled"
    exit 0
}

Write-Host ""
Write-Host "Starting normal load test..." -ForegroundColor Cyan
Write-Host "This will take approximately 40 minutes"
Write-Host ""

# Run the test
$timestamp = Get-Date -Format "yyyyMMdd_HHmmss"
$resultsFile = "results/normal-load-$timestamp.json"

try {
    k6 run --out "json=$resultsFile" scenarios/normal-load.js
    
    Write-Host ""
    Write-Host "==========================================" -ForegroundColor Green
    Write-Host "✅ Test completed successfully!" -ForegroundColor Green
    Write-Host "==========================================" -ForegroundColor Green
    Write-Host ""
    Write-Host "Results saved to: $resultsFile"
    Write-Host ""
    Write-Host "Next steps:"
    Write-Host "  1. Review the test results above"
    Write-Host "  2. Check the detailed metrics in $resultsFile"
    Write-Host "  3. Analyze backend logs for any errors"
    Write-Host "  4. Review system resource usage"
    Write-Host "  5. If successful, proceed to peak load test (task 9.3)"
    Write-Host ""
} catch {
    Write-Host ""
    Write-Host "==========================================" -ForegroundColor Red
    Write-Host "❌ Test failed or was interrupted" -ForegroundColor Red
    Write-Host "==========================================" -ForegroundColor Red
    Write-Host ""
    Write-Host "Troubleshooting:"
    Write-Host "  1. Check backend logs for errors"
    Write-Host "  2. Verify database is running"
    Write-Host "  3. Check system resources (CPU, memory, disk)"
    Write-Host "  4. Review NORMAL_LOAD_TEST_GUIDE.md for more help"
    Write-Host ""
    exit 1
}
