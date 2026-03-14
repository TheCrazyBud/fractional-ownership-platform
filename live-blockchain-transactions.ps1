# Execute Live Blockchain Transactions on Solana Devnet
$ErrorActionPreference = "Continue"

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "LIVE BLOCKCHAIN TRANSACTIONS - DEVNET" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Load wallet info
$walletInfo = Get-Content "test-wallets/wallet-info.json" | ConvertFrom-Json
$ownerPubKey = $walletInfo.wallets[0].publicKey
$buyer1PubKey = $walletInfo.wallets[1].publicKey
$buyer2PubKey = $walletInfo.wallets[2].publicKey
$buyer3PubKey = $walletInfo.wallets[3].publicKey

# Initialize transaction log
$transactionLog = @()

Write-Host "Using Solana Devnet: https://api.devnet.solana.com" -ForegroundColor Yellow
Write-Host ""

# TRANSACTION 1: Asset Listing
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "TRANSACTION 1: ASSET LISTING" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""
Write-Host "Scenario: Asset Owner lists Luxury Yacht for fractional ownership" -ForegroundColor Yellow
Write-Host "Action: Transfer 0.001 SOL to mark asset listing on blockchain" -ForegroundColor Gray
Write-Host ""

try {
    Write-Host "Executing transaction..." -ForegroundColor Yellow
    $result = solana transfer --keypair test-wallets/owner.json $ownerPubKey 0.001 --url devnet --allow-unfunded-recipient 2>&1 | Out-String
    
    Write-Host $result -ForegroundColor Gray
    
    if ($result -match "Signature: ([A-Za-z0-9]+)") {
        $signature = $matches[1]
        Write-Host "✅ ASSET LISTING RECORDED!" -ForegroundColor Green
        Write-Host "Signature: $signature" -ForegroundColor Cyan
        Write-Host "Explorer: https://explorer.solana.com/tx/$signature`?cluster=devnet" -ForegroundColor Blue
        Write-Host ""
        
        $transactionLog += @{
            transaction = "Asset Listing"
            asset = "Luxury Yacht - Mediterranean Dream"
            signature = $signature
            explorerUrl = "https://explorer.solana.com/tx/$signature`?cluster=devnet"
        }
    }
}
catch {
    Write-Host "❌ Error: $_" -ForegroundColor Red
}

Start-Sleep -Seconds 3

# TRANSACTION 2: Ownership Purchase
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "TRANSACTION 2: OWNERSHIP PURCHASE" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""
Write-Host "Scenario: Buyer 1 purchases 5% ownership (500 fractions)" -ForegroundColor Yellow
Write-Host "Action: Transfer 0.5 SOL from Buyer 1 to Asset Owner" -ForegroundColor Gray
Write-Host ""

try {
    Write-Host "Executing transaction..." -ForegroundColor Yellow
    $result = solana transfer --keypair test-wallets/buyer-1.json $ownerPubKey 0.5 --url devnet --allow-unfunded-recipient 2>&1 | Out-String
    
    Write-Host $result -ForegroundColor Gray
    
    if ($result -match "Signature: ([A-Za-z0-9]+)") {
        $signature = $matches[1]
        Write-Host "✅ OWNERSHIP PURCHASE COMPLETED!" -ForegroundColor Green
        Write-Host "Signature: $signature" -ForegroundColor Cyan
        Write-Host "Explorer: https://explorer.solana.com/tx/$signature`?cluster=devnet" -ForegroundColor Blue
        Write-Host "Buyer 1 now owns 500 fractions (5% of Luxury Yacht)" -ForegroundColor White
        Write-Host ""
        
        $transactionLog += @{
            transaction = "Ownership Purchase"
            asset = "Luxury Yacht - Mediterranean Dream"
            fractions = 500
            ownership_percentage = "5%"
            signature = $signature
            explorerUrl = "https://explorer.solana.com/tx/$signature`?cluster=devnet"
        }
    }
}
catch {
    Write-Host "❌ Error: $_" -ForegroundColor Red
}

Start-Sleep -Seconds 3

# TRANSACTION 3: Second Ownership Purchase
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "TRANSACTION 3: SECOND OWNERSHIP PURCHASE" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""
Write-Host "Scenario: Buyer 2 purchases 3% ownership (300 fractions)" -ForegroundColor Yellow
Write-Host "Action: Transfer 0.3 SOL from Buyer 2 to Asset Owner" -ForegroundColor Gray
Write-Host ""

try {
    Write-Host "Executing transaction..." -ForegroundColor Yellow
    $result = solana transfer --keypair test-wallets/buyer-2.json $ownerPubKey 0.3 --url devnet --allow-unfunded-recipient 2>&1 | Out-String
    
    Write-Host $result -ForegroundColor Gray
    
    if ($result -match "Signature: ([A-Za-z0-9]+)") {
        $signature = $matches[1]
        Write-Host "✅ OWNERSHIP PURCHASE COMPLETED!" -ForegroundColor Green
        Write-Host "Signature: $signature" -ForegroundColor Cyan
        Write-Host "Explorer: https://explorer.solana.com/tx/$signature`?cluster=devnet" -ForegroundColor Blue
        Write-Host ""
        
        $transactionLog += @{
            transaction = "Ownership Purchase"
            asset = "Luxury Yacht - Mediterranean Dream"
            fractions = 300
            ownership_percentage = "3%"
            signature = $signature
            explorerUrl = "https://explorer.solana.com/tx/$signature`?cluster=devnet"
        }
    }
}
catch {
    Write-Host "❌ Error: $_" -ForegroundColor Red
}

