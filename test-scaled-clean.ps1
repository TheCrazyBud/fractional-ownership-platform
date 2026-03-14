# Comprehensive Platform Test
Write-Host "Comprehensive Platform Test - 20 Users, 10 Assets" -ForegroundColor Cyan
Write-Host ""

$API_URL = "http://localhost:8081"
$TEST_RESULTS = @()
$USERS = @()
$ASSETS = @()

function Test-API {
    param([string]$Name, [string]$Method, [string]$Endpoint, [object]$Body = $null, [hashtable]$Headers = @{})
    Write-Host "  $Name..." -ForegroundColor Yellow
    try {
        $params = @{Uri = "$API_URL$Endpoint"; Method = $Method; Headers = $Headers; ContentType = "application/json"; TimeoutSec = 30}
        if ($Body) { $params.Body = ($Body | ConvertTo-Json -Depth 10) }
        $response = Invoke-RestMethod @params
        Write-Host "    Success" -ForegroundColor Green
        $script:TEST_RESULTS += @{Name=$Name; Status="PASS"; Response=$response}
        return $response
    } catch {
        Write-Host "    Failed: $($_.Exception.Message)" -ForegroundColor Red
        $script:TEST_RESULTS += @{Name=$Name; Status="FAIL"; Error=$_.Exception.Message}
        return $null
    }
}

# Check backend
Write-Host "Checking backend..." -ForegroundColor Yellow
try {
    Invoke-RestMethod -Uri "$API_URL/health" -Method GET -TimeoutSec 5 | Out-Null
    Write-Host "Backend is running" -ForegroundColor Green
} catch {
    Write-Host "Backend is not running on port 8081" -ForegroundColor Red
    exit 1
}

$timestamp = Get-Date -Format "yyyyMMddHHmmss"

Write-Host ""
Write-Host "Phase 1: Register 20 Users" -ForegroundColor Cyan

# Create 5 sellers
for ($i = 1; $i -le 5; $i++) {
    $email = "seller_${i}_${timestamp}@test.com"
    $wallet = "0x" + -join ((1..40) | ForEach-Object { '{0:x}' -f (Get-Random -Maximum 16) })
    $signature = -join ((1..88) | ForEach-Object { [char](Get-Random -Minimum 65 -Maximum 90) })
    $user = Test-API -Name "Register Seller $i" -Method POST -Endpoint "/api/users/register" -Body @{email = $email; wallet_address = $wallet; wallet_signature = $signature}
    if ($user) { $script:USERS += @{id = $user.id; email = $email; role = "seller"; wallet = $wallet} }
}

# Create 10 buyers
for ($i = 1; $i -le 10; $i++) {
    $email = "buyer_${i}_${timestamp}@test.com"
    $wallet = "0x" + -join ((1..40) | ForEach-Object { '{0:x}' -f (Get-Random -Maximum 16) })
    $signature = -join ((1..88) | ForEach-Object { [char](Get-Random -Minimum 65 -Maximum 90) })
    $user = Test-API -Name "Register Buyer $i" -Method POST -Endpoint "/api/users/register" -Body @{email = $email; wallet_address = $wallet; wallet_signature = $signature}
    if ($user) { $script:USERS += @{id = $user.id; email = $email; role = "buyer"; wallet = $wallet} }
}

# Create 5 investors
for ($i = 1; $i -le 5; $i++) {
    $email = "investor_${i}_${timestamp}@test.com"
    $wallet = "0x" + -join ((1..40) | ForEach-Object { '{0:x}' -f (Get-Random -Maximum 16) })
    $signature = -join ((1..88) | ForEach-Object { [char](Get-Random -Minimum 65 -Maximum 90) })
    $user = Test-API -Name "Register Investor $i" -Method POST -Endpoint "/api/users/register" -Body @{email = $email; wallet_address = $wallet; wallet_signature = $signature}
    if ($user) { $script:USERS += @{id = $user.id; email = $email; role = "investor"; wallet = $wallet} }
}

Write-Host "Created $($USERS.Count) users" -ForegroundColor Green
Write-Host ""

Write-Host "Phase 2: KYC Verification" -ForegroundColor Cyan
foreach ($user in $USERS) {
    Test-API -Name "KYC for $($user.email)" -Method POST -Endpoint "/api/compliance/kyc" -Headers @{Authorization = "Bearer $($user.token)"} -Body @{first_name = "Test"; last_name = "User"; date_of_birth = "1990-01-01"; ssn = "123-45-6789"; address = "123 Main St"; city = "New York"; state = "NY"; zip_code = "10001"; country = "US"; phone = "+11234567890"; document_type = "passport"; document_number = "DOC123456"} | Out-Null
}

