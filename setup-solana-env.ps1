# Solana Environment Setup Script
# This script configures Solana CLI for the project

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Solana Environment Configuration" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Solana CLI path
$solanaPath = "C:\Users\admin\.local\share\solana\install\active_release\bin"

# Add to current session PATH
$env:PATH = "$solanaPath;$env:PATH"

# Verify Solana CLI
Write-Host "Verifying Solana CLI..." -ForegroundColor Yellow
$version = solana --version 2>&1
if ($LASTEXITCODE -eq 0) {
    Write-Host "✓ Solana CLI: $version" -ForegroundColor Green
} else {
    Write-Host "✗ Solana CLI not found" -ForegroundColor Red
    exit 1
}

# Configure for devnet
Write-Host "Configuring Solana for devnet..." -ForegroundColor Yellow
solana config set --url devnet | Out-Null
Write-Host "✓ Configured for devnet" -ForegroundColor Green

# Display configuration
Write-Host ""
Write-Host "Current Solana Configuration:" -ForegroundColor Cyan
solana config get

Write-Host ""
Write-Host "========================================" -ForegroundColor Green
Write-Host "Solana Environment Ready!" -ForegroundColor Green
Write-Host "========================================" -ForegroundColor Green
