# Comprehensive Platform Test Script
# Tests all security features including Phase 1 and Phase 2 implementations

$API_BASE = "http://localhost:8081/api"
$TEST_RESULTS = @()

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "CO-OWNERSHIP MARKETPLACE - COMPREHENSIVE TEST" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Function to test API endpoint
function Test-Endpoint {
    param(
        [string]$Name,
        [string]$Method,
        [string]$Url,
        [object]$Body = $null,
        [hashtable]$Headers = @{}
    )
    
    Write-Host "Testing: $Name" -ForegroundColor Yellow
    
    try {
        $params = @{
            Uri = $Url
            Method = $Method
            Headers = $Headers
            ContentType = "application/json"
        }
        
        if ($Body) {
            $params.Body = ($Body | ConvertTo-Json -Depth 10)
        }
        
        $response = Invoke-RestMethod @params -ErrorAction Stop
        Write-Host "  ✓ PASS" -ForegroundColor Green
        $script:TEST_RESULTS += [PSCustomObject]@{
            Test = $Name
            Status = "PASS"
            Details = "Success"
        }
        return $response
    }
    catch {
        Write-Host "  ✗ FAIL: $($_.Exception.Message)" -ForegroundColor Red
        $script:TEST_RESULTS += [PSCustomObject]@{
            Test = $Name
            Status = "FAIL"
            Details = $_.Exception.Message
        }
        return $null
    }
}

Write-Host "1. HEALTH CHECK" -ForegroundColor Cyan
Write-Host "----------------------------------------"
Test-Endpoint -Name "Backend Health Check" -Method "GET" -Url "http://localhost:8081/health"
Write-Host ""

Write-Host "2. USER MANAGEMENT AND AUTHENTICATION" -ForegroundColor Cyan
Write-Host "----------------------------------------"

# Register new user
$newUser = @{
    email = "test.user.$(Get-Random)@test.com"
    password = "SecurePass123!"
    full_name = "Test User"
    wallet_address = "TestWallet$(Get-Random -Minimum 1000 -Maximum 9999)"
}
$userResponse = Test-Endpoint -Name "Register New User" -Method "POST" -Url "$API_BASE/users/register" -Body $newUser

if ($userResponse) {
    $userId = $userResponse.id
    Write-Host "  User ID: $userId" -ForegroundColor Gray
    
    # Login
    $loginData = @{
        email = $newUser.email
        password = $newUser.password
    }
    $loginResponse = Test-Endpoint -Name "User Login" -Method "POST" -Url "$API_BASE/auth/login" -Body $loginData
    
    if ($loginResponse) {
        $token = $loginResponse.token
        $authHeaders = @{
            "Authorization" = "Bearer $token"
        }
        Write-Host "  Token obtained" -ForegroundColor Gray
    }
}
Write-Host ""

Write-Host "3. COMPLIANCE AND KYC (Phase 1 Security)" -ForegroundColor Cyan
Write-Host "----------------------------------------"

# Get existing users from demo data
$users = Test-Endpoint -Name "List Users" -Method "GET" -Url "$API_BASE/users"

if ($users -and $users.Count -gt 0) {
    $testUser = $users[0]
    Write-Host "  Using demo user: $($testUser.email)" -ForegroundColor Gray
    
    # Check KYC status
    Test-Endpoint -Name "Get KYC Status" -Method "GET" -Url "$API_BASE/compliance/kyc/$($testUser.id)"
    
    # Check AML status
    Test-Endpoint -Name "Get AML Status" -Method "GET" -Url "$API_BASE/compliance/aml/$($testUser.id)"
    
    # Check compliance records
    Test-Endpoint -Name "Get User Compliance Records" -Method "GET" -Url "$API_BASE/compliance/user/$($testUser.id)"
}
Write-Host ""

Write-Host "4. RISK SCORING AND ANOMALY DETECTION (Phase 1)" -ForegroundColor Cyan
Write-Host "----------------------------------------"

if ($users -and $users.Count -gt 0) {
    $testUser = $users[0]
    
    # Get risk profile
    Test-Endpoint -Name "Get User Risk Profile" -Method "GET" -Url "$API_BASE/risk/profile/$($testUser.id)"
    
    # Get risk statistics
    Test-Endpoint -Name "Get Risk Statistics" -Method "GET" -Url "$API_BASE/risk/statistics"
}
Write-Host ""

Write-Host "5. ASSET LISTING AND DISCOVERY" -ForegroundColor Cyan
Write-Host "----------------------------------------"

# List all assets
$assets = Test-Endpoint -Name "List All Assets" -Method "GET" -Url "$API_BASE/assets"

if ($assets -and $assets.Count -gt 0) {
    Write-Host "  Found $($assets.Count) assets" -ForegroundColor Gray
    
    # Get first asset details
    $testAsset = $assets[0]
    Test-Endpoint -Name "Get Asset Details" -Method "GET" -Url "$API_BASE/assets/$($testAsset.id)"
    
    # Get asset ownership
    Test-Endpoint -Name "Get Asset Ownership" -Method "GET" -Url "$API_BASE/assets/$($testAsset.id)/ownership"
}
Write-Host ""

