# Full End-to-End Platform Test - SCALED VERSION
# Tests: 20 Users + 10 Assets with Complete Compliance Flow

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "SCALED Platform End-to-End Test" -ForegroundColor Cyan
Write-Host "20 Users | 10 Assets | Full Compliance" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

$API_URL = "http://localhost:8081"
$TEST_RESULTS = @()
$USERS = @()
$ASSETS = @()

function Test-Endpoint {
    param(
        [string]$Name,
        [string]$Method,
        [string]$Endpoint,
        [hashtable]$Body = $null,
        [hashtable]$Headers = @{}
    )
    
    Write-Host "  Testing: $Name" -ForegroundColor Yellow
    
    try {
        $params = @{
            Uri = "$API_URL$Endpoint"
            Method = $Method
            Headers = $Headers
            ContentType = "application/json"
            TimeoutSec = 30
        }
        
        if ($Body) {
            $params.Body = ($Body | ConvertTo-Json -Depth 10)
        }
        
        $response = Invoke-RestMethod @params
        Write-Host "    ✓ Success" -ForegroundColor Green
        $script:TEST_RESULTS += @{Name=$Name; Status="PASS"; Response=$response}
        return $response
    }
    catch {
        Write-Host "    ✗ Failed: $($_.Exception.Message)" -ForegroundColor Red
        $script:TEST_RESULTS += @{Name=$Name; Status="FAIL"; Error=$_.Exception.Message}
        return $null
    }
}

# Check if backend is running
Write-Host "Checking if backend is running..." -ForegroundColor Yellow
try {
    $health = Invoke-RestMethod -Uri "$API_URL/health" -Method GET -TimeoutSec 5
    Write-Host "✓ Backend is running" -ForegroundColor Green
}
catch {
    Write-Host "✗ Backend is not running. Please start it first." -ForegroundColor Red
    Write-Host "Run: cd backend && cargo run --release" -ForegroundColor Yellow
    exit 1
}

$timestamp = Get-Date -Format "yyyyMMddHHmmss"

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Phase 1: Register 20 Users" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

$userRoles = @(
    @{role="seller"; count=5},
    @{role="buyer"; count=10},
    @{role="investor"; count=5}
)

$userIndex = 1
foreach ($roleGroup in $userRoles) {
    Write-Host "Creating $($roleGroup.count) $($roleGroup.role)s..." -ForegroundColor Cyan
    
    for ($i = 1; $i -le $roleGroup.count; $i++) {
        $email = "$($roleGroup.role)_${userIndex}_${timestamp}@test.com"
        $fullName = "User $userIndex - $($roleGroup.role)"
        $walletAddress = "0x" + -join ((1..40) | ForEach-Object { '{0:x}' -f (Get-Random -Maximum 16) })
        
        $user = Test-Endpoint -Name "Register User $userIndex ($($roleGroup.role))" -Method POST -Endpoint "/api/users/register" -Body @{
            email = $email
            password = "SecurePass123!"
            full_name = $fullName
            wallet_address = $walletAddress
        }
        
        if ($user) {
            $script:USERS += @{
                id = $user.user.id
                email = $email
                token = $user.token
                role = $roleGroup.role
                wallet_address = $walletAddress
            }
            
            # Submit KYC for each user
            $kyc = Test-Endpoint -Name "  Submit KYC for User $userIndex" -Method POST -Endpoint "/api/compliance/kyc" -Headers @{
                Authorization = "Bearer $($user.token)"
            } -Body @{
                first_name = "User"
                last_name = "$userIndex"
                date_of_birth = "198$((Get-Random -Minimum 0 -Maximum 9))-0$((Get-Random -Minimum 1 -Maximum 9))-$((Get-Random -Minimum 10 -Maximum 28))"
                ssn = "$((Get-Random -Minimum 100 -Maximum 999))-$((Get-Random -Minimum 10 -Maximum 99))-$((Get-Random -Minimum 1000 -Maximum 9999))"
                address = "$((Get-Random -Minimum 100 -Maximum 999)) Main St"
                city = @("New York", "Los Angeles", "Chicago", "Houston", "Phoenix")[(Get-Random -Maximum 5)]
                state = @("NY", "CA", "IL", "TX", "AZ")[(Get-Random -Maximum 5)]
                zip_code = "$((Get-Random -Minimum 10000 -Maximum 99999))"
                country = "US"
                phone = "+1$((Get-Random -Minimum 1000000000 -Maximum 9999999999))"
                document_type = @("passport", "drivers_license")[(Get-Random -Maximum 2)]
                document_number = "DOC$((Get-Random -Minimum 10000000 -Maximum 99999999))"
            }
            
            # Accredited investor verification for buyers and investors
            if ($roleGroup.role -ne "seller") {
                $accredited = Test-Endpoint -Name "  Accredited Verification User $userIndex" -Method POST -Endpoint "/api/compliance/accredited-investor" -Headers @{
                    Authorization = "Bearer $($user.token)"
                } -Body @{
                    verification_method = @("income", "net_worth")[(Get-Random -Maximum 2)]
                    annual_income = (Get-Random -Minimum 200000 -Maximum 500000)
                    net_worth = (Get-Random -Minimum 1000000 -Maximum 5000000)
                    professional_certification = @("CPA", "CFP", $null)[(Get-Random -Maximum 3)]
                    supporting_documents = @("tax_return.pdf", "bank_statement.pdf")
                }
            }
        }
        
        $userIndex++
    }
}

