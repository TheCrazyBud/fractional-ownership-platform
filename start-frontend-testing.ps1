# Start Frontend for E2E Testing
$ErrorActionPreference = "Stop"

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "FRONTEND E2E TESTING SETUP" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Check if backend is running
Write-Host "Checking backend status..." -ForegroundColor Yellow
try {
    $response = Invoke-RestMethod -Uri "http://localhost:8083/health" -Method Get -TimeoutSec 5
    Write-Host "✅ Backend is running on port 8083" -ForegroundColor Green
    Write-Host ""
}
catch {
    Write-Host "❌ Backend is not running!" -ForegroundColor Red
    Write-Host "Please start the backend first:" -ForegroundColor Yellow
    Write-Host "  cd backend" -ForegroundColor Gray
    Write-Host "  cargo run" -ForegroundColor Gray
    Write-Host ""
    exit 1
}

# Check database
Write-Host "Checking database..." -ForegroundColor Yellow
try {
    $env:PGPASSWORD = "postgres"
    $userCount = & "C:\Program Files\PostgreSQL\17\bin\psql.exe" -h localhost -p 5432 -U postgres -d co_ownership_marketplace -t -c "SELECT COUNT(*) FROM users;" 2>&1
    
    if ($userCount -match "\d+") {
        $count = [int]($userCount -replace '\D','')
        Write-Host "✅ Database connected - $count users found" -ForegroundColor Green
        Write-Host ""
    }
}
catch {
    Write-Host "⚠️  Could not verify database" -ForegroundColor Yellow
    Write-Host ""
}

# Check test wallets
Write-Host "Checking test wallets..." -ForegroundColor Yellow
if (Test-Path "test-wallets/wallet-info.json") {
    $walletInfo = Get-Content "test-wallets/wallet-info.json" | ConvertFrom-Json
    Write-Host "✅ Found $($walletInfo.wallets.Count) test wallets" -ForegroundColor Green
    Write-Host ""
    
    Write-Host "Test Wallet Addresses:" -ForegroundColor Cyan
    foreach ($wallet in $walletInfo.wallets) {
        Write-Host "  $($wallet.name): $($wallet.pubkey)" -ForegroundColor Gray
    }
    Write-Host ""
}
else {
    Write-Host "❌ Test wallets not found!" -ForegroundColor Red
    Write-Host "Run: .\create-test-wallets.ps1" -ForegroundColor Yellow
    Write-Host ""
}

# Check frontend dependencies
Write-Host "Checking frontend dependencies..." -ForegroundColor Yellow
if (Test-Path "frontend/node_modules") {
    Write-Host "✅ Frontend dependencies installed" -ForegroundColor Green
}
else {
    Write-Host "⚠️  Installing frontend dependencies..." -ForegroundColor Yellow
    Set-Location frontend
    npm install
    Set-Location ..
    Write-Host "✅ Dependencies installed" -ForegroundColor Green
}
Write-Host ""

# Display configuration
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "CONFIGURATION" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""
Write-Host "Frontend URL: http://localhost:3000" -ForegroundColor White
Write-Host "Backend API: http://localhost:8083" -ForegroundColor White
Write-Host "Blockchain: Solana Devnet" -ForegroundColor White
Write-Host "Explorer: https://explorer.solana.com/?cluster=devnet" -ForegroundColor White
Write-Host ""

# Display testing instructions
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "TESTING INSTRUCTIONS" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""
Write-Host "1. Frontend will start on http://localhost:3000" -ForegroundColor Yellow
Write-Host "2. Follow the guide in FRONTEND_E2E_TESTING_GUIDE.md" -ForegroundColor Yellow
Write-Host "3. Test the complete flow:" -ForegroundColor Yellow
Write-Host "   - Asset Owner: List asset" -ForegroundColor Gray
Write-Host "   - Buyer 1: Register, KYC, Purchase 500 fractions" -ForegroundColor Gray
Write-Host "   - Buyer 2: Register, KYC, Purchase 300 fractions" -ForegroundColor Gray
Write-Host "   - Buyer 3: Register, KYC, Purchase from secondary market" -ForegroundColor Gray
Write-Host "   - Verify all transactions on blockchain" -ForegroundColor Gray
Write-Host ""

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "STARTING FRONTEND" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Start frontend
Set-Location frontend
Write-Host "Starting Next.js development server..." -ForegroundColor Yellow
Write-Host ""
Write-Host "Press Ctrl+C to stop the server" -ForegroundColor Gray
Write-Host ""

npm run dev