Write-Host ""
Write-Host "Phase 3: Create 10 Assets" -ForegroundColor Cyan
$assetData = @(
    @{name="Luxury Beach House"; location="Malibu, CA"; value=2000000; fractions=100},
    @{name="Downtown Penthouse"; location="New York, NY"; value=5000000; fractions=200},
    @{name="Mountain Cabin"; location="Aspen, CO"; value=1500000; fractions=75},
    @{name="Lakefront Villa"; location="Lake Tahoe, NV"; value=3000000; fractions=150},
    @{name="Urban Loft"; location="San Francisco, CA"; value=1800000; fractions=90},
    @{name="Beachfront Condo"; location="Miami, FL"; value=2500000; fractions=125},
    @{name="Historic Mansion"; location="Boston, MA"; value=4000000; fractions=200},
    @{name="Desert Resort"; location="Scottsdale, AZ"; value=2200000; fractions=110},
    @{name="Coastal Estate"; location="San Diego, CA"; value=3500000; fractions=175},
    @{name="Mountain Lodge"; location="Park City, UT"; value=2800000; fractions=140}
)

$sellers = $USERS | Where-Object { $_.role -eq "seller" }
for ($i = 0; $i -lt 10; $i++) {
    $seller = $sellers[$i % $sellers.Count]
    $info = $assetData[$i]
    $pricePerFraction = [math]::Round($info.value / $info.fractions)
    $asset = Test-API -Name "Create Asset: $($info.name)" -Method POST -Endpoint "/api/assets" -Headers @{Authorization = "Bearer $($seller.token)"} -Body @{name = "$($info.name) - Test $timestamp"; description = "Premium real estate in $($info.location)"; asset_type = "real_estate"; location = $info.location; total_value = $info.value; total_fractions = $info.fractions; price_per_fraction = $pricePerFraction; minimum_investment = $pricePerFraction; expected_annual_return = 8.5}
    if ($asset) { $script:ASSETS += @{id = $asset.id; name = $info.name; seller_id = $seller.id; fractions = $info.fractions; price = $pricePerFraction} }
}

Write-Host "Created $($ASSETS.Count) assets" -ForegroundColor Green
Write-Host ""

Write-Host "Phase 4: Execute Purchases" -ForegroundColor Cyan
$buyers = $USERS | Where-Object { $_.role -in @("buyer", "investor") }
$purchaseCount = 0
foreach ($buyer in $buyers) {
    $asset = $ASSETS | Get-Random
    $fractions = Get-Random -Minimum 1 -Maximum 5
    $purchase = Test-API -Name "Purchase by $($buyer.email)" -Method POST -Endpoint "/api/assets/$($asset.id)/purchase" -Headers @{Authorization = "Bearer $($buyer.token)"} -Body @{fraction_count = $fractions; payment_method = "solana"; payment_address = "SoL" + -join ((1..40) | ForEach-Object { [char](Get-Random -Minimum 65 -Maximum 90) })}
    if ($purchase) { $purchaseCount++ }
}

Write-Host "Executed $purchaseCount purchases" -ForegroundColor Green
Write-Host ""

Write-Host "Phase 5: Compliance Checks" -ForegroundColor Cyan
Test-API -Name "Check BOI Reporting" -Method GET -Endpoint "/api/compliance/boi/status" -Headers @{Authorization = "Bearer $($sellers[0].token)"} | Out-Null
Test-API -Name "Check SAR Alerts" -Method GET -Endpoint "/api/compliance/sar/alerts" -Headers @{Authorization = "Bearer $($sellers[0].token)"} | Out-Null
Test-API -Name "Check Disclosure Requirements" -Method GET -Endpoint "/api/compliance/disclosure/requirements" -Headers @{Authorization = "Bearer $($sellers[0].token)"} | Out-Null
Test-API -Name "Check Blue Sky Compliance" -Method GET -Endpoint "/api/compliance/blue-sky/status" -Headers @{Authorization = "Bearer $($sellers[0].token)"} | Out-Null

Write-Host ""
Write-Host "Test Results Summary" -ForegroundColor Cyan
Write-Host "===================" -ForegroundColor Cyan
$passCount = ($TEST_RESULTS | Where-Object { $_.Status -eq "PASS" }).Count
$failCount = ($TEST_RESULTS | Where-Object { $_.Status -eq "FAIL" }).Count
$totalCount = $TEST_RESULTS.Count
$successRate = if ($totalCount -gt 0) { [math]::Round(($passCount / $totalCount) * 100, 2) } else { 0 }

Write-Host "Total Tests: $totalCount"
Write-Host "Passed: $passCount" -ForegroundColor Green
Write-Host "Failed: $failCount" -ForegroundColor Red
Write-Host "Users: $($USERS.Count) | Assets: $($ASSETS.Count) | Purchases: $purchaseCount"
Write-Host "Success Rate: $successRate%" -ForegroundColor $(if ($successRate -ge 90) { "Green" } elseif ($successRate -ge 70) { "Yellow" } else { "Red" })

$results = @{timestamp = $timestamp; summary = @{total_tests = $totalCount; passed = $passCount; failed = $failCount; success_rate = $successRate}; users = $USERS.Count; assets = $ASSETS.Count; purchases = $purchaseCount}
$results | ConvertTo-Json -Depth 10 | Out-File "test-results-$timestamp.json"
Write-Host ""
Write-Host "Results saved to: test-results-$timestamp.json" -ForegroundColor Cyan
Write-Host "Test Complete!" -ForegroundColor Cyan