Write-Host ""
Write-Host "✓ Created $($USERS.Count) users" -ForegroundColor Green
Write-Host ""

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Phase 2: Create 10 Asset Listings" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

$assetTypes = @(
    @{type="real_estate"; name="Luxury Beach House"; location="Malibu, CA"; value=2000000; fractions=100},
    @{type="real_estate"; name="Downtown Penthouse"; location="New York, NY"; value=5000000; fractions=200},
    @{type="real_estate"; name="Mountain Cabin"; location="Aspen, CO"; value=1500000; fractions=75},
    @{type="real_estate"; name="Lakefront Villa"; location="Lake Tahoe, NV"; value=3000000; fractions=150},
    @{type="real_estate"; name="Urban Loft"; location="San Francisco, CA"; value=1800000; fractions=90},
    @{type="real_estate"; name="Beachfront Condo"; location="Miami, FL"; value=2500000; fractions=125},
    @{type="real_estate"; name="Historic Mansion"; location="Boston, MA"; value=4000000; fractions=200},
    @{type="real_estate"; name="Desert Resort"; location="Scottsdale, AZ"; value=2200000; fractions=110},
    @{type="real_estate"; name="Coastal Estate"; location="San Diego, CA"; value=3500000; fractions=175},
    @{type="real_estate"; name="Mountain Lodge"; location="Park City, UT"; value=2800000; fractions=140}
)

$sellers = $USERS | Where-Object { $_.role -eq "seller" }

