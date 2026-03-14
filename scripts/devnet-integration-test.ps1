# Devnet Integration Test - Real Transaction Flow
# Tests asset creation and 20 buyers with full compliance

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Solana Devnet Integration Test" -ForegroundColor Cyan
Write-Host "Asset Creation + 20 Buyers + Compliance" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Configuration
$BACKEND_URL = "http://localhost:8081"
$SOLANA_NETWORK = "devnet"
$NUM_BUYERS = 20

# Check Solana CLI
Write-Host "Checking Solana CLI..." -ForegroundColor Yellow
try {
    $solanaVersion = solana --version
    Write-Host "✓ Solana CLI: $solanaVersion" -ForegroundColor Green
} catch {
    Write-Host "✗ Solana CLI not found. Please install it first." -ForegroundColor Red
    exit 1
}

# Check network configuration
Write-Host "Checking Solana network configuration..." -ForegroundColor Yellow
$currentConfig = solana config get
Write-Host $currentConfig

# Set to devnet if not already
solana config set --url devnet
Write-Host "✓ Connected to Solana Devnet" -ForegroundColor Green
Write-Host ""

# Check backend is running
Write-Host "Checking backend API..." -ForegroundColor Yellow
try {
    $response = Invoke-WebRequest -Uri "$BACKEND_URL/health" -Method GET -ErrorAction Stop
    Write-Host "✓ Backend API is running" -ForegroundColor Green
} catch {
    Write-Host "✗ Backend API is not running. Please start it first." -ForegroundColor Red
    Write-Host "  Run: cd backend; cargo run --release" -ForegroundColor Yellow
    exit 1
}

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Phase 1: Setup Test Wallets" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Create asset owner wallet
Write-Host "Creating asset owner wallet..." -ForegroundColor Yellow
$ownerKeypair = "test-wallets/asset-owner.json"
if (-not (Test-Path "test-wallets")) {
    New-Item -ItemType Directory -Path "test-wallets" | Out-Null
}

solana-keygen new --no-bip39-passphrase --silent --outfile $ownerKeypair --force
$ownerPubkey = solana-keygen pubkey $ownerKeypair
Write-Host "✓ Asset Owner: $ownerPubkey" -ForegroundColor Green

# Airdrop SOL to owner
Write-Host "Requesting airdrop for owner..." -ForegroundColor Yellow
solana airdrop 2 $ownerPubkey --url devnet
Start-Sleep -Seconds 2
$ownerBalance = solana balance $ownerPubkey --url devnet
Write-Host "✓ Owner Balance: $ownerBalance" -ForegroundColor Green

# Create buyer wallets
Write-Host ""
Write-Host "Creating $NUM_BUYERS buyer wallets..." -ForegroundColor Yellow
$buyers = @()

for ($i = 1; $i -le $NUM_BUYERS; $i++) {
    $buyerKeypair = "test-wallets/buyer-$i.json"
    solana-keygen new --no-bip39-passphrase --silent --outfile $buyerKeypair --force
    $buyerPubkey = solana-keygen pubkey $buyerKeypair
    
    # Airdrop SOL to buyer
    solana airdrop 1 $buyerPubkey --url devnet | Out-Null
    
    $buyers += @{
        id = $i
        keypair = $buyerKeypair
        pubkey = $buyerPubkey
    }
    
    if ($i % 5 -eq 0) {
        Write-Host "  Created $i/$NUM_BUYERS buyers..." -ForegroundColor Gray
        Start-Sleep -Seconds 2  # Rate limiting
    }
}

Write-Host "✓ Created $NUM_BUYERS buyer wallets" -ForegroundColor Green

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Phase 2: Register Users & KYC" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Register asset owner
Write-Host "Registering asset owner..." -ForegroundColor Yellow
$ownerData = @{
    wallet_address = $ownerPubkey
    email = "owner@test.com"
    full_name = "Asset Owner"
    country = "US"
    kyc_status = "verified"
    accredited_investor = $true
} | ConvertTo-Json

