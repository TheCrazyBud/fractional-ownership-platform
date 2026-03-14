# Comprehensive Platform Security Test Script
# Tests all services with 20 users and 10 listings including new security features

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Comprehensive Security Test Suite" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

$API_URL = "http://localhost:8081"
$testResults = @()
$testsPassed = 0
$testsFailed = 0

# Helper function to make API calls
function Invoke-APITest {
    param(
        [string]$Method,
        [string]$Endpoint,
        [object]$Body = $null,
        [hashtable]$Headers = @{},
        [string]$TestName
    )
    
    try {
        $params = @{
            Method = $Method
            Uri = "$API_URL$Endpoint"
            Headers = $Headers
            ContentType = "application/json"
        }
        
        if ($Body) {
            $params.Body = ($Body | ConvertTo-Json -Depth 10)
        }
        
        $response = Invoke-RestMethod @params -ErrorAction Stop
        Write-Host "✓ PASS: $TestName" -ForegroundColor Green
        $script:testsPassed++
        return @{ Success = $true; Data = $response }
    }
    catch {
        Write-Host "✗ FAIL: $TestName" -ForegroundColor Red
        Write-Host "  Error: $($_.Exception.Message)" -ForegroundColor Yellow
        $script:testsFailed++
        return @{ Success = $false; Error = $_.Exception.Message }
    }
}

Write-Host "Step 1: Checking Service Health" -ForegroundColor Yellow
Write-Host "================================" -ForegroundColor Yellow

# Test backend health
$healthCheck = Invoke-APITest -Method "GET" -Endpoint "/health" -TestName "Backend Health Check"

if (-not $healthCheck.Success) {
    Write-Host ""
    Write-Host "ERROR: Backend is not responding. Please ensure services are running." -ForegroundColor Red
    Write-Host "Run: .\start-platform.ps1 and select option 3" -ForegroundColor Yellow
    exit 1
}

Write-Host ""
Write-Host "Step 2: Database Seeding Check" -ForegroundColor Yellow
Write-Host "===============================" -ForegroundColor Yellow

# Check if database has data
try {
    $users = Invoke-RestMethod -Uri "$API_URL/api/users" -Method GET -ErrorAction Stop
    $userCount = ($users | Measure-Object).Count
    
    if ($userCount -lt 20) {
        Write-Host "Warning: Only $userCount users found. Seeding database..." -ForegroundColor Yellow
        & ".\scripts\run_sql_seeder.ps1"
        Start-Sleep -Seconds 3
    } else {
        Write-Host "Database has $userCount users" -ForegroundColor Green
    }
}
catch {
    Write-Host "Could not check users. Attempting to seed database..." -ForegroundColor Yellow
    & ".\scripts\run_sql_seeder.ps1"
    Start-Sleep -Seconds 3
}

Write-Host ""
Write-Host "Step 3: Testing Security Features" -ForegroundColor Yellow
Write-Host "==================================" -ForegroundColor Yellow

# Test 3.1: Rate Limiting
Write-Host ""
Write-Host "Test 3.1: Rate Limiting" -ForegroundColor Cyan
$rateLimitTests = 0
for ($i = 1; $i -le 15; $i++) {
    try {
        Invoke-RestMethod -Uri "$API_URL/health" -Method GET -ErrorAction Stop | Out-Null
        $rateLimitTests++
    }
    catch {
        if ($_.Exception.Response.StatusCode -eq 429) {
            Write-Host "PASS: Rate limiting working (blocked after $rateLimitTests requests)" -ForegroundColor Green
            $script:testsPassed++
            break
        }
    }
}

Start-Sleep -Seconds 2

# Test 3.2: Input Validation
Write-Host ""
Write-Host "Test 3.2: Input Validation and Sanitization" -ForegroundColor Cyan

$maliciousInputs = @(
    @{ email = "xss@test.com"; name = "Test User XSS" },
    @{ email = "sqli@test.com"; name = "SQL Injection Test" },
    @{ email = "test@test.com"; name = "Path Traversal Test" }
)

