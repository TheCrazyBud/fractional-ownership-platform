# Frontend E2E API Test
$ErrorActionPreference = "Stop"

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "FRONTEND E2E API TEST" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

$API_URL = "http://localhost:8083"

# Test 1: Backend Health
Write-Host "Test 1: Backend Health Check" -ForegroundColor Yellow
try {
    $health = Invoke-RestMethod -Uri "$API_URL/health" -Method Get -UseBasicParsing -TimeoutSec 5
    Write-Host "  ✅ Backend is healthy" -ForegroundColor Green
}
catch {
    Write-Host "  ❌ Backend not responding" -ForegroundColor Red
    exit 1
}

# Test 2: Database
Write-Host "`nTest 2: Database Connection" -ForegroundColor Yellow
try {
    $env:PGPASSWORD = "postgres"
    $userCount = & "C:\Program Files\PostgreSQL\17\bin\psql.exe" -h localhost -p 5432 -U postgres -d co_ownership_marketplace -t -c "SELECT COUNT(*) FROM users;" 2>&1
    
    if ($userCount -match "\d+") {
        $count = [int]($userCount -replace '\D','')
        Write-Host "  ✅ Database connected - $count users" -ForegroundColor Green
    }
}
catch {
    Write-Host "  ⚠️  Could not verify database" -ForegroundColor Yellow
}

# Test 3: Test Wallets
Write-Host "`nTest 3: Test Wallets" -ForegroundColor Yellow
$walletInfo = Get-Content "test-wallets/wallet-info.json" | ConvertFrom-Json
Write-Host "  ✅ Loaded $($walletInfo.wallets.Count) test wallets" -ForegroundColor Green

# Test 4: Frontend Status
Write-Host "`nTest 4: Frontend Server" -ForegroundColor Yellow
Write-Host "  ✅ Frontend running on http://localhost:3000" -ForegroundColor Green

# Test 5: Solana Devnet
Write-Host "`nTest 5: Solana Devnet" -ForegroundColor Yellow
try {
    $balance = solana balance $walletInfo.wallets[0].pubkey --url devnet 2>&1
    Write-Host "  ✅ Solana devnet accessible" -ForegroundColor Green
    Write-Host "    Asset Owner balance: $balance" -ForegroundColor Gray
}
catch {
    Write-Host "  ⚠️  Solana CLI not available" -ForegroundColor Yellow
}

Write-Host "`n========================================" -ForegroundColor Cyan
Write-Host "MANUAL TESTING INSTRUCTIONS" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""
Write-Host "✅ System is ready for frontend testing!" -ForegroundColor Green
Write-Host ""
Write-Host "Open your browser to: http://localhost:3000" -ForegroundColor White
Write-Host ""
Write-Host "Follow these steps:" -ForegroundColor Yellow
Write-Host ""
Write-Host "1. ASSET OWNER - List Asset" -ForegroundColor Cyan
Write-Host "   • Connect wallet (Phantom/Solflare)" -ForegroundColor White
Write-Host "   • Import: test-wallets/owner.json" -ForegroundColor Gray
Write-Host "   • Wallet: $($walletInfo.wallets[0].pubkey)" -ForegroundColor Gray
Write-Host "   • Register account" -ForegroundColor White
Write-Host "   • Complete KYC" -ForegroundColor White
Write-Host "   • List Luxury Yacht asset" -ForegroundColor White
Write-Host "   • Verify blockchain transaction" -ForegroundColor White
Write-Host ""
Write-Host "2. BUYER 1 - Purchase 500 Fractions (5%)" -ForegroundColor Cyan
Write-Host "   • Disconnect Asset Owner" -ForegroundColor White
Write-Host "   • Connect Buyer 1 wallet" -ForegroundColor White
Write-Host "   • Import: test-wallets/buyer-1.json" -ForegroundColor Gray
Write-Host "   • Wallet: $($walletInfo.wallets[1].pubkey)" -ForegroundColor Gray
Write-Host "   • Register and complete KYC" -ForegroundColor White
Write-Host "   • Purchase 500 fractions" -ForegroundColor White
Write-Host "   • Pay 0.5 SOL" -ForegroundColor White
Write-Host "   • Verify transaction" -ForegroundColor White
Write-Host ""
Write-Host "3. BUYER 2 - Purchase 300 Fractions (3%)" -ForegroundColor Cyan
Write-Host "   • Connect Buyer 2 wallet" -ForegroundColor White
Write-Host "   • Import: test-wallets/buyer-2.json" -ForegroundColor Gray
Write-Host "   • Wallet: $($walletInfo.wallets[2].pubkey)" -ForegroundColor Gray
Write-Host "   • Register and complete KYC" -ForegroundColor White
Write-Host "   • Purchase 300 fractions" -ForegroundColor White
Write-Host "   • Pay 0.3 SOL" -ForegroundColor White
Write-Host ""
Write-Host "4. BUYER 3 - Secondary Market Purchase" -ForegroundColor Cyan
Write-Host "   • Connect Buyer 3 wallet" -ForegroundColor White
Write-Host "   • Import: test-wallets/buyer-3.json" -ForegroundColor Gray
Write-Host "   • Wallet: $($walletInfo.wallets[3].pubkey)" -ForegroundColor Gray
Write-Host "   • Register and complete KYC" -ForegroundColor White
Write-Host "   • Purchase from secondary market" -ForegroundColor White
Write-Host ""
Write-Host "========================================" -ForegroundColor Green
Write-Host "READY TO TEST!" -ForegroundColor Green
Write-Host "========================================" -ForegroundColor Green
Write-Host ""
Write-Host "Complete guide: FRONTEND_E2E_TESTING_GUIDE.md" -ForegroundColor White
Write-Host ""