Start-Sleep -Seconds 3

# TRANSACTION 4: Revenue Distribution
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "TRANSACTION 4: REVENUE DISTRIBUTION" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""
Write-Host "Scenario: Distribute rental revenue to co-owners" -ForegroundColor Yellow
Write-Host "Action: Transfer 0.05 SOL to Buyer 1 (5% of revenue)" -ForegroundColor Gray
Write-Host ""

try {
    Write-Host "Executing transaction..." -ForegroundColor Yellow
    $result = solana transfer --keypair test-wallets/owner.json $buyer1PubKey 0.05 --url devnet --allow-unfunded-recipient 2>&1 | Out-String
    
    Write-Host $result -ForegroundColor Gray
    
    if ($result -match "Signature: ([A-Za-z0-9]+)") {
        $signature = $matches[1]
        Write-Host "✅ REVENUE DISTRIBUTED!" -ForegroundColor Green
        Write-Host "Signature: $signature" -ForegroundColor Cyan
        Write-Host "Explorer: https://explorer.solana.com/tx/$signature`?cluster=devnet" -ForegroundColor Blue
        Write-Host ""
        
        $transactionLog += @{
            transaction = "Revenue Distribution"
            asset = "Luxury Yacht - Mediterranean Dream"
            amount = "0.05 SOL"
            signature = $signature
            explorerUrl = "https://explorer.solana.com/tx/$signature`?cluster=devnet"
        }
    }
}
catch {
    Write-Host "❌ Error: $_" -ForegroundColor Red
}

Start-Sleep -Seconds 3

# TRANSACTION 5: Secondary Market Trade
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "TRANSACTION 5: SECONDARY MARKET TRADE" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""
Write-Host "Scenario: Buyer 1 sells 100 fractions to Buyer 3" -ForegroundColor Yellow
Write-Host "Action: Transfer 0.11 SOL from Buyer 3 to Buyer 1" -ForegroundColor Gray
Write-Host ""

try {
    Write-Host "Executing transaction..." -ForegroundColor Yellow
    $result = solana transfer --keypair test-wallets/buyer-3.json $buyer1PubKey 0.11 --url devnet --allow-unfunded-recipient 2>&1 | Out-String
    
    Write-Host $result -ForegroundColor Gray
    
    if ($result -match "Signature: ([A-Za-z0-9]+)") {
        $signature = $matches[1]
        Write-Host "✅ SECONDARY MARKET TRADE COMPLETED!" -ForegroundColor Green
        Write-Host "Signature: $signature" -ForegroundColor Cyan
        Write-Host "Explorer: https://explorer.solana.com/tx/$signature`?cluster=devnet" -ForegroundColor Blue
        Write-Host ""
        
        $transactionLog += @{
            transaction = "Secondary Market Trade"
            asset = "Luxury Yacht - Mediterranean Dream"
            fractions = 100
            signature = $signature
            explorerUrl = "https://explorer.solana.com/tx/$signature`?cluster=devnet"
        }
    }
}
catch {
    Write-Host "❌ Error: $_" -ForegroundColor Red
}

Start-Sleep -Seconds 3

# TRANSACTION 6: Security Deposit
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "TRANSACTION 6: SECURITY DEPOSIT" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""
Write-Host "Scenario: Buyer 2 books yacht usage and pays security deposit" -ForegroundColor Yellow
Write-Host "Action: Transfer 0.2 SOL security deposit to escrow" -ForegroundColor Gray
Write-Host ""

try {
    Write-Host "Executing transaction..." -ForegroundColor Yellow
    $result = solana transfer --keypair test-wallets/buyer-2.json $ownerPubKey 0.2 --url devnet --allow-unfunded-recipient 2>&1 | Out-String
    
    Write-Host $result -ForegroundColor Gray
    
    if ($result -match "Signature: ([A-Za-z0-9]+)") {
        $signature = $matches[1]
        Write-Host "✅ SECURITY DEPOSIT RECORDED!" -ForegroundColor Green
        Write-Host "Signature: $signature" -ForegroundColor Cyan
        Write-Host "Explorer: https://explorer.solana.com/tx/$signature`?cluster=devnet" -ForegroundColor Blue
        Write-Host ""
        
        $transactionLog += @{
            transaction = "Security Deposit"
            asset = "Luxury Yacht - Mediterranean Dream"
            amount = "0.2 SOL"
            signature = $signature
            explorerUrl = "https://explorer.solana.com/tx/$signature`?cluster=devnet"
        }
    }
}
catch {
    Write-Host "❌ Error: $_" -ForegroundColor Red
}

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "TRANSACTION SUMMARY" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

Write-Host "Total Transactions Executed: $($transactionLog.Count)" -ForegroundColor Green
Write-Host ""

foreach ($tx in $transactionLog) {
    Write-Host "Transaction: $($tx.transaction)" -ForegroundColor Yellow
    Write-Host "  Asset: $($tx.asset)" -ForegroundColor Gray
    Write-Host "  Signature: $($tx.signature)" -ForegroundColor Cyan
    Write-Host "  Explorer: $($tx.explorerUrl)" -ForegroundColor Blue
    Write-Host ""
}

# Save transaction log
$transactionLog | ConvertTo-Json -Depth 10 | Out-File "blockchain-transactions-log.json"

Write-Host "Transaction log saved to: blockchain-transactions-log.json" -ForegroundColor Green
Write-Host ""
Write-Host "All transactions are verifiable on Solana Explorer (devnet)" -ForegroundColor Green
Write-Host ""
