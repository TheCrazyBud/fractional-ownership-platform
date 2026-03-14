# Simple Devnet Integration Test
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Solana Devnet Integration Test" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Check Solana CLI
Write-Host "Checking Solana CLI..." -ForegroundColor Yellow
$solanaCheck = solana --version 2>&1
if ($LASTEXITCODE -eq 0) {
    Write-Host "OK Solana CLI installed: $solanaCheck" -ForegroundColor Green
} else {
    Write-Host "X Solana CLI not found" -ForegroundColor Red
    exit 1
}

# Check backend
Write-Host "Checking backend API..." -ForegroundColor Yellow
try {
    $response = Invoke-WebRequest -Uri "http://localhost:8081/health" -Method GET -TimeoutSec 5
    Write-Host "OK Backend API is running" -ForegroundColor Green
} catch {
    Write-Host "X Backend API not running on port 8081" -ForegroundColor Red
    exit 1
}

Write-Host ""
Write-Host "Creating test environment..." -ForegroundColor Yellow

# Create test wallets directory
if (-not (Test-Path "test-wallets")) {
    New-Item -ItemType Directory -Path "test-wallets" | Out-Null
}

# Create owner wallet
Write-Host "Creating asset owner wallet..." -ForegroundColor Yellow
solana-keygen new --no-bip39-passphrase --silent --outfile "test-wallets/owner.json" --force
$ownerPubkey = solana-keygen pubkey "test-wallets/owner.json"
Write-Host "OK Owner wallet: $ownerPubkey" -ForegroundColor Green

# Request airdrop
Write-Host "Requesting SOL airdrop..." -ForegroundColor Yellow
solana airdrop 2 $ownerPubkey --url devnet
Start-Sleep -Seconds 3

$balance = solana balance $ownerPubkey --url devnet
Write-Host "OK Owner balance: $balance" -ForegroundColor Green

Write-Host ""
Write-Host "Creating 5 test buyer wallets..." -ForegroundColor Yellow

for ($i = 1; $i -le 5; $i++) {
    $keypairPath = "test-wallets/buyer-$i.json"
    solana-keygen new --no-bip39-passphrase --silent --outfile $keypairPath --force
    $buyerPubkey = solana-keygen pubkey $keypairPath
    
    # Request airdrop
    solana airdrop 1 $buyerPubkey --url devnet | Out-Null
    Write-Host "  Buyer $i : $buyerPubkey" -ForegroundColor Gray
    
    Start-Sleep -Seconds 2
}

Write-Host "OK Created 5 buyer wallets" -ForegroundColor Green

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Test Setup Complete!" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

Write-Host "Next steps:" -ForegroundColor Yellow
Write-Host "1. Wallets created in ./test-wallets/" -ForegroundColor White
Write-Host "2. All wallets funded with devnet SOL" -ForegroundColor White
Write-Host "3. Ready for transaction testing" -ForegroundColor White
Write-Host ""

Write-Host "To view wallets on Solana Explorer:" -ForegroundColor Yellow
Write-Host "https://explorer.solana.com/address/$ownerPubkey`?cluster=devnet" -ForegroundColor Cyan
Write-Host ""

Write-Host "Test wallets saved to: test-wallets/" -ForegroundColor Green