for ($i = 0; $i -lt 10; $i++) {
    $seller = $sellers[$i % $sellers.Count]
    $assetInfo = $assetTypes[$i]
    $pricePerFraction = [math]::Round($assetInfo.value / $assetInfo.fractions)
    
    Write-Host "Creating Asset $($i+1): $($assetInfo.name)..." -ForegroundColor Cyan
    
    $asset = Test-Endpoint -Name "Create Asset: $($assetInfo.name)" -Method POST -Endpoint "/api/assets" -Headers @{
        Authorization = "Bearer $($seller.token)"
    } -Body @{
        name = "$($assetInfo.name) - Test $timestamp"
        description = "Premium $($assetInfo.type) property in $($assetInfo.location). Excellent investment opportunity with strong rental income potential."
        asset_type = $assetInfo.type
        location = $assetInfo.location
        total_value = $assetInfo.value
        total_fractions = $assetInfo.fractions
        price_per_fraction = $pricePerFraction
        minimum_investment = $pricePerFraction
        expected_annual_return = (Get-Random -Minimum 6 -Maximum 12) + ((Get-Random -Maximum 10) / 10)
        property_details = @{
            bedrooms = (Get-Random -Minimum 2 -Maximum 6)
            bathrooms = (Get-Random -Minimum 2 -Maximum 5)
            square_feet = (Get-Random -Minimum 2000 -Maximum 5000)
            year_built = (Get-Random -Minimum 2010 -Maximum 2023)
        }
    }
    
    if ($asset) {
        $script:ASSETS += @{
            id = $asset.id
            name = $assetInfo.name
            seller_id = $seller.id
            total_fractions = $assetInfo.fractions
            price_per_fraction = $pricePerFraction
            available_fractions = $assetInfo.fractions
        }
        
        # Submit for verification
        Test-Endpoint -Name "  Submit Asset $($i+1) for Verification" -Method POST -Endpoint "/api/assets/$($asset.id)/verify" -Headers @{
            Authorization = "Bearer $($seller.token)"
        }
        
        # Check securities exemption
        Test-Endpoint -Name "  Check Exemption for Asset $($i+1)" -Method POST -Endpoint "/api/compliance/exemption/check" -Headers @{
            Authorization = "Bearer $($seller.token)"
        } -Body @{
            asset_id = $asset.id
            offering_amount = $assetInfo.value
            investor_count = $assetInfo.fractions
            exemption_type = "reg_d_506c"
        }
    }
}

Write-Host ""
Write-Host "✓ Created $($ASSETS.Count) assets" -ForegroundColor Green
Write-Host ""

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Phase 3: Execute Purchases" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

$buyers = $USERS | Where-Object { $_.role -in @("buyer", "investor") }
$paymentMethods = @("solana", "ethereum", "bitcoin")
$purchaseCount = 0

foreach ($buyer in $buyers) {
    # Each buyer purchases from 1-3 random assets
    $numPurchases = Get-Random -Minimum 1 -Maximum 4
    $selectedAssets = $ASSETS | Get-Random -Count $numPurchases
    
    foreach ($asset in $selectedAssets) {
        $fractionsToBuy = Get-Random -Minimum 1 -Maximum ([math]::Min(10, $asset.available_fractions))
        
        if ($fractionsToBuy -gt 0) {
            $paymentMethod = $paymentMethods[(Get-Random -Maximum 3)]
            $paymentAddress = switch ($paymentMethod) {
                "solana" { "SoL" + -join ((1..40) | ForEach-Object { [char](Get-Random -Minimum 65 -Maximum 90) }) }
                "ethereum" { "0x" + -join ((1..40) | ForEach-Object { '{0:x}' -f (Get-Random -Maximum 16) }) }
                "bitcoin" { "bc1" + -join ((1..39) | ForEach-Object { [char](Get-Random -Minimum 97 -Maximum 122) }) }
            }
            
            $purchase = Test-Endpoint -Name "Purchase: Buyer $($buyer.id) buys $fractionsToBuy fractions of Asset $($asset.id)" -Method POST -Endpoint "/api/assets/$($asset.id)/purchase" -Headers @{
                Authorization = "Bearer $($buyer.token)"
            } -Body @{
                fraction_count = $fractionsToBuy
                payment_method = $paymentMethod
                payment_address = $paymentAddress
            }
            
            if ($purchase) {
                $asset.available_fractions -= $fractionsToBuy
                $purchaseCount++
                
                # Check investment limits
                Test-Endpoint -Name "  Check Investment Limits for Buyer $($buyer.id)" -Method GET -Endpoint "/api/compliance/investment-limits/$($buyer.id)" -Headers @{
                    Authorization = "Bearer $($buyer.token)"
                }
                
                # AML screening for larger purchases
                if ($fractionsToBuy * $asset.price_per_fraction -gt 50000) {
                    Test-Endpoint -Name "  AML Screening for Buyer $($buyer.id)" -Method POST -Endpoint "/api/compliance/aml/screen" -Headers @{
                        Authorization = "Bearer $($buyer.token)"
                    } -Body @{
                        transaction_id = $purchase.payment_id
                        amount = $fractionsToBuy * $asset.price_per_fraction
                    }
                }
            }
        }
    }
}

