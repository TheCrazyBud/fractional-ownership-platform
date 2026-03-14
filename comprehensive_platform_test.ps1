# Comprehensive Co-Ownership Marketplace Platform Test
# Tests all features including Phase 1 and Phase 2 security implementations

$API_BASE = "http://localhost:8081/api"
$TEST_RESULTS = @()

function Add-TestResult {
    param([string]$Test, [string]$Status, [string]$Details)
    $script:TEST_RESULTS += [PSCustomObject]@{
        Test = $Test
        Status = $Status
        Details = $Details
    }
}

function Test-APIEndpoint {
    param(
        [string]$Name,
        [string]$Method,
        [string]$Url,
        [object]$Body = $null,
        [hashtable]$Headers = @{}
    )
    
    Write-Host "  Testing: $Name" -ForegroundColor Yellow
    
    try {
        $params = @{
            Uri = $Url
            Method = $Method
            Headers = $Headers
            ContentType = "application/json"
            ErrorAction = "Stop"
        }
        
        if ($Body) {
            $params.Body = ($Body | ConvertTo-Json -Depth 10)
        }
        
        $response = Invoke-RestMethod @params
        Write-Host "    ✓ PASS" -ForegroundColor Green
        Add-TestResult -Test $Name -Status "PASS" -Details "Success"
        return $response
    }
    catch {
        $errorMsg = $_.Exception.Message
        Write-Host "    ✗ FAIL: $errorMsg" -ForegroundColor Red
        Add-TestResult -Test $Name -Status "FAIL" -Details $errorMsg
        return $null
    }
}
}

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "CO-OWNERSHIP MARKETPLACE" -ForegroundColor Cyan
Write-Host "COMPREHENSIVE PLATFORM TEST" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""
Write-Host "Testing Backend: $API_BASE" -ForegroundColor Gray
Write-Host ""

# ============================================
# TEST SECTION 1: HEALTH AND CONNECTIVITY
# ============================================
Write-Host "SECTION 1: HEALTH AND CONNECTIVITY" -ForegroundColor Cyan
Write-Host "----------------------------------------"
$health = Test-APIEndpoint -Name "Backend Health Check" -Method "GET" -Url "http://localhost:8081/health"
if ($health) {
    Write-Host "    Service: $($health.service)" -ForegroundColor Gray
    Write-Host "    Version: $($health.version)" -ForegroundColor Gray
}
Write-Host ""

# ============================================
# TEST SECTION 2: USER MANAGEMENT
# ============================================
Write-Host "SECTION 2: USER MANAGEMENT" -ForegroundColor Cyan
Write-Host "----------------------------------------"

# List existing users
$users = Test-APIEndpoint -Name "List All Users" -Method "GET" -Url "$API_BASE/users"
if ($users) {
    Write-Host "    Found $($users.Count) users" -ForegroundColor Gray
}

# Register new test user
$timestamp = Get-Date -Format "yyyyMMddHHmmss"
$newUser = @{
    email = "testuser_$timestamp@test.com"
    password = "SecurePass123!"
    full_name = "Test User $timestamp"
    wallet_address = "TestWallet$timestamp"
}
$registeredUser = Test-APIEndpoint -Name "Register New User" -Method "POST" -Url "$API_BASE/users/register" -Body $newUser

if ($registeredUser) {
    Write-Host "    New User ID: $($registeredUser.id)" -ForegroundColor Gray
    
    # Login with new user
    $loginData = @{
        email = $newUser.email
        password = $newUser.password
    }
    $loginResponse = Test-APIEndpoint -Name "User Login" -Method "POST" -Url "$API_BASE/auth/login" -Body $loginData
    
    if ($loginResponse) {
        $authToken = $loginResponse.token
        $authHeaders = @{ "Authorization" = "Bearer $authToken" }
        Write-Host "    Auth token obtained" -ForegroundColor Gray
    }
}

# Get user profile
if ($users -and $users.Count -gt 0) {
    $testUserId = $users[0].id
    Test-APIEndpoint -Name "Get User Profile" -Method "GET" -Url "$API_BASE/users/$testUserId"
}

Write-Host ""

# ============================================
# TEST SECTION 3: COMPLIANCE AND KYC (PHASE 1)
# ============================================
Write-Host "SECTION 3: COMPLIANCE AND KYC (Phase 1 Security)" -ForegroundColor Cyan
Write-Host "----------------------------------------"

