# Transfer SOL from Buyer 1 to Buyers 2, 3, and 4
# Add Solana CLI to PATH
$env:PATH = "C:\Users\admin\.local\share\solana\install\active_release\bin;$env:PATH"

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Transfer SOL on Devnet" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Configure for devnet
Write-Host "Configuring Solana for devnet..." -ForegroundColor Yellow
solana config set --url devnet | Out-Null
Write-Host "OK Connected to devnet" -ForegroundColor Green
Write-Host ""

# Source wallet (Buyer 1)
$sourceWallet = "test-wallets/buyer-1.json"
$sourcePubkey = solana-keygen pubkey $sourceWallet

# Destination wallets
$destinations = @(
    @{name = "Buyer 2"; pubkey = "8WXVZE7m39vDXdb84CkG6ofScLC798ZJrcnmCpsaJDve"},
    @{name = "Buyer 3"; pubkey = "Dd4UPE9shrqW8BCpjQ7S1ivKKEcGSsbkiHTa3nyP3pP4"},
    @{name = "Buyer 4"; pubkey = "8FrLKfpKBtBYr3oGcr9mFdXoKvET2dAuCCH4TYb98wdt"}
)

# Check source balance
Write-Host "Checking source wallet balance..." -ForegroundColor Yellow
$sourceBalance = solana balance $sourcePubkey --url devnet
Write-Host "Buyer 1 Balance: $sourceBalance" -ForegroundColor Cyan
Write-Host ""

# Transfer 2.5 SOL to each destination
$amount = 2.5

foreach ($dest in $destinations) {
    Write-Host "========================================" -ForegroundColor Cyan
    Write-Host "Transferring to $($dest.name)" -ForegroundColor Cyan
    Write-Host "========================================" -ForegroundColor Cyan
    
    Write-Host "Recipient: $($dest.pubkey)" -ForegroundColor Gray
    Write-Host "Amount: $amount SOL" -ForegroundColor Yellow
    Write-Host ""
    
    Write-Host "Sending transaction..." -ForegroundColor Yellow
    solana transfer --keypair $sourceWallet $($dest.pubkey) $amount --url devnet --allow-unfunded-recipient
    
    if ($LASTEXITCODE -eq 0) {
        Write-Host "OK Transfer successful!" -ForegroundColor Green
        
        # Wait a moment for transaction to finalize
        Start-Sleep -Seconds 2
        
        # Check new balance
        $newBalance = solana balance $($dest.pubkey) --url devnet
        Write-Host "New balance for $($dest.name): $newBalance" -ForegroundColor Cyan
    } else {
        Write-Host "X Transfer failed!" -ForegroundColor Red
    }
    
    Write-Host ""
    
    # Wait between transfers to avoid rate limiting
    if ($dest -ne $destinations[-1]) {
        Write-Host "Waiting 3 seconds before next transfer..." -ForegroundColor Gray
        Start-Sleep -Seconds 3
    }
}

# Final summary
Write-Host ""
Write-Host "========================================" -ForegroundColor Green
Write-Host "Transfer Complete!" -ForegroundColor Green
Write-Host "========================================" -ForegroundColor Green
Write-Host ""

Write-Host "Final Balances:" -ForegroundColor White
Write-Host ""

# Check source balance
$finalSourceBalance = solana balance $sourcePubkey --url devnet
Write-Host "Buyer 1 (Source): $finalSourceBalance" -ForegroundColor Yellow
Write-Host ""

# Check all destination balances
foreach ($dest in $destinations) {
    $finalBalance = solana balance $($dest.pubkey) --url devnet
    Write-Host "$($dest.name): $finalBalance" -ForegroundColor Cyan
}

Write-Host ""
Write-Host "View transactions on Explorer:" -ForegroundColor Yellow
Write-Host "https://explorer.solana.com/?cluster=devnet" -ForegroundColor White
Write-Host ""
