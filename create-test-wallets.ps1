# Create and Fund Test Wallets Individually
# Add Solana CLI to PATH
$env:PATH = "C:\Users\admin\.local\share\solana\install\active_release\bin;$env:PATH"

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Create & Fund Test Wallets" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Verify Solana CLI
Write-Host "Verifying Solana CLI..." -ForegroundColor Yellow
$version = solana --version 2>&1
if ($LASTEXITCODE -ne 0) {
    Write-Host "X Solana CLI not found" -ForegroundColor Red
    exit 1
}
Write-Host "OK Solana CLI: $version" -ForegroundColor Green
Write-Host ""

# Configure for devnet
Write-Host "Configuring Solana for devnet..." -ForegroundColor Yellow
solana config set --url devnet | Out-Null
Write-Host "OK Connected to devnet" -ForegroundColor Green
Write-Host ""

# Create test wallets directory
$walletsDir = "test-wallets"
if (!(Test-Path $walletsDir)) {
    New-Item -ItemType Directory -Path $walletsDir | Out-Null
    Write-Host "OK Created $walletsDir directory" -ForegroundColor Green
} else {
    Write-Host "OK Using existing $walletsDir directory" -ForegroundColor Green
}
Write-Host ""

# Create wallets array
$wallets = @()

# Create owner wallet
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Creating Asset Owner Wallet" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Generating keypair..." -ForegroundColor Yellow
solana-keygen new --no-bip39-passphrase --silent --outfile "$walletsDir/owner.json" --force
$ownerPubkey = solana-keygen pubkey "$walletsDir/owner.json"
Write-Host "OK Wallet created" -ForegroundColor Green
Write-Host "  Public Key: $ownerPubkey" -ForegroundColor Cyan
Write-Host ""

Write-Host "Requesting 2 SOL airdrop..." -ForegroundColor Yellow
solana airdrop 2 $ownerPubkey --url devnet
Start-Sleep -Seconds 2
$ownerBalance = solana balance $ownerPubkey --url devnet
Write-Host "OK Balance: $ownerBalance" -ForegroundColor Green
Write-Host ""

$wallets += @{
    name = "Asset Owner"
    pubkey = $ownerPubkey
    file = "$walletsDir/owner.json"
    balance = $ownerBalance
}

Write-Host "Waiting 3 seconds..." -ForegroundColor Gray
Start-Sleep -Seconds 3

# Create buyer wallets
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Creating Buyer Wallets" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

for ($i = 1; $i -le 5; $i++) {
    Write-Host "Creating Buyer $i..." -ForegroundColor Yellow
    $buyerFile = "$walletsDir/buyer-$i.json"
    
    solana-keygen new --no-bip39-passphrase --silent --outfile $buyerFile --force
    $buyerPubkey = solana-keygen pubkey $buyerFile
    Write-Host "  Public Key: $buyerPubkey" -ForegroundColor Cyan
    
    Write-Host "  Requesting 1 SOL airdrop..." -ForegroundColor Yellow
    solana airdrop 1 $buyerPubkey --url devnet
    Start-Sleep -Seconds 2
    
    $buyerBalance = solana balance $buyerPubkey --url devnet
    Write-Host "  Balance: $buyerBalance" -ForegroundColor Green
    Write-Host ""
    
    $wallets += @{
        name = "Buyer $i"
        pubkey = $buyerPubkey
        file = $buyerFile
        balance = $buyerBalance
    }
    
    if ($i -lt 5) {
        Write-Host "Waiting 3 seconds..." -ForegroundColor Gray
        Start-Sleep -Seconds 3
    }
}

# Summary
Write-Host ""
Write-Host "========================================" -ForegroundColor Green
Write-Host "Wallet Creation Complete!" -ForegroundColor Green
Write-Host "========================================" -ForegroundColor Green
Write-Host ""

Write-Host "Summary:" -ForegroundColor White
Write-Host "  Total Wallets: $($wallets.Count)" -ForegroundColor Cyan
Write-Host "  Location: $walletsDir/" -ForegroundColor Cyan
Write-Host ""

Write-Host "Wallets:" -ForegroundColor White
foreach ($wallet in $wallets) {
    Write-Host "  $($wallet.name)" -ForegroundColor Yellow
    Write-Host "    Public Key: $($wallet.pubkey)" -ForegroundColor Gray
    Write-Host "    File: $($wallet.file)" -ForegroundColor Gray
    Write-Host "    Balance: $($wallet.balance)" -ForegroundColor Gray
    Write-Host ""
}

Write-Host "Next Steps:" -ForegroundColor Yellow
Write-Host "1. Check balances: solana balance <PUBLIC_KEY> --url devnet" -ForegroundColor White
Write-Host "2. View on Explorer: https://explorer.solana.com/?cluster=devnet" -ForegroundColor White
Write-Host ""

# Save wallet info
$walletInfo = @{
    created = Get-Date -Format "yyyy-MM-dd HH:mm:ss"
    network = "devnet"
    wallets = $wallets
} | ConvertTo-Json -Depth 3

$walletInfo | Out-File -FilePath "$walletsDir/wallet-info.json"
Write-Host "Wallet info saved to: $walletsDir/wallet-info.json" -ForegroundColor Green