if ($users -and $users.Count -gt 0) {
    $testUserId = $users[0].id
    
    # Get KYC status
    Test-APIEndpoint -Name "Get User KYC Status" -Method "GET" -Url "$API_BASE/compliance/kyc/$testUserId"
    
    # Get AML status
    Test-APIEndpoint -Name "Get User AML Status" -Method "GET" -Url "$API_BASE/compliance/aml/$testUserId"
    
    # Get all compliance records
    $compliance = Test-APIEndpoint -Name "Get User Compliance Records" -Method "GET" -Url "$API_BASE/compliance/user/$testUserId"
    if ($compliance) {
        Write-Host "    Compliance records: $($compliance.Count)" -ForegroundColor Gray
    }
    
    # Check jurisdiction
    Test-APIEndpoint -Name "Get User Jurisdiction" -Method "GET" -Url "$API_BASE/compliance/jurisdiction/$testUserId"
}

Write-Host ""

# ============================================
# TEST SECTION 4: RISK SCORING (PHASE 1)
# ============================================
Write-Host "SECTION 4: RISK SCORING AND ANOMALY DETECTION (Phase 1)" -ForegroundColor Cyan
Write-Host "----------------------------------------"

if ($users -and $users.Count -gt 0) {
    $testUserId = $users[0].id
    
    # Get risk profile
    Test-APIEndpoint -Name "Get User Risk Profile" -Method "GET" -Url "$API_BASE/risk/profile/$testUserId"
    
    # Get risk score
    Test-APIEndpoint -Name "Calculate Risk Score" -Method "POST" -Url "$API_BASE/risk/calculate/$testUserId"
    
    # Get high risk users
    Test-APIEndpoint -Name "Get High Risk Users" -Method "GET" -Url "$API_BASE/risk/high-risk?limit=10"
    
    # Get risk statistics
    Test-APIEndpoint -Name "Get Risk Statistics" -Method "GET" -Url "$API_BASE/risk/statistics"
    
    # Get user anomalies
    Test-APIEndpoint -Name "Get User Anomalies" -Method "GET" -Url "$API_BASE/risk/anomalies/user/$testUserId"
    
    # Get user devices
    Test-APIEndpoint -Name "Get User Devices" -Method "GET" -Url "$API_BASE/risk/devices/$testUserId"
}

Write-Host ""

# ============================================
# TEST SECTION 5: ASSET MANAGEMENT
# ============================================
Write-Host "SECTION 5: ASSET MANAGEMENT" -ForegroundColor Cyan
Write-Host "----------------------------------------"

# List all assets
$assets = Test-APIEndpoint -Name "List All Assets" -Method "GET" -Url "$API_BASE/assets"
if ($assets) {
    Write-Host "    Found $($assets.Count) assets" -ForegroundColor Gray
}

# Get asset details
if ($assets -and $assets.Count -gt 0) {
    $testAsset = $assets[0]
    $assetDetail = Test-APIEndpoint -Name "Get Asset Details" -Method "GET" -Url "$API_BASE/assets/$($testAsset.id)"
    
    if ($assetDetail) {
        Write-Host "    Asset: $($assetDetail.title)" -ForegroundColor Gray
        Write-Host "    Valuation: `$$($assetDetail.valuation)" -ForegroundColor Gray
        Write-Host "    Type: $($assetDetail.asset_type)" -ForegroundColor Gray
        Write-Host "    Total Fractions: $($assetDetail.total_fractions)" -ForegroundColor Gray
        Write-Host "    Available: $($assetDetail.available_fractions)" -ForegroundColor Gray
    }
    
    # Get asset ownership
    $ownership = Test-APIEndpoint -Name "Get Asset Ownership" -Method "GET" -Url "$API_BASE/assets/$($testAsset.id)/ownership"
    if ($ownership) {
        Write-Host "    Owners: $($ownership.Count)" -ForegroundColor Gray
    }
    
    # Get asset documents
    Test-APIEndpoint -Name "Get Asset Documents" -Method "GET" -Url "$API_BASE/assets/$($testAsset.id)/documents"
    
    # Get asset verification status
    Test-APIEndpoint -Name "Get Asset Verification" -Method "GET" -Url "$API_BASE/assets/$($testAsset.id)/verification"
}