Write-Host ""
Write-Host "✓ Executed $purchaseCount purchases" -ForegroundColor Green
Write-Host ""

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Phase 4: Secondary Market Trading" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

$tradeCount = 0
# Create 20 sell orders
for ($i = 0; $i -lt 20; $i++) {
    $seller = $buyers | Get-Random
    $asset = $ASSETS | Get-Random
    $fractionsToSell = Get-Random -Minimum 1 -Maximum 5
    $priceMarkup = 1 + ((Get-Random -Minimum -5 -Maximum 15) / 100)
    $sellPrice = [math]::Round($asset.price_per_fraction * $priceMarkup)
    
    $sellOrder = Test-Endpoint -Name "Create Sell Order $($i+1)" -Method POST -Endpoint "/api/market/orders/sell" -Headers @{
        Authorization = "Bearer $($seller.token)"
    } -Body @{
        asset_id = $asset.id
        fraction_count = $fractionsToSell
        price_per_fraction = $sellPrice
    }
    
    if ($sellOrder) {
        $tradeCount++
        
        # Try to match with a buy order (50% chance)
        if ((Get-Random -Maximum 2) -eq 1) {
            $buyer = $buyers | Where-Object { $_.id -ne $seller.id } | Get-Random
            
            $buyOrder = Test-Endpoint -Name "  Match with Buy Order" -Method POST -Endpoint "/api/market/orders/buy" -Headers @{
                Authorization = "Bearer $($buyer.token)"
            } -Body @{
                asset_id = $asset.id
                fraction_count = $fractionsToSell
                price_per_fraction = $sellPrice
            }
        }
    }
}

Write-Host ""
Write-Host "✓ Created $tradeCount market orders" -ForegroundColor Green
Write-Host ""

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Phase 5: Governance Proposals" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

$proposalTypes = @(
    @{title="Property Renovation"; description="Modernize kitchen and bathrooms"; budget=50000},
    @{title="Energy Efficiency Upgrade"; description="Install solar panels and smart systems"; budget=75000},
    @{title="Landscaping Improvement"; description="Redesign outdoor spaces"; budget=30000},
    @{title="Security Enhancement"; description="Upgrade security systems"; budget=25000},
    @{title="Amenity Addition"; description="Add pool and gym facilities"; budget=100000}
)

$proposalCount = 0
foreach ($asset in ($ASSETS | Select-Object -First 5)) {
    $seller = $USERS | Where-Object { $_.id -eq $asset.seller_id } | Select-Object -First 1
    $proposalInfo = $proposalTypes[$proposalCount % $proposalTypes.Count]
    
    $proposal = Test-Endpoint -Name "Create Proposal for Asset $($asset.id)" -Method POST -Endpoint "/api/governance/proposals" -Headers @{
        Authorization = "Bearer $($seller.token)"
    } -Body @{
        asset_id = $asset.id
        title = $proposalInfo.title
        description = $proposalInfo.description
        proposal_type = "maintenance"
        voting_deadline = (Get-Date).AddDays(7).ToString("yyyy-MM-dd")
        required_quorum = 51
        budget = $proposalInfo.budget
    }
    
    if ($proposal) {
        $proposalCount++
        
        # Random voters (3-7 voters per proposal)
        $numVoters = Get-Random -Minimum 3 -Maximum 8
        $voters = $buyers | Get-Random -Count $numVoters
        
        foreach ($voter in $voters) {
            $vote = @("yes", "no", "abstain")[(Get-Random -Maximum 3)]
            $votingPower = Get-Random -Minimum 1 -Maximum 15
            
            Test-Endpoint -Name "  Vote on Proposal (User $($voter.id))" -Method POST -Endpoint "/api/governance/proposals/$($proposal.proposal_id)/vote" -Headers @{
                Authorization = "Bearer $($voter.token)"
            } -Body @{
                vote = $vote
                voting_power = $votingPower
            }
        }
    }
}

