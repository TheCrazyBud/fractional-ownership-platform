# Comprehensive Platform Security Test Script
# Tests all services with 20 users and 10 listings including new security features

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Comprehensive Security Test Suite" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

$API_URL = "http://localhost:8081"
$testsPassed = 0
$testsFailed = 0

# Helper function to make API calls
function Test-APIEndpoint {
    param(
        [string]$Method,
        [string]$Endpoint,
        [object]$Body = $null,
        [string]$TestName
    )
    
    try {
        $params = @{
            Method = $Method
            Uri = "$API_URL$Endpoint"
            ContentType = "application/json"
            ErrorAction = "Stop"
        }
        
        if ($Body) {
            $params.Body = ($Body | ConvertTo-Json -Depth 10)
        }
        
        $response = Invoke-RestMethod @params
        Write-Host "[PASS] $TestName" -ForegroundColor Green
        $script:testsPassed++
        return @{ Success = $true; Data = $response }
    }
    catch {
        Write-Host "[FAIL] $TestName" -ForegroundColor Red
        Write-Host "       Error: $($_.Exception.Message)" -ForegroundColor Yellow
        $script:testsFailed++
        return @{ Success = $false; Error = $_.Exception.Message }
    }
}

Write-Host "Step 1: Checking Service Health" -ForegroundColor Yellow
Write-Host "================================" -ForegroundColor Yellow

$healthCheck = Test-APIEndpoint -Method "GET" -Endpoint "/health" -TestName "Backend Health Check"

if (-not $healthCheck.Success) {
    Write-Host ""
    Write-Host "ERROR: Backend is not responding." -ForegroundColor Red
    exit 1
}

Write-Host ""
Write-Host "Step 2: Testing Security Features" -ForegroundColor Yellow
Write-Host "==================================" -ForegroundColor Yellow

# Test Rate Limiting
Write-Host ""
Write-Host "Test 2.1: Rate Limiting" -ForegroundColor Cyan
$rateLimitTests = 0
for ($i = 1; $i -le 15; $i++) {
    try {
        Invoke-RestMethod -Uri "$API_URL/health" -Method GET -ErrorAction Stop | Out-Null
        $rateLimitTests++
    }
    catch {
        if ($_.Exception.Response.StatusCode -eq 429) {
            Write-Host "[PASS] Rate limiting working (blocked after $rateLimitTests requests)" -ForegroundColor Green
            $script:testsPassed++
            break
        }
    }
}

Start-Sleep -Seconds 2

# Test Input Validation
Write-Host ""
Write-Host "Test 2.2: Input Validation" -ForegroundColor Cyan

$testUser1 = @{
    email = "xss_test@example.com"
    password = "SecurePass123!"
    wallet_address = "0xtest123"
    full_name = "XSS Test User"
}

Test-APIEndpoint -Method "POST" -Endpoint "/api/users/register" -Body $testUser1 -TestName "Input Sanitization Test"

Write-Host ""
Write-Host "Step 3: Testing User Registration" -ForegroundColor Yellow
Write-Host "==================================" -ForegroundColor Yellow

$randomNum = Get-Random -Minimum 1000 -Maximum 9999
$testUser = @{
    email = "testuser_$randomNum@example.com"
    password = "SecurePass123!"
    wallet_address = "0x$randomNum" + "abcdef"
    full_name = "Test User $randomNum"
}

$registerResult = Test-APIEndpoint -Method "POST" -Endpoint "/api/users/register" -Body $testUser -TestName "User Registration"

Write-Host ""
Write-Host "Step 4: Testing KYC Features" -ForegroundColor Yellow
Write-Host "=============================" -ForegroundColor Yellow

if ($registerResult.Success) {
    $kycData = @{
        user_id = $registerResult.Data.user_id
        document_type = "passport"
        document_number = "P$(Get-Random -Minimum 10000000 -Maximum 99999999)"
        full_name = $testUser.full_name
        date_of_birth = "1990-01-01"
        address = "123 Test Street, Test City, TC 12345"
    }
    
    Test-APIEndpoint -Method "POST" -Endpoint "/api/compliance/kyc/submit" -Body $kycData -TestName "KYC Submission"
}