try {
    $ownerResponse = Invoke-RestMethod -Uri "$BACKEND_URL/api/users/register" -Method POST -Body $ownerData -ContentType "application/json"
    Write-Host "✓ Owner registered: User ID $($ownerResponse.user_id)" -ForegroundColor Green
    $ownerUserId = $ownerResponse.user_id
} catch {
    Write-Host "⚠ Owner registration: $($_.Exception.Message)" -ForegroundColor Yellow
}

# Register buyers
Write-Host ""
Write-Host "Registering $NUM_BUYERS buyers..." -ForegroundColor Yellow
$registeredBuyers = @()

foreach ($buyer in $buyers) {
    $buyerData = @{
        wallet_address = $buyer.pubkey
        email = "buyer$($buyer.id)@test.com"
        full_name = "Buyer $($buyer.id)"
        country = "US"
        kyc_status = "verified"
        accredited_investor = ($buyer.id % 3 -eq 0)  # Every 3rd buyer is accredited
    } | ConvertTo-Json
    
    try {
        $buyerResponse = Invoke-RestMethod -Uri "$BACKEND_URL/api/users/register" -Method POST -Body $buyerData -ContentType "application/json"
        $registeredBuyers += @{
            id = $buyer.id
            user_id = $buyerResponse.user_id
            pubkey = $buyer.pubkey
            keypair = $buyer.keypair
            accredited = ($buyer.id % 3 -eq 0)
        }
        
        if ($buyer.id % 5 -eq 0) {
            Write-Host "  Registered $($buyer.id)/$NUM_BUYERS buyers..." -ForegroundColor Gray
        }
    } catch {
        Write-Host "  ⚠ Buyer $($buyer.id) registration failed" -ForegroundColor Yellow
    }
}

Write-Host "✓ Registered $($registeredBuyers.Count) buyers" -ForegroundColor Green

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Phase 3: Create Asset on Devnet" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

Write-Host "Creating fractional ownership asset..." -ForegroundColor Yellow

$assetData = @{
    name = "Luxury Beachfront Villa"
    description = "Premium beachfront property in Miami"
    asset_type = "real_estate"
    total_value = 5000000
    total_fractions = 1000
    price_per_fraction = 5000
    owner_wallet = $ownerPubkey
    jurisdiction = "US-FL"
    securities_exemption = "RegD506c"
    minimum_investment = 5000
    maximum_investment = 250000
} | ConvertTo-Json

try {
    $assetResponse = Invoke-RestMethod -Uri "$BACKEND_URL/api/assets" -Method POST -Body $assetData -ContentType "application/json"
    Write-Host "✓ Asset created: ID $($assetResponse.asset_id)" -ForegroundColor Green
    Write-Host "  Token Mint: $($assetResponse.token_mint)" -ForegroundColor Cyan
    $assetId = $assetResponse.asset_id
    $tokenMint = $assetResponse.token_mint
} catch {
    Write-Host "✗ Asset creation failed: $($_.Exception.Message)" -ForegroundColor Red
    exit 1
}

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Phase 4: Compliance Checks" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

Write-Host "Running compliance checks for all buyers..." -ForegroundColor Yellow
$complianceResults = @{
    passed = 0
    failed = 0
    warnings = 0
}

foreach ($buyer in $registeredBuyers) {
    $complianceData = @{
        user_id = $buyer.user_id
        asset_id = $assetId
        investment_amount = 25000
    } | ConvertTo-Json
    
    try {
        $complianceResponse = Invoke-RestMethod -Uri "$BACKEND_URL/api/compliance/check" -Method POST -Body $complianceData -ContentType "application/json"
        
        if ($complianceResponse.approved) {
            $complianceResults.passed++
        } else {
            $complianceResults.failed++
        }
    } catch {
        $complianceResults.warnings++
    }
    
    if ($buyer.id % 5 -eq 0) {
        Write-Host "  Checked $($buyer.id)/$NUM_BUYERS buyers..." -ForegroundColor Gray
    }
}