Write-Host ""

# ============================================
# TEST SECTION 6: SECONDARY MARKET
# ============================================
Write-Host "SECTION 6: SECONDARY MARKET" -ForegroundColor Cyan
Write-Host "----------------------------------------"

if ($assets -and $assets.Count -gt 0) {
    $testAsset = $assets[0]
    
    # Get market orders for asset
    $orders = Test-APIEndpoint -Name "Get Asset Market Orders" -Method "GET" -Url "$API_BASE/market/orders/asset/$($testAsset.id)"
    if ($orders) {
        Write-Host "    Active orders: $($orders.Count)" -ForegroundColor Gray
    }
    
    # Get all market orders
    Test-APIEndpoint -Name "Get All Market Orders" -Method "GET" -Url "$API_BASE/market/orders"
}

if ($users -and $users.Count -gt 0) {
    $testUserId = $users[0].id
    
    # Get user's sell orders
    Test-APIEndpoint -Name "Get User Sell Orders" -Method "GET" -Url "$API_BASE/market/orders/seller/$testUserId"
}

Write-Host ""

# ============================================
# TEST SECTION 7: GOVERNANCE
# ============================================
Write-Host "SECTION 7: GOVERNANCE AND PROPOSALS" -ForegroundColor Cyan
Write-Host "----------------------------------------"

# List all proposals
$proposals = Test-APIEndpoint -Name "List All Proposals" -Method "GET" -Url "$API_BASE/governance/proposals"
if ($proposals) {
    Write-Host "    Found $($proposals.Count) proposals" -ForegroundColor Gray
}

# Get proposals by status
Test-APIEndpoint -Name "Get Active Proposals" -Method "GET" -Url "$API_BASE/governance/proposals?status=active"
Test-APIEndpoint -Name "Get Pending Proposals" -Method "GET" -Url "$API_BASE/governance/proposals?status=pending"

# Get proposal details
if ($proposals -and $proposals.Count -gt 0) {
    $testProposal = $proposals[0]
    Test-APIEndpoint -Name "Get Proposal Details" -Method "GET" -Url "$API_BASE/governance/proposals/$($testProposal.id)"
    
    # Get proposal votes
    Test-APIEndpoint -Name "Get Proposal Votes" -Method "GET" -Url "$API_BASE/governance/proposals/$($testProposal.id)/votes"
}

Write-Host ""

# ============================================
# TEST SECTION 8: REVENUE DISTRIBUTION
# ============================================
Write-Host "SECTION 8: REVENUE DISTRIBUTION" -ForegroundColor Cyan
Write-Host "----------------------------------------"

if ($assets -and $assets.Count -gt 0) {
    $testAsset = $assets[0]
    
    # Get asset revenue records
    $revenue = Test-APIEndpoint -Name "Get Asset Revenue" -Method "GET" -Url "$API_BASE/revenue/asset/$($testAsset.id)"
    if ($revenue) {
        Write-Host "    Revenue records: $($revenue.Count)" -ForegroundColor Gray
    }
    
    # Get revenue distributions
    Test-APIEndpoint -Name "Get Asset Distributions" -Method "GET" -Url "$API_BASE/revenue/distributions/asset/$($testAsset.id)"
}

if ($users -and $users.Count -gt 0) {
    $testUserId = $users[0].id
    
    # Get user distributions
    Test-APIEndpoint -Name "Get User Distributions" -Method "GET" -Url "$API_BASE/revenue/distributions/user/$testUserId"
}

Write-Host ""

# ============================================
# TEST SECTION 9: DAMAGE REPORTING (PHASE 2)
# ============================================
Write-Host "SECTION 9: DAMAGE REPORTING AND LIABILITY (Phase 2)" -ForegroundColor Cyan
Write-Host "----------------------------------------"

if ($assets -and $assets.Count -gt 0) {
    $testAsset = $assets[0]
    
    # Get damage reports for asset
    $damageReports = Test-APIEndpoint -Name "Get Asset Damage Reports" -Method "GET" -Url "$API_BASE/damage/asset/$($testAsset.id)/reports"
    if ($damageReports) {
        Write-Host "    Damage reports: $($damageReports.Count)" -ForegroundColor Gray
    }
    
    # Get damage reports by status
    Test-APIEndpoint -Name "Get Pending Damage Reports" -Method "GET" -Url "$API_BASE/damage/reports?status=pending"
    Test-APIEndpoint -Name "Get Assessed Damage Reports" -Method "GET" -Url "$API_BASE/damage/reports?status=assessed"
    
    # Get damage statistics
    Test-APIEndpoint -Name "Get Asset Damage Statistics" -Method "GET" -Url "$API_BASE/damage/asset/$($testAsset.id)/statistics"
}

