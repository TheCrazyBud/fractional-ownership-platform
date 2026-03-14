# E2E Test Runner Script (PowerShell)
# Provides convenient commands for running E2E tests locally on Windows

param(
    [string]$Browser = "chromium",
    [string]$Suite = "",
    [switch]$Headed,
    [switch]$Debug,
    [switch]$UI,
    [switch]$Report,
    [switch]$Help
)

# Colors for output
function Write-ColorOutput($ForegroundColor) {
    $fc = $host.UI.RawUI.ForegroundColor
    $host.UI.RawUI.ForegroundColor = $ForegroundColor
    if ($args) {
        Write-Output $args
    }
    $host.UI.RawUI.ForegroundColor = $fc
}

# Help message
function Show-Help {
    Write-Output "E2E Test Runner"
    Write-Output ""
    Write-Output "Usage: .\scripts\run-e2e-tests.ps1 [OPTIONS]"
    Write-Output ""
    Write-Output "Options:"
    Write-Output "  -Browser BROWSER    Browser to use (chromium, firefox, webkit, all)"
    Write-Output "  -Suite SUITE        Test suite to run (registration, purchase, governance, market)"
    Write-Output "  -Headed             Run tests in headed mode"
    Write-Output "  -Debug              Run tests in debug mode"
    Write-Output "  -UI                 Run tests in UI mode"
    Write-Output "  -Report             Open HTML report after tests"
    Write-Output "  -Help               Show this help message"
    Write-Output ""
    Write-Output "Examples:"
    Write-Output "  .\scripts\run-e2e-tests.ps1                              # Run all tests in chromium"
    Write-Output "  .\scripts\run-e2e-tests.ps1 -Browser firefox -Suite registration # Run registration tests in firefox"
    Write-Output "  .\scripts\run-e2e-tests.ps1 -UI                          # Run tests in UI mode"
    Write-Output "  .\scripts\run-e2e-tests.ps1 -Debug -Suite market         # Debug market tests"
    Write-Output "  .\scripts\run-e2e-tests.ps1 -Browser all                 # Run tests in all browsers"
}

if ($Help) {
    Show-Help
    exit 0
}

# Build test command
$cmd = "npx playwright test"

# Add browser
if ($Browser -ne "all") {
    $cmd += " --project=$Browser"
}

# Add suite
if ($Suite) {
    $cmd += " e2e/$Suite"
}

# Add headed mode
if ($Headed) {
    $cmd += " --headed"
}

# Add debug mode
if ($Debug) {
    $cmd += " --debug"
}

# Add UI mode
if ($UI) {
    $cmd += " --ui"
}

# Print configuration
Write-ColorOutput Green "=== E2E Test Configuration ==="
Write-Output "Browser: $Browser"
Write-Output "Suite: $(if ($Suite) { $Suite } else { 'all' })"
Write-Output "Headed: $Headed"
Write-Output "Debug: $Debug"
Write-Output "UI: $UI"
Write-Output ""

# Check if dependencies are installed
if (-not (Test-Path "node_modules")) {
    Write-ColorOutput Yellow "Installing dependencies..."
    npm install
}

# Check if Playwright browsers are installed
if (-not (Test-Path "node_modules\.cache\ms-playwright")) {
    Write-ColorOutput Yellow "Installing Playwright browsers..."
    npx playwright install --with-deps
}

# Run tests
Write-ColorOutput Green "Running tests..."
Write-Output "Command: $cmd"
Write-Output ""

Invoke-Expression $cmd
$testExitCode = $LASTEXITCODE

# Open report if requested
if ($Report -and $testExitCode -eq 0) {
    Write-Output ""
    Write-ColorOutput Green "Opening test report..."
    npx playwright show-report
}

# Print summary
Write-Output ""
if ($testExitCode -eq 0) {
    Write-ColorOutput Green "✓ Tests passed!"
} else {
    Write-ColorOutput Red "✗ Tests failed!"
    Write-Output ""
    Write-Output "To view the report, run:"
    Write-Output "  npx playwright show-report"
}

exit $testExitCode
