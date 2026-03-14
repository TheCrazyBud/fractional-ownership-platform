# Test Backend Database Connection
Write-Host "Testing Backend Database Connection..." -ForegroundColor Cyan
Write-Host ""

# Check if PostgreSQL is running
$pgService = Get-Service -Name postgresql* -ErrorAction SilentlyContinue | Where-Object { $_.Status -eq 'Running' }
if ($pgService) {
    Write-Host "[OK] PostgreSQL service is running: $($pgService.Name)" -ForegroundColor Green
} else {
    Write-Host "[ERROR] PostgreSQL service is not running!" -ForegroundColor Red
    exit 1
}

Write-Host ""
Write-Host "Attempting to start backend..." -ForegroundColor Yellow
Write-Host ""

Set-Location backend
$env:RUST_LOG = "info"
cargo run --release
