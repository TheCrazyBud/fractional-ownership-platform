#!/usr/bin/env pwsh
# Stress Test Runner Script
# Gradually ramps up to 1000+ users to identify system breaking point

param(
    [string]$BaseUrl = "http://localhost:8080",
    [string]$OutputDir = "results",
    [switch]$Help
)

if ($Help) {
    Write-Host @"
Stress Test Runner

This script runs a stress test that gradually ramps up to 1500+ concurrent users
to identify the system's breaking point and validate graceful degradation.

Usage:
    .\run-stress-test.ps1 [-BaseUrl <url>] [-OutputDir <dir>]

Parameters:
    -BaseUrl    Base URL of the API (default: http://localhost:8080)
    -OutputDir  Directory for test results (default: results)
    -Help       Show this help message

Examples:
    # Run against local server
    .\run-stress-test.ps1

    # Run against staging server
    .\run-stress-test.ps1 -BaseUrl https://staging-api.example.com

    # Custom output directory
    .\run-stress-test.ps1 -OutputDir stress-results

Test Stages:
    1. Ramp to 100 users (baseline)
    2. Ramp to 300 users
    3. Ramp to 500 users
    4. Ramp to 750 users
    5. Ramp to 1000 users
    6. Push to 1250 users
    7. Push to 1500 users

Expected Duration: ~60 minutes

The test will identify:
    - System breaking point (where error rate exceeds 5%)
    - Response time degradation patterns
    - Graceful vs. catastrophic failure behavior
    - Resource bottlenecks

"@
    exit 0
}

# Color output functions
function Write-Success { param($Message) Write-Host $Message -ForegroundColor Green }
function Write-Info { param($Message) Write-Host $Message -ForegroundColor Cyan }
function Write-Warning { param($Message) Write-Host $Message -ForegroundColor Yellow }
function Write-Error { param($Message) Write-Host $Message -ForegroundColor Red }

Write-Info "========================================="
Write-Info "STRESS TEST RUNNER"
Write-Info "========================================="
Write-Info ""

# Check if k6 is installed
Write-Info "Checking for k6 installation..."
$k6Version = k6 version 2>$null
if ($LASTEXITCODE -ne 0) {
    Write-Error "Error: k6 is not installed or not in PATH"
    Write-Info ""
    Write-Info "To install k6:"
    Write-Info "  Windows (Chocolatey): choco install k6"
    Write-Info "  Windows (Scoop): scoop install k6"
    Write-Info "  macOS (Homebrew): brew install k6"
    Write-Info "  Linux: See https://k6.io/docs/getting-started/installation/"
    Write-Info ""
    exit 1
}
Write-Success "✓ k6 is installed: $k6Version"
Write-Info ""

# Verify server is running
Write-Info "Verifying server is accessible at $BaseUrl..."
try {
    $response = Invoke-WebRequest -Uri "$BaseUrl/health" -Method GET -TimeoutSec 5 -ErrorAction Stop
    Write-Success "✓ Server is accessible"
} catch {
    Write-Warning "⚠ Warning: Could not reach server at $BaseUrl"
    Write-Warning "  Make sure the backend server is running before starting the test"
    Write-Info ""
    $continue = Read-Host "Continue anyway? (y/N)"
    if ($continue -ne "y" -and $continue -ne "Y") {
        Write-Info "Test cancelled"
        exit 1
    }
}
Write-Info ""

# Create output directory
if (-not (Test-Path $OutputDir)) {
    New-Item -ItemType Directory -Path $OutputDir -Force | Out-Null
    Write-Success "✓ Created output directory: $OutputDir"
} else {
    Write-Info "Using existing output directory: $OutputDir"
}
Write-Info ""

# Generate timestamp for results
$timestamp = Get-Date -Format "yyyyMMdd_HHmmss"
$resultFile = Join-Path $OutputDir "stress-test-$timestamp.json"
$htmlReport = Join-Path $OutputDir "stress-test-$timestamp.html"
$summaryFile = Join-Path $OutputDir "stress-test-$timestamp-summary.txt"

Write-Info "Test Configuration:"
Write-Info "  Base URL: $BaseUrl"
Write-Info "  Max Users: 1500"
Write-Info "  Duration: ~60 minutes"
Write-Info "  Results: $resultFile"
Write-Info "  HTML Report: $htmlReport"
Write-Info "  Summary: $summaryFile"
Write-Info ""

Write-Warning "⚠ IMPORTANT: This is a stress test that will push your system to its limits"
Write-Warning "  - Expected duration: ~60 minutes"
Write-Warning "  - Will ramp up to 1500+ concurrent users"
Write-Warning "  - May cause system degradation or failure"
Write-Warning "  - Monitor system resources during the test"
Write-Warning "  - Have recovery procedures ready"
Write-Info ""

$confirm = Read-Host "Ready to start stress test? (y/N)"
if ($confirm -ne "y" -and $confirm -ne "Y") {
    Write-Info "Test cancelled"
    exit 0
}
Write-Info ""

Write-Success "========================================="
Write-Success "STARTING STRESS TEST"
Write-Success "========================================="
Write-Info ""
Write-Info "Monitor the following during the test:"
Write-Info "  - Error rates at each load level"
Write-Info "  - Response time degradation"
Write-Info "  - Server CPU and memory usage"
Write-Info "  - Database connection pool"
Write-Info "  - Network throughput"
Write-Info ""
Write-Info "Press Ctrl+C to stop the test early if needed"
Write-Info ""

# Run the stress test
$env:BASE_URL = $BaseUrl

k6 run `
    --out json="$resultFile" `
    --summary-export="$summaryFile" `
    scenarios/stress-test.js

$exitCode = $LASTEXITCODE

Write-Info ""
Write-Info "========================================="
if ($exitCode -eq 0) {
    Write-Success "STRESS TEST COMPLETED"
} else {
    Write-Warning "STRESS TEST COMPLETED WITH WARNINGS"
}
Write-Info "========================================="
Write-Info ""

# Generate HTML report if k6 supports it
Write-Info "Generating HTML report..."
try {
    k6 run --out web="$htmlReport" scenarios/stress-test.js 2>$null
    if ($LASTEXITCODE -eq 0) {
        Write-Success "✓ HTML report generated: $htmlReport"
    } else {
        Write-Info "Note: HTML report generation not available in this k6 version"
    }
} catch {
    Write-Info "Note: HTML report generation not available"
}
Write-Info ""

# Display results summary
if (Test-Path $summaryFile) {
    Write-Info "Test Summary:"
    Write-Info "----------------------------------------"
    Get-Content $summaryFile | Write-Host
    Write-Info "----------------------------------------"
    Write-Info ""
}

Write-Info "Results saved to:"
Write-Info "  JSON: $resultFile"
if (Test-Path $htmlReport) {
    Write-Info "  HTML: $htmlReport"
}
Write-Info "  Summary: $summaryFile"
Write-Info ""

Write-Info "Next Steps:"
Write-Info "  1. Review the HTML report for detailed metrics"
Write-Info "  2. Identify the breaking point (where error rate exceeded 5%)"
Write-Info "  3. Analyze response time degradation patterns"
Write-Info "  4. Check server logs for errors and bottlenecks"
Write-Info "  5. Review database performance metrics"
Write-Info "  6. Document findings in STRESS_TEST_RESULTS.md"
Write-Info ""

Write-Info "To analyze results:"
Write-Info "  - Open HTML report in browser: $htmlReport"
Write-Info "  - Review JSON data: $resultFile"
Write-Info "  - Check summary: $summaryFile"
Write-Info ""

if ($exitCode -eq 0) {
    Write-Success "Stress test completed successfully!"
} else {
    Write-Warning "Stress test completed with some failures (expected under extreme load)"
}

exit $exitCode