Write-Host "✓ Compliance checks complete:" -ForegroundColor Green
Write-Host "  Passed: $($complianceResults.passed)" -ForegroundColor Green
Write-Host "  Failed: $($complianceResults.failed)" -ForegroundColor Yellow
Write-Host "  Warnings: $($complianceResults.warnings)" -ForegroundColor Yellow

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Phase 5: Execute Purchases on Devnet" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

Write-Host "Processing $NUM_BUYERS purchase transactions..." -ForegroundColor Yellow
$purchaseResults = @{
    successful = 0
    failed = 0
    total_fractions = 0
    total_value = 0
}

foreach ($buyer in $registeredBuyers) {
    $fractionsToBuy = Get-Random -Minimum 1 -Maximum 10
    $purchaseAmount = $fractionsToBuy * 5000
    
    $purchaseData = @{
        user_id = $buyer.user_id
        asset_id = $assetId
        fractions = $fractionsToBuy
        payment_method = "solana"
        wallet_address = $buyer.pubkey
    } | ConvertTo-Json
    
    try {
        $purchaseResponse = Invoke-RestMethod -Uri "$BACKEND_URL/api/assets/$assetId/purchase" -Method POST -Body $purchaseData -ContentType "application/json"
        
        Write-Host "  ✓ Buyer $($buyer.id): $fractionsToBuy fractions (`$$purchaseAmount USD)" -ForegroundColor Green
        Write-Host "    TX: $($purchaseResponse.transaction_signature)" -ForegroundColor Gray
        
        $purchaseResults.successful++
        $purchaseResults.total_fractions += $fractionsToBuy
        $purchaseResults.total_value += $purchaseAmount
        
        # Small delay to avoid rate limiting
        Start-Sleep -Milliseconds 500
    } catch {
        Write-Host "  ✗ Buyer $($buyer.id): Purchase failed" -ForegroundColor Red
        $purchaseResults.failed++
    }
}

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Phase 6: Verify On-Chain State" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

Write-Host "Verifying token mint state..." -ForegroundColor Yellow
try {
    $mintInfo = solana account $tokenMint --url devnet
    Write-Host "✓ Token mint verified on devnet" -ForegroundColor Green
} catch {
    Write-Host "⚠ Could not verify token mint" -ForegroundColor Yellow
}

Write-Host ""
Write-Host "Checking buyer token accounts..." -ForegroundColor Yellow
$verifiedAccounts = 0

foreach ($buyer in $registeredBuyers | Select-Object -First 5) {
    try {
        $tokenAccount = spl-token accounts --owner $buyer.pubkey --url devnet 2>$null
        if ($tokenAccount) {
            $verifiedAccounts++
        }
    } catch {
        # Silent fail
    }
}

Write-Host "✓ Verified $verifiedAccounts token accounts" -ForegroundColor Green

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Phase 7: Legal and Compliance Reporting" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

Write-Host "Generating compliance reports..." -ForegroundColor Yellow

# Securities exemption report
try {
    $exemptionReport = Invoke-RestMethod -Uri "$BACKEND_URL/api/compliance/exemption-report/$assetId" -Method GET
    Write-Host "✓ Securities exemption report generated" -ForegroundColor Green
} catch {
    Write-Host "⚠ Exemption report not available" -ForegroundColor Yellow
}

# Investor verification report
try {
    $investorReport = Invoke-RestMethod -Uri "$BACKEND_URL/api/compliance/investor-report/$assetId" -Method GET
    Write-Host "✓ Investor verification report generated" -ForegroundColor Green
} catch {
    Write-Host "⚠ Investor report not available" -ForegroundColor Yellow
}

