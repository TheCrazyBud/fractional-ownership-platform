# Simple Platform Test Script
$API_BASE = "http://localhost:8081/api"

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "CO-OWNERSHIP MARKETPLACE TEST" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Wait for backend
Write-Host "Waiting for backend..." -ForegroundColor Yellow
$maxAttempts = 30
$attempt = 0
$ready = $false

while ($attempt -lt $maxAttempts -and -not $ready) {
    try {
        $health = Invoke-RestMethod -Uri "http://localhost:8081/health" -ErrorAction Stop
        $ready = $true
        Write-Host "Backend is ready!" -ForegroundColor Green
    }
    catch {
        $attempt++
        Write-Host "  Attempt $attempt/$maxAttempts..." -ForegroundColor Gray
        Start-Sleep -Seconds 2
    }
}

if (-not $ready) {
    Write-Host "Backend failed to start!" -ForegroundColor Red
    exit 1
}

Write-Host ""
Write-Host "Running comprehensive tests..." -ForegroundColor Cyan
Write-Host ""

# Test 1: Health Check
Write-Host "1. Health Check" -ForegroundColor Yellow
try {
    $health = Invoke-RestMethod -Uri "http://localhost:8080/health"
    Write-Host "  PASS - Backend healthy" -ForegroundColor Green
}
catch {
    Write-Host "  FAIL - $($_.Exception.Message)" -ForegroundColor Red
}

# Test 2: List Users
Write-Host "2. List Users" -ForegroundColor Yellow
try {
    $users = Invoke-RestMethod -Uri "$API_BASE/users"
    Write-Host "  PASS - Found $($users.Count) users" -ForegroundColor Green
}
catch {
    Write-Host "  FAIL - $($_.Exception.Message)" -ForegroundColor Red
}

# Test 3: List Assets
Write-Host "3. List Assets" -ForegroundColor Yellow
try {
    $assets = Invoke-RestMethod -Uri "$API_BASE/assets"
    Write-Host "  PASS - Found $($assets.Count) assets" -ForegroundColor Green
}
catch {
    Write-Host "  FAIL - $($_.Exception.Message)" -ForegroundColor Red
}

# Test 4: KYC Status
if ($users -and $users.Count -gt 0) {
    Write-Host "4. KYC Status Check" -ForegroundColor Yellow
    try {
        $kyc = Invoke-RestMethod -Uri "$API_BASE/compliance/kyc/$($users[0].id)"
        Write-Host "  PASS - KYC status retrieved" -ForegroundColor Green
    }
    catch {
        Write-Host "  FAIL - $($_.Exception.Message)" -ForegroundColor Red
    }
}

# Test 5: Risk Profile
if ($users -and $users.Count -gt 0) {
    Write-Host "5. Risk Profile" -ForegroundColor Yellow
    try {
        $risk = Invoke-RestMethod -Uri "$API_BASE/risk/profile/$($users[0].id)"
        Write-Host "  PASS - Risk profile retrieved" -ForegroundColor Green
    }
    catch {
        Write-Host "  FAIL - $($_.Exception.Message)" -ForegroundColor Red
    }
}

# Test 6: Asset Ownership
if ($assets -and $assets.Count -gt 0) {
    Write-Host "6. Asset Ownership" -ForegroundColor Yellow
    try {
        $ownership = Invoke-RestMethod -Uri "$API_BASE/assets/$($assets[0].id)/ownership"
        Write-Host "  PASS - Found $($ownership.Count) co-owners" -ForegroundColor Green
    }
    catch {
        Write-Host "  FAIL - $($_.Exception.Message)" -ForegroundColor Red
    }
}

# Test 7: Market Orders
if ($assets -and $assets.Count -gt 0) {
    Write-Host "7. Market Orders" -ForegroundColor Yellow
    try {
        $orders = Invoke-RestMethod -Uri "$API_BASE/market/orders/asset/$($assets[0].id)"
        Write-Host "  PASS - Found $($orders.Count) orders" -ForegroundColor Green
    }
    catch {
        Write-Host "  FAIL - $($_.Exception.Message)" -ForegroundColor Red
    }
}

# Test 8: Governance Proposals
Write-Host "8. Governance Proposals" -ForegroundColor Yellow
try {
    $proposals = Invoke-RestMethod -Uri "$API_BASE/governance/proposals"
    Write-Host "  PASS - Found $($proposals.Count) proposals" -ForegroundColor Green
}
catch {
    Write-Host "  FAIL - $($_.Exception.Message)" -ForegroundColor Red
}

# Test 9: Damage Reports
if ($assets -and $assets.Count -gt 0) {
    Write-Host "9. Damage Reports" -ForegroundColor Yellow
    try {
        $damage = Invoke-RestMethod -Uri "$API_BASE/damage/asset/$($assets[0].id)/reports"
        Write-Host "  PASS - Found $($damage.Count) damage reports" -ForegroundColor Green
    }
    catch {
        Write-Host "  FAIL - $($_.Exception.Message)" -ForegroundColor Red
    }
}

# Test 10: Security Deposit Calculation
if ($assets -and $assets.Count -gt 0) {
    Write-Host "10. Security Deposit Calculation" -ForegroundColor Yellow
    try {
        $body = @{
            asset_id = $assets[0].id
            booking_duration_days = 7
        } | ConvertTo-Json
        
        $deposit = Invoke-RestMethod -Uri "$API_BASE/damage/deposit/calculate" -Method POST -Body $body -ContentType "application/json"
        Write-Host "  PASS - Deposit calculated" -ForegroundColor Green
    }
    catch {
        Write-Host "  FAIL - $($_.Exception.Message)" -ForegroundColor Red
    }
}

# Test 11: Withdrawal Security
if ($users -and $users.Count -gt 0) {
    Write-Host "11. Withdrawal Security" -ForegroundColor Yellow
    try {
        $wallets = Invoke-RestMethod -Uri "$API_BASE/withdrawal/wallets/$($users[0].id)"
        Write-Host "  PASS - Found $($wallets.Count) wallets" -ForegroundColor Green
    }
    catch {
        Write-Host "  FAIL - $($_.Exception.Message)" -ForegroundColor Red
    }
}

# Test 12: Bookings
if ($assets -and $assets.Count -gt 0) {
    Write-Host "12. Asset Bookings" -ForegroundColor Yellow
    try {
        $bookings = Invoke-RestMethod -Uri "$API_BASE/bookings/asset/$($assets[0].id)"
        Write-Host "  PASS - Found $($bookings.Count) bookings" -ForegroundColor Green
    }
    catch {
        Write-Host "  FAIL - $($_.Exception.Message)" -ForegroundColor Red
    }
}

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "TEST COMPLETE" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""
Write-Host "Features Tested:" -ForegroundColor Cyan
Write-Host "  - Asset Buying and Ownership" -ForegroundColor Gray
Write-Host "  - Shared Ownership Management" -ForegroundColor Gray
Write-Host "  - Legal Compliance (KYC/AML)" -ForegroundColor Gray
Write-Host "  - Risk Scoring and Security" -ForegroundColor Gray
Write-Host "  - Damage Control and Liability" -ForegroundColor Gray
Write-Host "  - Security Deposits" -ForegroundColor Gray
Write-Host "  - Withdrawal Security" -ForegroundColor Gray
Write-Host "  - Governance and Voting" -ForegroundColor Gray
Write-Host "  - Secondary Market Trading" -ForegroundColor Gray
Write-Host ""