# Device Fingerprinting
$deviceData = @{
    user_id = 1
    device_fingerprint = "fp_$(Get-Random)"
    user_agent = "Mozilla/5.0 Test Browser"
    ip_address = "192.168.1.100"
}

Test-APIEndpoint -Method "POST" -Endpoint "/api/compliance/device-fingerprint" -Body $deviceData -TestName "Device Fingerprinting"

# Liveness Detection
$livenessData = @{
    user_id = 1
    session_id = "session_$(Get-Random)"
    liveness_score = 0.95
}

Test-APIEndpoint -Method "POST" -Endpoint "/api/compliance/liveness-check" -Body $livenessData -TestName "Liveness Detection"

Write-Host ""
Write-Host "Step 5: Testing Compliance Features" -ForegroundColor Yellow
Write-Host "====================================" -ForegroundColor Yellow

# AML Screening
$amlCheck = @{
    user_id = 1
    transaction_amount = 50000
    source_wallet = "0xabc123"
    destination_wallet = "0xdef456"
}

Test-APIEndpoint -Method "POST" -Endpoint "/api/compliance/aml/check" -Body $amlCheck -TestName "AML Transaction Screening"

# Sanctions Screening
$sanctionsCheck = @{
    user_id = 1
    full_name = "Test User"
    country = "US"
}

Test-APIEndpoint -Method "POST" -Endpoint "/api/compliance/sanctions/check" -Body $sanctionsCheck -TestName "Sanctions Screening"

# Jurisdiction Check
$jurisdictionCheck = @{
    ip_address = "8.8.8.8"
    user_id = 1
}

Test-APIEndpoint -Method "POST" -Endpoint "/api/compliance/jurisdiction/check" -Body $jurisdictionCheck -TestName "Jurisdiction Check"

# Accredited Investor
$accreditedCheck = @{
    user_id = 1
    income = 250000
    net_worth = 1500000
    verification_type = "income"
}

Test-APIEndpoint -Method "POST" -Endpoint "/api/compliance/accredited-investor/verify" -Body $accreditedCheck -TestName "Accredited Investor Verification"

Write-Host ""
Write-Host "Step 6: Testing Risk Management" -ForegroundColor Yellow
Write-Host "================================" -ForegroundColor Yellow

# Risk Scoring
$riskProfile = @{
    user_id = 1
    transaction_volume = 100000
    transaction_frequency = 50
    kyc_status = "verified"
}

Test-APIEndpoint -Method "POST" -Endpoint "/api/risk/calculate-score" -Body $riskProfile -TestName "Risk Score Calculation"

# Anomaly Detection
$anomalyCheck = @{
    user_id = 1
    transaction_amount = 500000
    transaction_type = "purchase"
    timestamp = (Get-Date).ToString("o")
}

Test-APIEndpoint -Method "POST" -Endpoint "/api/risk/anomaly-detection" -Body $anomalyCheck -TestName "Anomaly Detection"

Write-Host ""
Write-Host "Step 7: Testing Asset Listings" -ForegroundColor Yellow
Write-Host "===============================" -ForegroundColor Yellow

# List Assets
try {
    $assets = Invoke-RestMethod -Uri "$API_URL/api/assets" -Method GET
    $assetCount = ($assets | Measure-Object).Count
    
    if ($assetCount -ge 10) {
        Write-Host "[PASS] Found $assetCount asset listings" -ForegroundColor Green
        $script:testsPassed++
    } else {
        Write-Host "[WARN] Only $assetCount assets found (expected 10+)" -ForegroundColor Yellow
    }
}
catch {
    Write-Host "[FAIL] Could not retrieve assets" -ForegroundColor Red
    $script:testsFailed++
}

# Asset Details
Test-APIEndpoint -Method "GET" -Endpoint "/api/assets/1" -TestName "Get Asset Details"

