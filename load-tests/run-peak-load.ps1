# Quick start script for running peak load test (PowerShell)

$ErrorActionPreference = "Stop"

Write-Host "==========================================" -ForegroundColor Cyan
Write-Host "Peak Load Test - Quick Start" -ForegroundColor Cyan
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
Write-Host "Concurrent Users: 500 (5x normal load)" -ForegroundColor Yellow
Write-Host "Test Duration:    15 minutes"
Write-Host "Ramp-up:          2 minutes"
Write-Host "Ramp-down:        2 minutes"
Write-Host "Total Time:       19 minutes"
Write-Host ""
Write-Host "User Behavior Mix:"
Write-Host "  - 70% Browse assets"
Write-Host "  - 20% Make investments"
Write-Host "  - 10% Check portfolio"
Write-Host ""
Write-Host "Performance Targets (Relaxed for Peak):"
Write-Host "  - Response time (p95): < 3 seconds"
Write-Host "  - Response time (p99): < 8 seconds"
Write-Host "  - Error rate:          < 2%"
Write-Host "  - Check pass rate:     > 90%"
Write-Host ""
Write-Host "⚠️  WARNING: This test simulates peak traffic!" -ForegroundColor Yellow
Write-Host "   Ensure your system has adequate resources:"
Write-Host "   - CPU: 4+ cores recommended"
Write-Host "   - RAM: 8GB+ recommended"
Write-Host "   - Database: Properly tuned connection pool"
Write-Host ""
Write-Host "==========================================" -ForegroundColor Cyan
Write-Host ""

# Create results directory if it doesn't exist
if (-not (Test-Path "results")) {
    New-Item -ItemType Directory -Path "results" | Out-Null
}

# Ask for confirmation
$start = Read-Host "Start the peak load test? (y/N)"
if ($start -ne "y" -and $start -ne "Y") {
    Write-Host "Test cancelled"
    exit 0
}

Write-Host ""
Write-Host "Starting peak load test..." -ForegroundColor Cyan
Write-Host "This will take approximately 19 minutes"
Write-Host ""

# Run the test
$timestamp = Get-Date -Format "yyyyMMdd_HHmmss"
$resultsFile = "results/peak-load-$timestamp.json"

try {
    k6 run --out "json=$resultsFile" scenarios/peak-load.js
    
    Write-Host ""
    Write-Host "==========================================" -ForegroundColor Green
    Write-Host "✅ Test completed successfully!" -ForegroundColor Green
    Write-Host "==========================================" -ForegroundColor Green
    Write-Host ""
    Write-Host "Results saved to: $resultsFile"
    Write-Host ""
    Write-Host "Next steps:"
    Write-Host "  1. Review the test results above"
    Write-Host "  2. Compare with normal load test results"
    Write-Host "  3. Check the detailed metrics in $resultsFile"
    Write-Host "  4. Analyze backend logs for any errors"
    Write-Host "  5. Review system resource usage during peak"
    Write-Host "  6. Identify any bottlenecks or performance issues"
    Write-Host "  7. If successful, proceed to stress test (task 9.4)"
    Write-Host ""
    Write-Host "Key Metrics to Review:"
    Write-Host "  - Did response times stay under thresholds?"
    Write-Host "  - Was error rate below 2%?"
    Write-Host "  - Did the system auto-scale appropriately?"
    Write-Host "  - Were there any database connection issues?"
    Write-Host "  - Did memory usage remain stable?"
    Write-Host ""
} catch {
    Write-Host ""
    Write-Host "==========================================" -ForegroundColor Red
    Write-Host "❌ Test failed or was interrupted" -ForegroundColor Red
    Write-Host "==========================================" -ForegroundColor Red
    Write-Host ""
    Write-Host "Troubleshooting:"
    Write-Host "  1. Check backend logs for errors"
    Write-Host "  2. Verify database is running and not overloaded"
    Write-Host "  3. Check system resources (CPU, memory, disk)"
    Write-Host "  4. Review database connection pool settings"
    Write-Host "  5. Check for memory leaks or resource exhaustion"
    Write-Host "  6. Review PEAK_LOAD_TEST_GUIDE.md for more help"
    Write-Host ""
    Write-Host "Common Issues:"
    Write-Host "  - Database connection pool exhausted"
    Write-Host "  - Insufficient system resources"
    Write-Host "  - Memory leaks under sustained load"
    Write-Host "  - Slow database queries"
    Write-Host "  - Network bandwidth limitations"
    Write-Host ""
    exit 1
}