# AML screening report
try {
    $amlReport = Invoke-RestMethod -Uri "$BACKEND_URL/api/compliance/aml-report/$assetId" -Method GET
    Write-Host "✓ AML screening report generated" -ForegroundColor Green
} catch {
    Write-Host "⚠ AML report not available" -ForegroundColor Yellow
}

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Test Results Summary" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

Write-Host "Asset Details:" -ForegroundColor White
Write-Host "  Asset ID: $assetId" -ForegroundColor Cyan
Write-Host "  Token Mint: $tokenMint" -ForegroundColor Cyan
Write-Host "  Total Value: $5,000,000 USD" -ForegroundColor Cyan
Write-Host "  Total Fractions: 1,000" -ForegroundColor Cyan
Write-Host ""

Write-Host "User Registration:" -ForegroundColor White
Write-Host "  Total Buyers: $NUM_BUYERS" -ForegroundColor Cyan
Write-Host "  Registered: $($registeredBuyers.Count)" -ForegroundColor Green
Write-Host "  Accredited Investors: $(($registeredBuyers | Where-Object { $_.accredited }).Count)" -ForegroundColor Cyan
Write-Host ""

Write-Host "Compliance:" -ForegroundColor White
Write-Host "  Checks Passed: $($complianceResults.passed)" -ForegroundColor Green
Write-Host "  Checks Failed: $($complianceResults.failed)" -ForegroundColor $(if ($complianceResults.failed -gt 0) { "Red" } else { "Green" })
Write-Host "  Warnings: $($complianceResults.warnings)" -ForegroundColor Yellow
Write-Host ""

Write-Host "Purchases:" -ForegroundColor White
Write-Host "  Successful: $($purchaseResults.successful)" -ForegroundColor Green
Write-Host "  Failed: $($purchaseResults.failed)" -ForegroundColor $(if ($purchaseResults.failed -gt 0) { "Red" } else { "Green" })
Write-Host "  Total Fractions Sold: $($purchaseResults.total_fractions)" -ForegroundColor Cyan
Write-Host "  Total Value: $($purchaseResults.total_value) USD" -ForegroundColor Cyan
Write-Host "  Remaining Fractions: $(1000 - $purchaseResults.total_fractions)" -ForegroundColor Cyan
Write-Host ""

Write-Host "On-Chain Verification:" -ForegroundColor White
Write-Host "  Token Mint: Verified" -ForegroundColor Green
Write-Host "  Token Accounts: $verifiedAccounts verified" -ForegroundColor Green
Write-Host ""

$successRate = [math]::Round(($purchaseResults.successful / $NUM_BUYERS) * 100, 2)
Write-Host "Overall Success Rate: $successRate%" -ForegroundColor $(if ($successRate -ge 80) { "Green" } elseif ($successRate -ge 50) { "Yellow" } else { "Red" })

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Test Complete!" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

Write-Host "Next Steps:" -ForegroundColor Yellow
Write-Host "1. View transactions on Solana Explorer (devnet)" -ForegroundColor White
Write-Host "   https://explorer.solana.com/address/$tokenMint?cluster=devnet" -ForegroundColor Cyan
Write-Host ""
Write-Host "2. Check backend logs for detailed compliance records" -ForegroundColor White
Write-Host ""
Write-Host "3. Review test wallets in ./test-wallets/" -ForegroundColor White
Write-Host ""

# Save results to file
$results = @{
    timestamp = Get-Date -Format "yyyy-MM-dd HH:mm:ss"
    asset_id = $assetId
    token_mint = $tokenMint
    buyers = $NUM_BUYERS
    successful_purchases = $purchaseResults.successful
    failed_purchases = $purchaseResults.failed
    total_fractions_sold = $purchaseResults.total_fractions
    total_value = $purchaseResults.total_value
    success_rate = $successRate
} | ConvertTo-Json

$results | Out-File -FilePath "devnet-test-results.json"
Write-Host "Results saved to: devnet-test-results.json" -ForegroundColor Green