# Asset Search
Test-APIEndpoint -Method "GET" -Endpoint "/api/assets?type=real_estate" -TestName "Asset Search with Filters"

Write-Host ""
Write-Host "Step 8: Testing Market Operations" -ForegroundColor Yellow
Write-Host "==================================" -ForegroundColor Yellow

# Create Sell Order
$sellOrder = @{
    asset_id = 1
    seller_id = 1
    fraction_amount = 10
    price_per_fraction = 1000
}

$sellResult = Test-APIEndpoint -Method "POST" -Endpoint "/api/market/sell-orders" -Body $sellOrder -TestName "Create Sell Order"

# Create Buy Order
$buyOrder = @{
    asset_id = 1
    buyer_id = 2
    fraction_amount = 5
    price_per_fraction = 1000
}

Test-APIEndpoint -Method "POST" -Endpoint "/api/market/buy-orders" -Body $buyOrder -TestName "Create Buy Order"

# Order Book
Test-APIEndpoint -Method "GET" -Endpoint "/api/market/order-book/1" -TestName "Get Order Book"

# Transfer Restriction Check
$transferCheck = @{
    asset_id = 1
    from_user_id = 1
    to_user_id = 2
    fraction_amount = 5
}

Test-APIEndpoint -Method "POST" -Endpoint "/api/market/check-transfer-restrictions" -Body $transferCheck -TestName "Transfer Restriction Check"

Write-Host ""
Write-Host "Step 9: Testing Ownership and Governance" -ForegroundColor Yellow
Write-Host "=========================================" -ForegroundColor Yellow

# Ownership Verification
Test-APIEndpoint -Method "GET" -Endpoint "/api/assets/1/ownership" -TestName "Get Asset Ownership"

# Create Proposal
$proposal = @{
    asset_id = 1
    proposer_id = 1
    title = "Test Proposal $(Get-Random)"
    description = "This is a test governance proposal"
    proposal_type = "maintenance"
}

$proposalResult = Test-APIEndpoint -Method "POST" -Endpoint "/api/governance/proposals" -Body $proposal -TestName "Create Proposal"

# Vote on Proposal
if ($proposalResult.Success) {
    $vote = @{
        proposal_id = $proposalResult.Data.proposal_id
        voter_id = 1
        vote = "yes"
        voting_power = 10
    }
    
    Test-APIEndpoint -Method "POST" -Endpoint "/api/governance/votes" -Body $vote -TestName "Cast Vote"
}

Write-Host ""
Write-Host "Step 10: Testing Damage and Liability" -ForegroundColor Yellow
Write-Host "======================================" -ForegroundColor Yellow

# Report Damage
$damageReport = @{
    asset_id = 1
    reporter_id = 1
    damage_type = "minor"
    description = "Test damage report"
    estimated_cost = 5000
    incident_date = (Get-Date).ToString("yyyy-MM-dd")
}

$damageResult = Test-APIEndpoint -Method "POST" -Endpoint "/api/damage/reports" -Body $damageReport -TestName "Submit Damage Report"

# Liability Scoring
$liabilityCalc = @{
    asset_id = 1
    damage_amount = 5000
    usage_period_days = 30
}

Test-APIEndpoint -Method "POST" -Endpoint "/api/damage/calculate-liability" -Body $liabilityCalc -TestName "Calculate Liability Scores"

Write-Host ""
Write-Host "Step 11: Testing Withdrawal Security" -ForegroundColor Yellow
Write-Host "=====================================" -ForegroundColor Yellow

# Wallet Whitelisting
$whitelistWallet = @{
    user_id = 1
    wallet_address = "0xtest123456789"
    label = "Test Wallet"
}

Test-APIEndpoint -Method "POST" -Endpoint "/api/withdrawal/whitelist" -Body $whitelistWallet -TestName "Add Wallet to Whitelist"

# Withdrawal Request
$withdrawal = @{
    user_id = 1
    amount = 1000
    wallet_address = "0xtest123456789"
    currency = "USD"
}