if ($users -and $users.Count -gt 0) {
    $testUserId = $users[0].id
    
    # Get user liability allocations
    Test-APIEndpoint -Name "Get User Liability Allocations" -Method "GET" -Url "$API_BASE/damage/allocations/user/$testUserId"
}

Write-Host ""

# ============================================
# TEST SECTION 10: SECURITY DEPOSITS (PHASE 2)
# ============================================
Write-Host "SECTION 10: SECURITY DEPOSITS (Phase 2)" -ForegroundColor Cyan
Write-Host "----------------------------------------"

if ($assets -and $assets.Count -gt 0) {
    $testAsset = $assets[0]
    
    # Calculate deposit amount
    $depositCalc = @{
        asset_id = $testAsset.id
        booking_duration_days = 7
    }
    $depositAmount = Test-APIEndpoint -Name "Calculate Security Deposit" -Method "POST" -Url "$API_BASE/damage/deposit/calculate" -Body $depositCalc
    if ($depositAmount) {
        Write-Host "    Deposit amount: `$$($depositAmount.amount)" -ForegroundColor Gray
    }
}

Write-Host ""

# ============================================
# TEST SECTION 11: WITHDRAWAL SECURITY (PHASE 1)
# ============================================
Write-Host "SECTION 11: WITHDRAWAL SECURITY (Phase 1)" -ForegroundColor Cyan
Write-Host "----------------------------------------"

if ($users -and $users.Count -gt 0) {
    $testUserId = $users[0].id
    
    # Get user wallets
    $wallets = Test-APIEndpoint -Name "Get User Wallets" -Method "GET" -Url "$API_BASE/withdrawal/wallets/$testUserId"
    if ($wallets) {
        Write-Host "    User wallets: $($wallets.Count)" -ForegroundColor Gray
    }
    
    # Get user withdrawals
    Test-APIEndpoint -Name "Get User Withdrawals" -Method "GET" -Url "$API_BASE/withdrawal/user/$testUserId"
    
    # Get withdrawal statistics
    Test-APIEndpoint -Name "Get Withdrawal Statistics" -Method "GET" -Url "$API_BASE/withdrawal/statistics"
}

Write-Host ""

# ============================================
# TEST SECTION 12: BOOKING AND USAGE
# ============================================
Write-Host "SECTION 12: BOOKING AND USAGE SCHEDULING" -ForegroundColor Cyan
Write-Host "----------------------------------------"

if ($assets -and $assets.Count -gt 0) {
    $testAsset = $assets[0]
    
    # Get asset bookings
    $bookings = Test-APIEndpoint -Name "Get Asset Bookings" -Method "GET" -Url "$API_BASE/bookings/asset/$($testAsset.id)"
    if ($bookings) {
        Write-Host "    Bookings: $($bookings.Count)" -ForegroundColor Gray
    }
    
    # Get available booking slots
    Test-APIEndpoint -Name "Get Available Booking Slots" -Method "GET" -Url "$API_BASE/bookings/asset/$($testAsset.id)/available"
}

if ($users -and $users.Count -gt 0) {
    $testUserId = $users[0].id
    
    # Get user bookings
    Test-APIEndpoint -Name "Get User Bookings" -Method "GET" -Url "$API_BASE/bookings/user/$testUserId"
}

Write-Host ""

# ============================================
# TEST SECTION 13: ANALYTICS AND REPORTING
# ============================================
Write-Host "SECTION 13: ANALYTICS AND REPORTING" -ForegroundColor Cyan
Write-Host "----------------------------------------"