Write-Host "6. SECONDARY MARKET" -ForegroundColor Cyan
Write-Host "----------------------------------------"

if ($assets -and $assets.Count -gt 0) {
    $testAsset = $assets[0]
    
    # Get market orders for asset
    Test-Endpoint -Name "Get Market Orders" -Method "GET" -Url "$API_BASE/market/orders/asset/$($testAsset.id)"
}
Write-Host ""

Write-Host "7. GOVERNANCE AND PROPOSALS" -ForegroundColor Cyan
Write-Host "----------------------------------------"

# List proposals
$proposals = Test-Endpoint -Name "List Proposals" -Method "GET" -Url "$API_BASE/governance/proposals"

if ($proposals) {
    Write-Host "  Found $($proposals.Count) proposals" -ForegroundColor Gray
}
Write-Host ""

Write-Host "8. REVENUE DISTRIBUTION" -ForegroundColor Cyan
Write-Host "----------------------------------------"

if ($assets -and $assets.Count -gt 0) {
    $testAsset = $assets[0]
    
    # Get revenue records
    Test-Endpoint -Name "Get Asset Revenue" -Method "GET" -Url "$API_BASE/revenue/asset/$($testAsset.id)"
}
Write-Host ""

Write-Host "9. DAMAGE REPORTING AND LIABILITY (Phase 2)" -ForegroundColor Cyan
Write-Host "----------------------------------------"

if ($assets -and $assets.Count -gt 0) {
    $testAsset = $assets[0]
    
    # Get damage reports for asset
    Test-Endpoint -Name "Get Asset Damage Reports" -Method "GET" -Url "$API_BASE/damage/asset/$($testAsset.id)/reports"
    
    # Get damage statistics
    Test-Endpoint -Name "Get Asset Damage Statistics" -Method "GET" -Url "$API_BASE/damage/asset/$($testAsset.id)/statistics"
}
Write-Host ""

Write-Host "10. SECURITY DEPOSITS (Phase 2)" -ForegroundColor Cyan
Write-Host "----------------------------------------"

if ($assets -and $assets.Count -gt 0) {
    $testAsset = $assets[0]
    
    # Calculate deposit amount
    $depositCalc = @{
        asset_id = $testAsset.id
        booking_duration_days = 7
    }
    Test-Endpoint -Name "Calculate Security Deposit" -Method "POST" -Url "$API_BASE/damage/deposit/calculate" -Body $depositCalc
}
Write-Host ""

Write-Host "11. WITHDRAWAL SECURITY (Phase 1)" -ForegroundColor Cyan
Write-Host "----------------------------------------"

if ($users -and $users.Count -gt 0) {
    $testUser = $users[0]
    
    # Get user wallets
    Test-Endpoint -Name "Get User Wallets" -Method "GET" -Url "$API_BASE/withdrawal/wallets/$($testUser.id)"
    
    # Get withdrawal statistics
    Test-Endpoint -Name "Get Withdrawal Statistics" -Method "GET" -Url "$API_BASE/withdrawal/statistics"
}
Write-Host ""

Write-Host "12. BOOKING AND USAGE SCHEDULING" -ForegroundColor Cyan
Write-Host "----------------------------------------"

if ($assets -and $assets.Count -gt 0) {
    $testAsset = $assets[0]
    
    # Get asset bookings
    Test-Endpoint -Name "Get Asset Bookings" -Method "GET" -Url "$API_BASE/bookings/asset/$($testAsset.id)"
}
Write-Host ""

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "TEST SUMMARY" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan

$passCount = ($TEST_RESULTS | Where-Object { $_.Status -eq "PASS" }).Count
$failCount = ($TEST_RESULTS | Where-Object { $_.Status -eq "FAIL" }).Count
$totalCount = $TEST_RESULTS.Count

Write-Host ""
Write-Host "Total Tests: $totalCount" -ForegroundColor White
Write-Host "Passed: $passCount" -ForegroundColor Green
Write-Host "Failed: $failCount" -ForegroundColor Red
Write-Host ""

if ($failCount -gt 0) {
    Write-Host "Failed Tests:" -ForegroundColor Red
    $TEST_RESULTS | Where-Object { $_.Status -eq "FAIL" } | ForEach-Object {
        Write-Host "  - $($_.Test): $($_.Details)" -ForegroundColor Red
    }
}

Write-Host ""
Write-Host "Detailed Results:" -ForegroundColor Cyan
$TEST_RESULTS | Format-Table -AutoSize

# Save results to file
$timestamp = Get-Date -Format "yyyyMMdd_HHmmss"
$resultFile = "test_results_$timestamp.json"
$TEST_RESULTS | ConvertTo-Json | Out-File $resultFile
Write-Host "Results saved to: $resultFile" -ForegroundColor Gray

