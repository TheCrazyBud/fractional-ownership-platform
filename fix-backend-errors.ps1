# Script to capture and analyze backend compilation errors
Write-Host "Checking backend compilation errors..." -ForegroundColor Yellow
Write-Host ""

$ErrorActionPreference = "Continue"

# Run cargo check and capture errors
$output = cargo check 2>&1 | Out-String

# Save full output
$output | Out-File -FilePath "backend-errors-full.txt"

# Extract just the error lines
$errors = $output -split "`n" | Where-Object { $_ -match "error\[E\d+\]|error:" }

Write-Host "Found errors:" -ForegroundColor Red
$errors | ForEach-Object { Write-Host $_ -ForegroundColor Red }

Write-Host ""
Write-Host "Full output saved to: backend-errors-full.txt" -ForegroundColor Cyan
Write-Host "Total error lines: $($errors.Count)" -ForegroundColor Yellow