if ($users -and $users.Count -gt 0) {
    $testUserId = $users[0].id
    
    # Get portfolio valuation
    Test-APIEndpoint -Name "Get Portfolio Valuation" -Method "GET" -Url "$API_BASE/analytics/portfolio/$testUserId/valuation"
    
    # Get performance metrics
    Test-APIEndpoint -Name "Get Performance Metrics" -Method "GET" -Url "$API_BASE/analytics/portfolio/$testUserId/performance"
    
    # Get income tracking
    Test-APIEndpoint -Name "Get Income Tracking" -Method "GET" -Url "$API_BASE/analytics/portfolio/$testUserId/income"
}

Write-Host ""

# ============================================
# TEST SECTION 14: PAYMENT MONITORING
# ============================================
Write-Host "SECTION 14: MULTI-CHAIN PAYMENT MONITORING" -ForegroundColor Cyan
Write-Host "----------------------------------------"

# Get payment records
Test-APIEndpoint -Name "Get All Payments" -Method "GET" -Url "$API_BASE/payments"

if ($users -and $users.Count -gt 0) {
    $testUserId = $users[0].id
    
    # Get user payments
    Test-APIEndpoint -Name "Get User Payments" -Method "GET" -Url "$API_BASE/payments/user/$testUserId"
}

Write-Host ""

# ============================================
# GENERATE TEST SUMMARY
# ============================================
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "TEST SUMMARY" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

$passCount = ($TEST_RESULTS | Where-Object { $_.Status -eq "PASS" }).Count
$failCount = ($TEST_RESULTS | Where-Object { $_.Status -eq "FAIL" }).Count
$totalCount = $TEST_RESULTS.Count
$passRate = [math]::Round(($passCount / $totalCount) * 100, 2)

Write-Host "Total Tests Run: $totalCount" -ForegroundColor White
Write-Host "Passed: $passCount" -ForegroundColor Green
Write-Host "Failed: $failCount" -ForegroundColor Red
Write-Host "Pass Rate: $passRate%" -ForegroundColor $(if ($passRate -ge 80) { "Green" } elseif ($passRate -ge 60) { "Yellow" } else { "Red" })
Write-Host ""

if ($failCount -gt 0) {
    Write-Host "Failed Tests:" -ForegroundColor Red
    Write-Host "----------------------------------------"
    $TEST_RESULTS | Where-Object { $_.Status -eq "FAIL" } | ForEach-Object {
        Write-Host "  ✗ $($_.Test)" -ForegroundColor Red
        Write-Host "    Error: $($_.Details)" -ForegroundColor Gray
    }
    Write-Host ""
}

Write-Host "Detailed Test Results:" -ForegroundColor Cyan
Write-Host "----------------------------------------"
$TEST_RESULTS | Format-Table -AutoSize

# Save results to file
$timestamp = Get-Date -Format "yyyyMMdd_HHmmss"
$resultFile = "test_results_$timestamp.json"
$TEST_RESULTS | ConvertTo-Json | Out-File $resultFile
Write-Host ""
Write-Host "Results saved to: $resultFile" -ForegroundColor Gray
Write-Host ""

# Feature Coverage Summary
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "FEATURE COVERAGE SUMMARY" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""
Write-Host "✓ Phase 1 Security Features:" -ForegroundColor Green
Write-Host "  - KYC/AML Compliance" -ForegroundColor Gray
Write-Host "  - Risk Scoring" -ForegroundColor Gray
Write-Host "  - Anomaly Detection" -ForegroundColor Gray
Write-Host "  - Withdrawal Security" -ForegroundColor Gray
Write-Host "  - Device Fingerprinting" -ForegroundColor Gray
Write-Host ""
Write-Host "✓ Phase 2 Security Features:" -ForegroundColor Green
Write-Host "  - Damage Reporting" -ForegroundColor Gray
Write-Host "  - Liability Scoring" -ForegroundColor Gray
Write-Host "  - Security Deposits" -ForegroundColor Gray
Write-Host ""
Write-Host "✓ Core Platform Features:" -ForegroundColor Green
Write-Host "  - User Management" -ForegroundColor Gray
Write-Host "  - Asset Management" -ForegroundColor Gray
Write-Host "  - Secondary Market" -ForegroundColor Gray
Write-Host "  - Governance" -ForegroundColor Gray
Write-Host "  - Revenue Distribution" -ForegroundColor Gray
Write-Host "  - Booking System" -ForegroundColor Gray
Write-Host "  - Analytics" -ForegroundColor Gray
Write-Host "  - Multi-Chain Payments" -ForegroundColor Gray
Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "TEST COMPLETE" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