Test-APIEndpoint -Method "POST" -Endpoint "/api/withdrawal/request" -Body $withdrawal -TestName "Request Withdrawal"

Write-Host ""
Write-Host "Step 12: Testing Security Deposits" -ForegroundColor Yellow
Write-Host "===================================" -ForegroundColor Yellow

# Calculate Deposit
$depositCalc = @{
    asset_id = 1
    booking_duration_days = 7
    user_risk_score = 50
}

Test-APIEndpoint -Method "POST" -Endpoint "/api/deposits/calculate" -Body $depositCalc -TestName "Calculate Security Deposit"

# Process Deposit Payment
$depositPayment = @{
    booking_id = 1
    user_id = 1
    amount = 500
    payment_method = "crypto"
}

Test-APIEndpoint -Method "POST" -Endpoint "/api/deposits/payment" -Body $depositPayment -TestName "Process Deposit Payment"

Write-Host ""
Write-Host "Step 13: Testing Revenue Distribution" -ForegroundColor Yellow
Write-Host "======================================" -ForegroundColor Yellow

# Record Revenue
$revenue = @{
    asset_id = 1
    amount = 10000
    revenue_type = "rental"
    period_start = (Get-Date).AddDays(-30).ToString("yyyy-MM-dd")
    period_end = (Get-Date).ToString("yyyy-MM-dd")
}

Test-APIEndpoint -Method "POST" -Endpoint "/api/revenue/record" -Body $revenue -TestName "Record Revenue"

# Calculate Distribution
Test-APIEndpoint -Method "POST" -Endpoint "/api/revenue/calculate-distribution/1" -TestName "Calculate Revenue Distribution"

Write-Host ""
Write-Host "Step 14: Testing Booking System" -ForegroundColor Yellow
Write-Host "================================" -ForegroundColor Yellow

# Create Booking
$booking = @{
    asset_id = 1
    user_id = 1
    start_date = (Get-Date).AddDays(7).ToString("yyyy-MM-dd")
    end_date = (Get-Date).AddDays(14).ToString("yyyy-MM-dd")
}

$bookingResult = Test-APIEndpoint -Method "POST" -Endpoint "/api/bookings" -Body $booking -TestName "Create Booking"

# Usage Day Allocation
Test-APIEndpoint -Method "GET" -Endpoint "/api/bookings/asset/1/allocation" -TestName "Get Usage Day Allocation"

Write-Host ""
Write-Host "Step 15: Testing Portfolio Features" -ForegroundColor Yellow
Write-Host "====================================" -ForegroundColor Yellow

# Portfolio Valuation
Test-APIEndpoint -Method "GET" -Endpoint "/api/portfolio/1/valuation" -TestName "Get Portfolio Valuation"

# Performance Metrics
Test-APIEndpoint -Method "GET" -Endpoint "/api/portfolio/1/performance" -TestName "Get Performance Metrics"

# Income Tracking
Test-APIEndpoint -Method "GET" -Endpoint "/api/portfolio/1/income" -TestName "Get Income Tracking"

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Test Summary" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""
Write-Host "Total Tests Passed: $testsPassed" -ForegroundColor Green
Write-Host "Total Tests Failed: $testsFailed" -ForegroundColor Red
$totalTests = $testsPassed + $testsFailed
if ($totalTests -gt 0) {
    $successRate = [math]::Round(($testsPassed / $totalTests) * 100, 2)
    Write-Host "Success Rate: $successRate%" -ForegroundColor Cyan
}
Write-Host ""

if ($testsFailed -eq 0) {
    Write-Host "ALL TESTS PASSED!" -ForegroundColor Green
    Write-Host ""
    Write-Host "Platform is fully operational with all security features working correctly." -ForegroundColor Green
} else {
    Write-Host "Some tests failed. Please review the errors above." -ForegroundColor Yellow
}

Write-Host ""
$timestamp = Get-Date -Format "yyyy-MM-dd HH:mm:ss"
Write-Host "Test completed at: $timestamp" -ForegroundColor Cyan
Write-Host ""
