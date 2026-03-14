# Endurance Test Runner Script (PowerShell)
# Runs 24-hour endurance test with 50 concurrent users
# Monitors for memory leaks, connection leaks, and long-term stability

$ErrorActionPreference = "Stop"

Write-Host "=========================================" -ForegroundColor Cyan
Write-Host "24-HOUR ENDURANCE TEST" -ForegroundColor Cyan
Write-Host "=========================================" -ForegroundColor Cyan
Write-Host ""
Write-Host "This test will run for 24 hours with 50 concurrent users"
Write-Host "to detect memory leaks, connection leaks, and stability issues."
Write-Host ""
Write-Host "Test Configuration:"
Write-Host "  - Duration: 24 hours"
Write-Host "  - Concurrent Users: 50"
Write-Host "  - Ramp-up: 5 minutes"
Write-Host "  - Ramp-down: 5 minutes"
Write-Host ""
Write-Host "Monitoring:"
Write-Host "  - Memory leak indicators"
Write-Host "  - Database connection pool utilization"
Write-Host "  - Long-running requests (>10s)"
Write-Host "  - Timeout errors"
Write-Host "  - Response time degradation"
Write-Host ""
Write-Host "WARNING: This test will run for 24 hours!" -ForegroundColor Yellow
Write-Host "Make sure you have:"
Write-Host "  1. Sufficient system resources"
Write-Host "  2. Monitoring in place (Datadog, Grafana, etc.)"
Write-Host "  3. Alerting configured for critical issues"
Write-Host "  4. Someone on-call to respond to issues"
Write-Host ""

$confirm = Read-Host "Are you sure you want to start the 24-hour test? (yes/no)"

if ($confirm -ne "yes") {
    Write-Host "Test cancelled." -ForegroundColor Yellow
    exit 0
}

Write-Host ""
Write-Host "Starting endurance test..." -ForegroundColor Green
Write-Host "Test will complete in approximately 24 hours"
Write-Host ""

# Check if k6 is installed
try {
    $k6Version = k6 version 2>&1
    Write-Host "k6 found: $k6Version" -ForegroundColor Green
} catch {
    Write-Host "Error: k6 is not installed" -ForegroundColor Red
    Write-Host "Install k6: https://k6.io/docs/getting-started/installation/" -ForegroundColor Yellow
    Write-Host "  Windows: choco install k6" -ForegroundColor Yellow
    exit 1
}

# Set environment variables
if (-not $env:BASE_URL) {
    $env:BASE_URL = "http://localhost:8080"
}
if (-not $env:FRONTEND_URL) {
    $env:FRONTEND_URL = "http://localhost:3000"
}

Write-Host "Configuration:"
Write-Host "  Base URL: $env:BASE_URL"
Write-Host "  Frontend URL: $env:FRONTEND_URL"
Write-Host ""

# Create results directory
$timestamp = Get-Date -Format "yyyyMMdd-HHmmss"
$resultsDir = "results/endurance-$timestamp"
New-Item -ItemType Directory -Force -Path $resultsDir | Out-Null

Write-Host "Results will be saved to: $resultsDir" -ForegroundColor Cyan
Write-Host ""

# Run the endurance test with JSON output for analysis
Write-Host "Starting k6 endurance test..." -ForegroundColor Green
Write-Host "Progress will be logged every hour"
Write-Host ""

try {
    k6 run `
      --out "json=$resultsDir/results.json" `
      --summary-export="$resultsDir/summary.json" `
      scenarios/endurance-test.js `
      2>&1 | Tee-Object -FilePath "$resultsDir/test.log"
    
    Write-Host ""
    Write-Host "=========================================" -ForegroundColor Green
    Write-Host "ENDURANCE TEST COMPLETED" -ForegroundColor Green
    Write-Host "=========================================" -ForegroundColor Green
    Write-Host ""
    Write-Host "Results saved to: $resultsDir" -ForegroundColor Cyan
    Write-Host ""
    Write-Host "Next Steps:"
    Write-Host "  1. Review summary: Get-Content $resultsDir/summary.json"
    Write-Host "  2. Review full log: Get-Content $resultsDir/test.log"
    Write-Host "  3. Generate HTML report:"
    Write-Host "     k6 report $resultsDir/results.json --output $resultsDir/report.html"
    Write-Host "  4. Check server metrics (memory, CPU, connections)"
    Write-Host "  5. Review application logs for errors"
    Write-Host "  6. Document findings in ENDURANCE_TEST_RESULTS.md"
    Write-Host ""
    Write-Host "Key Metrics to Check:"
    Write-Host "  - http_req_duration trend (should be stable)"
    Write-Host "  - memory_leak_indicator (should stay near 1.0)"
    Write-Host "  - connection_pool_utilization (should not approach 100%)"
    Write-Host "  - long_running_requests count (should be minimal)"
    Write-Host "  - timeout_errors count (should be zero)"
    Write-Host ""
    
} catch {
    Write-Host ""
    Write-Host "=========================================" -ForegroundColor Red
    Write-Host "ENDURANCE TEST FAILED" -ForegroundColor Red
    Write-Host "=========================================" -ForegroundColor Red
    Write-Host ""
    Write-Host "Error: $_" -ForegroundColor Red
    Write-Host ""
    Write-Host "Partial results may be available in: $resultsDir" -ForegroundColor Yellow
    Write-Host ""
    exit 1
}