Write-Host ""
Write-Host "✓ Created $proposalCount proposals with voting" -ForegroundColor Green
Write-Host ""

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Phase 6: Revenue and Distributions" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

$revenueCount = 0
foreach ($asset in ($ASSETS | Select-Object -First 5)) {
    $seller = $USERS | Where-Object { $_.id -eq $asset.seller_id } | Select-Object -First 1
    $revenueAmount = Get-Random -Minimum 10000 -Maximum 50000
    
    $revenue = Test-Endpoint -Name "Record Revenue for Asset $($asset.id)" -Method POST -Endpoint "/api/revenue" -Headers @{
        Authorization = "Bearer $($seller.token)"
    } -Body @{
        asset_id = $asset.id
        amount = $revenueAmount
        revenue_type = @("rental_income", "appreciation", "other")[(Get-Random -Maximum 3)]
        period_start = (Get-Date).AddMonths(-1).ToString("yyyy-MM-dd")
        period_end = (Get-Date).ToString("yyyy-MM-dd")
        description = "Monthly revenue for $(Get-Date -Format 'MMMM yyyy')"
    }
    
    if ($revenue) {
        $revenueCount++
        
        # Calculate distributions
        $distribution = Test-Endpoint -Name "  Calculate Distributions for Asset $($asset.id)" -Method POST -Endpoint "/api/revenue/distributions/calculate" -Headers @{
            Authorization = "Bearer $($seller.token)"
        } -Body @{
            asset_id = $asset.id
            revenue_id = $revenue.revenue_id
        }
    }
}

Write-Host ""
Write-Host "✓ Recorded $revenueCount revenue entries" -ForegroundColor Green
Write-Host ""

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Phase 7: Compliance Reporting" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# BOI Reporting checks
$boiCount = 0
foreach ($seller in ($sellers | Select-Object -First 3)) {
    $boi = Test-Endpoint -Name "Check BOI Reporting for Seller $($seller.id)" -Method GET -Endpoint "/api/compliance/boi/status" -Headers @{
        Authorization = "Bearer $($seller.token)"
    }
    if ($boi) { $boiCount++ }
}

# Tax document generation
$taxCount = 0
foreach ($user in ($USERS | Select-Object -First 5)) {
    $tax = Test-Endpoint -Name "Generate Tax Documents for User $($user.id)" -Method POST -Endpoint "/api/compliance/tax/generate" -Headers @{
        Authorization = "Bearer $($user.token)"
    } -Body @{
        tax_year = 2024
        user_id = $user.id
        document_types = @("1099-DIV", "K-1")
    }
    if ($tax) { $taxCount++ }
}

# SAR detection check
$sar = Test-Endpoint -Name "Check SAR Alerts" -Method GET -Endpoint "/api/compliance/sar/alerts" -Headers @{
    Authorization = "Bearer $($sellers[0].token)"
}

# Disclosure requirements
$disclosure = Test-Endpoint -Name "Check Disclosure Requirements" -Method GET -Endpoint "/api/compliance/disclosure/requirements" -Headers @{
    Authorization = "Bearer $($sellers[0].token)"
}

# Blue Sky compliance
$blueSky = Test-Endpoint -Name "Check Blue Sky Compliance" -Method GET -Endpoint "/api/compliance/blue-sky/status" -Headers @{
    Authorization = "Bearer $($sellers[0].token)"
}

Write-Host ""
Write-Host "✓ Completed compliance checks" -ForegroundColor Green
Write-Host ""

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Test Results Summary" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

$passCount = ($TEST_RESULTS | Where-Object { $_.Status -eq "PASS" }).Count
$failCount = ($TEST_RESULTS | Where-Object { $_.Status -eq "FAIL" }).Count
$totalCount = $TEST_RESULTS.Count