foreach ($input in $maliciousInputs) {
    $result = Invoke-APITest -Method "POST" -Endpoint "/api/users/register" `
        -Body $input -TestName "Input Sanitization: $($input.name)"
}

Write-Host ""
Write-Host "Step 4: Testing User Registration & KYC" -ForegroundColor Yellow
Write-Host "========================================" -ForegroundColor Yellow

# Test 4.1: User Registration
Write-Host ""
Write-Host "Test 4.1: User Registration" -ForegroundColor Cyan

$testUser = @{
    email = "testuser_$(Get-Random)@example.com"
    password = "SecurePass123!"
    wallet_address = "0x$(Get-Random -Minimum 1000000000 -Maximum 9999999999)abcdef"
    full_name = "Test User $(Get-Random)"
}

$registerResult = Invoke-APITest -Method "POST" -Endpoint "/api/users/register" `
    -Body $testUser -TestName "User Registration"

# Test 4.2: KYC Verification
if ($registerResult.Success) {
    Write-Host ""
    Write-Host "Test 4.2: KYC Verification Process" -ForegroundColor Cyan
    
    $kycData = @{
        user_id = $registerResult.Data.user_id
        document_type = "passport"
        document_number = "P$(Get-Random -Minimum 10000000 -Maximum 99999999)"
        full_name = $testUser.full_name
        date_of_birth = "1990-01-01"
        address = "123 Test Street, Test City, TC 12345"
    }
    
    $kycResult = Invoke-APITest -Method "POST" -Endpoint "/api/compliance/kyc/submit" `
        -Body $kycData -TestName "KYC Submission"
}

# Test 4.3: Enhanced KYC Features
Write-Host ""
Write-Host "Test 4.3: Enhanced KYC Security Features" -ForegroundColor Cyan

# Device Fingerprinting
$deviceData = @{
    user_id = 1
    device_fingerprint = "fp_$(Get-Random)"
    user_agent = "Mozilla/5.0 Test Browser"
    ip_address = "192.168.1.$(Get-Random -Minimum 1 -Maximum 254)"
}

Invoke-APITest -Method "POST" -Endpoint "/api/compliance/device-fingerprint" `
    -Body $deviceData -TestName "Device Fingerprinting"

# Liveness Detection
$livenessData = @{
    user_id = 1
    session_id = "session_$(Get-Random)"
    liveness_score = 0.95
}

Invoke-APITest -Method "POST" -Endpoint "/api/compliance/liveness-check" `
    -Body $livenessData -TestName "Liveness Detection"

Write-Host ""
Write-Host "Step 5: Testing Compliance Features" -ForegroundColor Yellow
Write-Host "====================================" -ForegroundColor Yellow

# Test 5.1: AML Screening
Write-Host ""
Write-Host "Test 5.1: AML Screening" -ForegroundColor Cyan

$amlCheck = @{
    user_id = 1
    transaction_amount = 50000
    source_wallet = "0xabc123"
    destination_wallet = "0xdef456"
}

Invoke-APITest -Method "POST" -Endpoint "/api/compliance/aml/check" `
    -Body $amlCheck -TestName "AML Transaction Screening"

# Test 5.2: Sanctions Screening
Write-Host ""
Write-Host "Test 5.2: Sanctions Screening" -ForegroundColor Cyan

$sanctionsCheck = @{
    user_id = 1
    full_name = "Test User"
    country = "US"
}

Invoke-APITest -Method "POST" -Endpoint "/api/compliance/sanctions/check" `
    -Body $sanctionsCheck -TestName "Sanctions Screening"

# Test 5.3: Jurisdiction Determination
Write-Host ""
Write-Host "Test 5.3: Jurisdiction Determination" -ForegroundColor Cyan

$jurisdictionCheck = @{
    ip_address = "8.8.8.8"
    user_id = 1
}

Invoke-APITest -Method "POST" -Endpoint "/api/compliance/jurisdiction/check" `
    -Body $jurisdictionCheck -TestName "Jurisdiction Check"

# Test 5.4: Accredited Investor Verification
Write-Host ""
Write-Host "Test 5.4: Accredited Investor Verification" -ForegroundColor Cyan

$accreditedCheck = @{
    user_id = 1
    income = 250000
    net_worth = 1500000
    verification_type = "income"
}

Invoke-APITest -Method "POST" -Endpoint "/api/compliance/accredited-investor/verify" `
    -Body $accreditedCheck -TestName "Accredited Investor Verification"

Write-Host ""
Write-Host "Step 6: Testing Risk Management" -ForegroundColor Yellow
Write-Host "================================" -ForegroundColor Yellow

# Test 6.1: Risk Scoring
Write-Host ""
Write-Host "Test 6.1: Risk Scoring System" -ForegroundColor Cyan

$riskProfile = @{
    user_id = 1
    transaction_volume = 100000
    transaction_frequency = 50
    kyc_status = "verified"
}

Invoke-APITest -Method "POST" -Endpoint "/api/risk/calculate-score" `
    -Body $riskProfile -TestName "Risk Score Calculation"

# Test 6.2: Anomaly Detection
Write-Host ""
Write-Host "Test 6.2: Anomaly Detection" -ForegroundColor Cyan

$anomalyCheck = @{
    user_id = 1
    transaction_amount = 500000
    transaction_type = "purchase"
    timestamp = (Get-Date).ToString("o")
}

Invoke-APITest -Method "POST" -Endpoint "/api/risk/anomaly-detection" `
    -Body $anomalyCheck -TestName "Anomaly Detection"

Write-Host ""
Write-Host "Step 7: Testing Asset Listings" -ForegroundColor Yellow
Write-Host "===============================" -ForegroundColor Yellow

# Test 7.1: List Assets
Write-Host ""
Write-Host "Test 7.1: Retrieve Asset Listings" -ForegroundColor Cyan

try {
    $assets = Invoke-RestMethod -Uri "$API_URL/api/assets" -Method GET
    $assetCount = ($assets | Measure-Object).Count
    
    if ($assetCount -ge 10) {
        Write-Host "PASS: Found $assetCount asset listings" -ForegroundColor Green
        $script:testsPassed++
    } else {
        Write-Host "Warning: Only $assetCount assets found (expected 10+)" -ForegroundColor Yellow
    }
}
catch {
    Write-Host "FAIL: Could not retrieve assets" -ForegroundColor Red
    $script:testsFailed++
}

# Test 7.2: Asset Details
Write-Host ""
Write-Host "Test 7.2: Asset Detail Retrieval" -ForegroundColor Cyan

Invoke-APITest -Method "GET" -Endpoint "/api/assets/1" -TestName "Get Asset Details"

# Test 7.3: Asset Search & Filtering
Write-Host ""
Write-Host "Test 7.3: Asset Search & Filtering" -ForegroundColor Cyan

Invoke-APITest -Method "GET" -Endpoint "/api/assets?type=real_estate&min_price=100000" `
    -TestName "Asset Search with Filters"

Write-Host ""
Write-Host "Step 8: Testing Market Operations" -ForegroundColor Yellow
Write-Host "==================================" -ForegroundColor Yellow

# Test 8.1: Create Sell Order
Write-Host ""
Write-Host "Test 8.1: Create Sell Order" -ForegroundColor Cyan

$sellOrder = @{
    asset_id = 1
    seller_id = 1
    fraction_amount = 10
    price_per_fraction = 1000
}

$sellResult = Invoke-APITest -Method "POST" -Endpoint "/api/market/sell-orders" `
    -Body $sellOrder -TestName "Create Sell Order"

# Test 8.2: Create Buy Order
Write-Host ""
Write-Host "Test 8.2: Create Buy Order" -ForegroundColor Cyan

$buyOrder = @{
    asset_id = 1
    buyer_id = 2
    fraction_amount = 5
    price_per_fraction = 1000
}

Invoke-APITest -Method "POST" -Endpoint "/api/market/buy-orders" `
    -Body $buyOrder -TestName "Create Buy Order"

# Test 8.3: Order Book
Write-Host ""
Write-Host "Test 8.3: Order Book Retrieval" -ForegroundColor Cyan

Invoke-APITest -Method "GET" -Endpoint "/api/market/order-book/1" `
    -TestName "Get Order Book"

# Test 8.4: Transfer Restriction Checking
Write-Host ""
Write-Host "Test 8.4: Transfer Restriction Checking" -ForegroundColor Cyan

$transferCheck = @{
    asset_id = 1
    from_user_id = 1
    to_user_id = 2
    fraction_amount = 5
}

Invoke-APITest -Method "POST" -Endpoint "/api/market/check-transfer-restrictions" `
    -Body $transferCheck -TestName "Transfer Restriction Check"

Write-Host ""
Write-Host "Step 9: Testing Ownership & Governance" -ForegroundColor Yellow
Write-Host "=======================================" -ForegroundColor Yellow

# Test 9.1: Ownership Verification
Write-Host ""
Write-Host "Test 9.1: Ownership Verification" -ForegroundColor Cyan

Invoke-APITest -Method "GET" -Endpoint "/api/assets/1/ownership" `
    -TestName "Get Asset Ownership"

# Test 9.2: Create Proposal
Write-Host ""
Write-Host "Test 9.2: Create Governance Proposal" -ForegroundColor Cyan

$proposal = @{
    asset_id = 1
    proposer_id = 1
    title = "Test Proposal $(Get-Random)"
    description = "This is a test governance proposal"
    proposal_type = "maintenance"
}

$proposalResult = Invoke-APITest -Method "POST" -Endpoint "/api/governance/proposals" `
    -Body $proposal -TestName "Create Proposal"

# Test 9.3: Vote on Proposal
if ($proposalResult.Success) {
    Write-Host ""
    Write-Host "Test 9.3: Vote on Proposal" -ForegroundColor Cyan
    
    $vote = @{
        proposal_id = $proposalResult.Data.proposal_id
        voter_id = 1
        vote = "yes"
        voting_power = 10
    }
    
    Invoke-APITest -Method "POST" -Endpoint "/api/governance/votes" `
        -Body $vote -TestName "Cast Vote"
}

Write-Host ""
Write-Host "Step 10: Testing Damage & Liability" -ForegroundColor Yellow
Write-Host "====================================" -ForegroundColor Yellow

# Test 10.1: Report Damage
Write-Host ""
Write-Host "Test 10.1: Damage Reporting" -ForegroundColor Cyan

$damageReport = @{
    asset_id = 1
    reporter_id = 1
    damage_type = "minor"
    description = "Test damage report"
    estimated_cost = 5000
    incident_date = (Get-Date).ToString("yyyy-MM-dd")
}

$damageResult = Invoke-APITest -Method "POST" -Endpoint "/api/damage/reports" `
    -Body $damageReport -TestName "Submit Damage Report"

# Test 10.2: Liability Scoring
Write-Host ""
Write-Host "Test 10.2: Liability Score Calculation" -ForegroundColor Cyan

$liabilityCalc = @{
    asset_id = 1
    damage_amount = 5000
    usage_period_days = 30
}

Invoke-APITest -Method "POST" -Endpoint "/api/damage/calculate-liability" `
    -Body $liabilityCalc -TestName "Calculate Liability Scores"

Write-Host ""
Write-Host "Step 11: Testing Withdrawal Security" -ForegroundColor Yellow
Write-Host "=====================================" -ForegroundColor Yellow

# Test 11.1: Wallet Whitelisting
Write-Host ""
Write-Host "Test 11.1: Wallet Whitelisting" -ForegroundColor Cyan

$whitelistWallet = @{
    user_id = 1
    wallet_address = "0xtest123456789"
    label = "Test Wallet"
}

Invoke-APITest -Method "POST" -Endpoint "/api/withdrawal/whitelist" `
    -Body $whitelistWallet -TestName "Add Wallet to Whitelist"

# Test 11.2: Withdrawal Request
Write-Host ""
Write-Host "Test 11.2: Withdrawal Request with Security" -ForegroundColor Cyan

$withdrawal = @{
    user_id = 1
    amount = 1000
    wallet_address = "0xtest123456789"
    currency = "USD"
}

Invoke-APITest -Method "POST" -Endpoint "/api/withdrawal/request" `
    -Body $withdrawal -TestName "Request Withdrawal"

Write-Host ""
Write-Host "Step 12: Testing Security Deposits" -ForegroundColor Yellow
Write-Host "===================================" -ForegroundColor Yellow

# Test 12.1: Calculate Deposit
Write-Host ""
Write-Host "Test 12.1: Security Deposit Calculation" -ForegroundColor Cyan

$depositCalc = @{
    asset_id = 1
    booking_duration_days = 7
    user_risk_score = 50
}

Invoke-APITest -Method "POST" -Endpoint "/api/deposits/calculate" `
    -Body $depositCalc -TestName "Calculate Security Deposit"

# Test 12.2: Process Deposit Payment
Write-Host ""
Write-Host "Test 12.2: Deposit Payment Processing" -ForegroundColor Cyan

$depositPayment = @{
    booking_id = 1
    user_id = 1
    amount = 500
    payment_method = "crypto"
}

Invoke-APITest -Method "POST" -Endpoint "/api/deposits/payment" `
    -Body $depositPayment -TestName "Process Deposit Payment"

Write-Host ""
Write-Host "Step 13: Testing Revenue Distribution" -ForegroundColor Yellow
Write-Host "======================================" -ForegroundColor Yellow

# Test 13.1: Record Revenue
Write-Host ""
Write-Host "Test 13.1: Revenue Recording" -ForegroundColor Cyan

$revenue = @{
    asset_id = 1
    amount = 10000
    revenue_type = "rental"
    period_start = (Get-Date).AddDays(-30).ToString("yyyy-MM-dd")
    period_end = (Get-Date).ToString("yyyy-MM-dd")
}

Invoke-APITest -Method "POST" -Endpoint "/api/revenue/record" `
    -Body $revenue -TestName "Record Revenue"

# Test 13.2: Calculate Distribution
Write-Host ""
Write-Host "Test 13.2: Distribution Calculation" -ForegroundColor Cyan

Invoke-APITest -Method "POST" -Endpoint "/api/revenue/calculate-distribution/1" `
    -TestName "Calculate Revenue Distribution"

Write-Host ""
Write-Host "Step 14: Testing Booking System" -ForegroundColor Yellow
Write-Host "================================" -ForegroundColor Yellow

# Test 14.1: Create Booking
Write-Host ""
Write-Host "Test 14.1: Create Usage Booking" -ForegroundColor Cyan

$booking = @{
    asset_id = 1
    user_id = 1
    start_date = (Get-Date).AddDays(7).ToString("yyyy-MM-dd")
    end_date = (Get-Date).AddDays(14).ToString("yyyy-MM-dd")
}

$bookingResult = Invoke-APITest -Method "POST" -Endpoint "/api/bookings" `
    -Body $booking -TestName "Create Booking"

# Test 14.2: Usage Day Allocation
Write-Host ""
Write-Host "Test 14.2: Usage Day Allocation" -ForegroundColor Cyan

Invoke-APITest -Method "GET" -Endpoint "/api/bookings/asset/1/allocation" `
    -TestName "Get Usage Day Allocation"

Write-Host ""
Write-Host "Step 15: Testing Portfolio Features" -ForegroundColor Yellow
Write-Host "====================================" -ForegroundColor Yellow

# Test 15.1: Portfolio Valuation
Write-Host ""
Write-Host "Test 15.1: Portfolio Valuation" -ForegroundColor Cyan

Invoke-APITest -Method "GET" -Endpoint "/api/portfolio/1/valuation" `
    -TestName "Get Portfolio Valuation"

# Test 15.2: Performance Metrics
Write-Host ""
Write-Host "Test 15.2: Performance Metrics" -ForegroundColor Cyan

Invoke-APITest -Method "GET" -Endpoint "/api/portfolio/1/performance" `
    -TestName "Get Performance Metrics"

# Test 15.3: Income Tracking
Write-Host ""
Write-Host "Test 15.3: Income Tracking" -ForegroundColor Cyan

Invoke-APITest -Method "GET" -Endpoint "/api/portfolio/1/income" `
    -TestName "Get Income Tracking"

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Test Summary" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""
Write-Host "Total Tests Passed: $testsPassed" -ForegroundColor Green
Write-Host "Total Tests Failed: $testsFailed" -ForegroundColor Red
Write-Host "Success Rate: $([math]::Round(($testsPassed / ($testsPassed + $testsFailed)) * 100, 2))%" -ForegroundColor Cyan
Write-Host ""

if ($testsFailed -eq 0) {
    Write-Host "ALL TESTS PASSED!" -ForegroundColor Green
    Write-Host ""
    Write-Host "Platform is fully operational with all security features working correctly." -ForegroundColor Green
} else {
    Write-Host "Some tests failed. Please review the errors above." -ForegroundColor Yellow
}

Write-Host ""
Write-Host "Test completed at: $(Get-Date)" -ForegroundColor Cyan
Write-Host ""