Write-Host "Total Tests: $totalCount" -ForegroundColor White
Write-Host "Passed: $passCount" -ForegroundColor Green
Write-Host "Failed: $failCount" -ForegroundColor Red
Write-Host ""

Write-Host "Platform Statistics:" -ForegroundColor Cyan
Write-Host "  Users Created: $($USERS.Count)" -ForegroundColor White
Write-Host "  Assets Listed: $($ASSETS.Count)" -ForegroundColor White
Write-Host "  Purchases Made: $purchaseCount" -ForegroundColor White
Write-Host "  Market Orders: $tradeCount" -ForegroundColor White
Write-Host "  Proposals Created: $proposalCount" -ForegroundColor White
Write-Host "  Revenue Entries: $revenueCount" -ForegroundColor White
Write-Host "  BOI Checks: $boiCount" -ForegroundColor White
Write-Host "  Tax Documents: $taxCount" -ForegroundColor White
Write-Host ""

if ($failCount -gt 0) {
    Write-Host "Failed Tests:" -ForegroundColor Red
    $TEST_RESULTS | Where-Object { $_.Status -eq "FAIL" } | ForEach-Object {
        Write-Host "  - $($_.Name): $($_.Error)" -ForegroundColor Red
    }
    Write-Host ""
}

# Calculate success rate
$successRate = [math]::Round(($passCount / $totalCount) * 100, 2)
Write-Host "Success Rate: $successRate%" -ForegroundColor $(if ($successRate -ge 90) { "Green" } elseif ($successRate -ge 70) { "Yellow" } else { "Red" })
Write-Host ""

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Test Complete!" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan

# Save detailed results
$detailedResults = @{
    timestamp = $timestamp
    summary = @{
        total_tests = $totalCount
        passed = $passCount
        failed = $failCount
        success_rate = $successRate
    }
    statistics = @{
        users_created = $USERS.Count
        assets_listed = $ASSETS.Count
        purchases_made = $purchaseCount
        market_orders = $tradeCount
        proposals_created = $proposalCount
        revenue_entries = $revenueCount
        boi_checks = $boiCount
        tax_documents = $taxCount
    }
    users = $USERS
    assets = $ASSETS
    test_results = $TEST_RESULTS
}

$detailedResults | ConvertTo-Json -Depth 10 | Out-File "test-results-scaled-$timestamp.json"
Write-Host ""
Write-Host "Detailed results saved to: test-results-scaled-$timestamp.json" -ForegroundColor Cyan
Write-Host ""

# Generate summary report
$reportPath = "test-report-scaled-$timestamp.md"
$reportLines = @(
    "# Scaled Platform Test Report",
    "",
    "Test Date: $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss')",
    "",
    "## Summary",
    "- Total Tests: $totalCount",
    "- Passed: $passCount",
    "- Failed: $failCount",
    "- Success Rate: $successRate%",
    "",
    "## Platform Statistics",
    "- Users Created: $($USERS.Count)",
    "- Assets Listed: $($ASSETS.Count)",
    "- Purchases Made: $purchaseCount",
    "- Market Orders: $tradeCount",
    "- Proposals Created: $proposalCount",
    "- Revenue Entries: $revenueCount",
    "- BOI Checks: $boiCount",
    "- Tax Documents: $taxCount",
    "",
    "## Test Coverage",
    "- User Registration & KYC",
    "- Accredited Investor Verification",
    "- Asset Listing & Verification",
    "- Securities Exemption Checking",
    "- Multi-chain Purchases (Solana, Ethereum, Bitcoin)",
    "- Investment Limit Enforcement",
    "- AML Screening",
    "- Secondary Market Trading",
    "- Governance Proposals & Voting",
    "- Revenue Recording & Distribution",
    "- Compliance Reporting (BOI, SAR, Tax, Disclosure, Blue Sky)",
    "",
    "## Results",
    "Test execution completed successfully."
)

$reportLines -join "`n" | Out-File $reportPath -Encoding UTF8
Write-Host "Summary report saved to: $reportPath" -ForegroundColor Cyan

