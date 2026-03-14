# Full End-to-End Platform Test
# Tests: User Registration -> KYC -> Asset Listing -> Purchase Flow

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Full Platform End-to-End Test" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

$API_URL = "http://localhost:8080"
$TEST_RESULTS = @()

function Test-Endpoint {
    param(
        [string]$Name,
        [string]$Method,
        [string]$Endpoint,
        [hashtable]$Body = $null,
        [hashtable]$Headers = @{}
    )
    
    Write-Host "Testing: $Name" -ForegroundColor Yellow
    
    try {
        $params = @{
            Uri = "$API_URL$Endpoint"
            Method = $Method
            Headers = $Headers
            ContentType = "application/json"
        }
        
        if ($Body) {
            $params.Body = ($Body | ConvertTo-Json -Depth 10)
        }
        
        $response = Invoke-RestMethod @params
        Write-Host "  ✓ Success" -ForegroundColor Green
        $script:TEST_RESULTS += @{Name=$Name; Status="PASS"; Response=$response}
        return $response
    }
    catch {
        Write-Host "  ✗ Failed: $($_.Exception.Message)" -ForegroundColor Red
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

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Phase 1: User Registration & KYC" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Generate unique test data
$timestamp = Get-Date -Format "yyyyMMddHHmmss"
$user1Email = "seller_$timestamp@test.com"
$user2Email = "buyer1_$timestamp@test.com"
$user3Email = "buyer2_$timestamp@test.com"

# Register User 1 (Asset Seller)
$user1 = Test-Endpoint -Name "Register User 1 (Seller)" -Method POST -Endpoint "/api/users/register" -Body @{
    email = $user1Email
    password = "SecurePass123!"
    full_name = "John Seller"
    wallet_address = "0x" + -join ((1..40) | ForEach-Object { '{0:x}' -f (Get-Random -Maximum 16) })
}

if ($user1) {
    $user1Token = $user1.token
    $user1Id = $user1.user.id
    
    # Submit KYC for User 1
    $kyc1 = Test-Endpoint -Name "Submit KYC for User 1" -Method POST -Endpoint "/api/compliance/kyc" -Headers @{
        Authorization = "Bearer $user1Token"
    } -Body @{
        first_name = "John"
        last_name = "Seller"
        date_of_birth = "1985-05-15"
        ssn = "123-45-6789"
        address = "123 Main St"
        city = "New York"
        state = "NY"
        zip_code = "10001"
        country = "US"
        phone = "+1234567890"
        document_type = "passport"
        document_number = "P12345678"
    }
    
    # Approve KYC (admin action - simulated)
    Write-Host "  Note: In production, KYC would be reviewed by compliance team" -ForegroundColor Cyan
}

# Register User 2 (Buyer 1)
$user2 = Test-Endpoint -Name "Register User 2 (Buyer 1)" -Method POST -Endpoint "/api/users/register" -Body @{
    email = $user2Email
    password = "SecurePass123!"
    full_name = "Jane Buyer"
    wallet_address = "0x" + -join ((1..40) | ForEach-Object { '{0:x}' -f (Get-Random -Maximum 16) })
}

if ($user2) {
    $user2Token = $user2.token
    $user2Id = $user2.user.id
    
    # Submit KYC for User 2
    $kyc2 = Test-Endpoint -Name "Submit KYC for User 2" -Method POST -Endpoint "/api/compliance/kyc" -Headers @{
        Authorization = "Bearer $user2Token"
    } -Body @{
        first_name = "Jane"
        last_name = "Buyer"
        date_of_birth = "1990-08-20"
        ssn = "987-65-4321"
        address = "456 Oak Ave"
        city = "Los Angeles"
        state = "CA"
        zip_code = "90001"
        country = "US"
        phone = "+1987654321"
        document_type = "drivers_license"
        document_number = "DL9876543"
    }
}

# Register User 3 (Buyer 2)
$user3 = Test-Endpoint -Name "Register User 3 (Buyer 2)" -Method POST -Endpoint "/api/users/register" -Body @{
    email = $user3Email
    password = "SecurePass123!"
    full_name = "Bob Investor"
    wallet_address = "0x" + -join ((1..40) | ForEach-Object { '{0:x}' -f (Get-Random -Maximum 16) })
}

if ($user3) {
    $user3Token = $user3.token
    $user3Id = $user3.user.id
    
    # Submit KYC for User 3
    $kyc3 = Test-Endpoint -Name "Submit KYC for User 3" -Method POST -Endpoint "/api/compliance/kyc" -Headers @{
        Authorization = "Bearer $user3Token"
    } -Body @{
        first_name = "Bob"
        last_name = "Investor"
        date_of_birth = "1988-03-10"
        ssn = "555-12-3456"
        address = "789 Pine Rd"
        city = "Chicago"
        state = "IL"
        zip_code = "60601"
        country = "US"
        phone = "+1555123456"
        document_type = "passport"
        document_number = "P98765432"
    }
}

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Phase 2: Asset Listing Creation" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

if ($user1Token) {
    # Create Asset Listing
    $asset = Test-Endpoint -Name "Create Asset Listing" -Method POST -Endpoint "/api/assets" -Headers @{
        Authorization = "Bearer $user1Token"
    } -Body @{
        name = "Luxury Beach House - Test $timestamp"
        description = "Beautiful beachfront property with 4 bedrooms, 3 bathrooms, and stunning ocean views"
        asset_type = "real_estate"
        location = "Malibu, CA"
        total_value = 2000000
        total_fractions = 100
        price_per_fraction = 20000
        minimum_investment = 20000
        expected_annual_return = 8.5
        property_details = @{
            bedrooms = 4
            bathrooms = 3
            square_feet = 3500
            year_built = 2018
        }
    }
    
    if ($asset) {
        $assetId = $asset.id
        
        # Upload asset documents (simulated)
        Write-Host "  Note: Document upload would include property deed, inspection reports, etc." -ForegroundColor Cyan
        
        # Submit for verification
        $verification = Test-Endpoint -Name "Submit Asset for Verification" -Method POST -Endpoint "/api/assets/$assetId/verify" -Headers @{
            Authorization = "Bearer $user1Token"
        }
        
        # Check securities exemption eligibility
        $exemption = Test-Endpoint -Name "Check Securities Exemption" -Method POST -Endpoint "/api/compliance/exemption/check" -Headers @{
            Authorization = "Bearer $user1Token"
        } -Body @{
            asset_id = $assetId
            offering_amount = 2000000
            investor_count = 100
            exemption_type = "reg_d_506c"
        }
    }
}

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Phase 3: Accredited Investor Verification" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Verify User 2 as Accredited Investor
if ($user2Token) {
    $accredited2 = Test-Endpoint -Name "Submit Accreditation for User 2" -Method POST -Endpoint "/api/compliance/accredited-investor" -Headers @{
        Authorization = "Bearer $user2Token"
    } -Body @{
        verification_method = "income"
        annual_income = 250000
        net_worth = 1500000
        professional_certification = "CPA"
        supporting_documents = @("tax_return_2023.pdf", "bank_statement.pdf")
    }
}

# Verify User 3 as Accredited Investor
if ($user3Token) {
    $accredited3 = Test-Endpoint -Name "Submit Accreditation for User 3" -Method POST -Endpoint "/api/compliance/accredited-investor" -Headers @{
        Authorization = "Bearer $user3Token"
    } -Body @{
        verification_method = "net_worth"
        annual_income = 180000
        net_worth = 2000000
        professional_certification = $null
        supporting_documents = @("financial_statement.pdf")
    }
}

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Phase 4: Investment & Purchase Flow" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

if ($assetId -and $user2Token) {
    # User 2 purchases fractions
    $purchase1 = Test-Endpoint -Name "User 2 Purchase (5 fractions)" -Method POST -Endpoint "/api/assets/$assetId/purchase" -Headers @{
        Authorization = "Bearer $user2Token"
    } -Body @{
        fraction_count = 5
        payment_method = "solana"
        payment_address = "SoL" + -join ((1..40) | ForEach-Object { [char](Get-Random -Minimum 65 -Maximum 90) })
    }
    
    if ($purchase1) {
        $payment1Id = $purchase1.payment_id
        
        # Simulate payment confirmation
        Write-Host "  Note: Payment monitoring would track blockchain transaction" -ForegroundColor Cyan
        
        # Check investment limits
        $limits2 = Test-Endpoint -Name "Check Investment Limits for User 2" -Method GET -Endpoint "/api/compliance/investment-limits/$user2Id" -Headers @{
            Authorization = "Bearer $user2Token"
        }
    }
}

if ($assetId -and $user3Token) {
    # User 3 purchases fractions
    $purchase2 = Test-Endpoint -Name "User 3 Purchase (10 fractions)" -Method POST -Endpoint "/api/assets/$assetId/purchase" -Headers @{
        Authorization = "Bearer $user3Token"
    } -Body @{
        fraction_count = 10
        payment_method = "ethereum"
        payment_address = "0x" + -join ((1..40) | ForEach-Object { '{0:x}' -f (Get-Random -Maximum 16) })
    }
    
    if ($purchase2) {
        $payment2Id = $purchase2.payment_id
        
        # Check AML screening
        $aml3 = Test-Endpoint -Name "AML Screening for User 3" -Method POST -Endpoint "/api/compliance/aml/screen" -Headers @{
            Authorization = "Bearer $user3Token"
        } -Body @{
            transaction_id = $payment2Id
            amount = 200000
        }
    }
}

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Phase 5: Secondary Market Trading" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

if ($assetId -and $user2Token) {
    # User 2 creates sell order
    $sellOrder = Test-Endpoint -Name "Create Sell Order (User 2)" -Method POST -Endpoint "/api/market/orders/sell" -Headers @{
        Authorization = "Bearer $user2Token"
    } -Body @{
        asset_id = $assetId
        fraction_count = 2
        price_per_fraction = 21000
    }
    
    if ($sellOrder) {
        $orderId = $sellOrder.id
        
        # User 3 creates buy order
        $buyOrder = Test-Endpoint -Name "Create Buy Order (User 3)" -Method POST -Endpoint "/api/market/orders/buy" -Headers @{
            Authorization = "Bearer $user3Token"
        } -Body @{
            asset_id = $assetId
            fraction_count = 2
            price_per_fraction = 21000
        }
        
        # Check order book
        $orderBook = Test-Endpoint -Name "Get Order Book" -Method GET -Endpoint "/api/market/assets/$assetId/orderbook"
    }
}

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Phase 6: Governance & Proposals" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

if ($assetId -and $user1Token) {
    # Create governance proposal
    $proposal = Test-Endpoint -Name "Create Governance Proposal" -Method POST -Endpoint "/api/governance/proposals" -Headers @{
        Authorization = "Bearer $user1Token"
    } -Body @{
        asset_id = $assetId
        title = "Property Renovation Proposal"
        description = "Propose $50,000 renovation to increase property value"
        proposal_type = "maintenance"
        voting_deadline = (Get-Date).AddDays(7).ToString("yyyy-MM-dd")
        required_quorum = 51
    }
    
    if ($proposal) {
        $proposalId = $proposal.id
        
        # User 2 votes
        $vote2 = Test-Endpoint -Name "User 2 Votes (Yes)" -Method POST -Endpoint "/api/governance/proposals/$proposalId/vote" -Headers @{
            Authorization = "Bearer $user2Token"
        } -Body @{
            vote = "yes"
            voting_power = 5
        }
        
        # User 3 votes
        $vote3 = Test-Endpoint -Name "User 3 Votes (Yes)" -Method POST -Endpoint "/api/governance/proposals/$proposalId/vote" -Headers @{
            Authorization = "Bearer $user3Token"
        } -Body @{
            vote = "yes"
            voting_power = 10
        }
    }
}

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Phase 7: Revenue & Distributions" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

if ($assetId -and $user1Token) {
    # Record revenue
    $revenue = Test-Endpoint -Name "Record Asset Revenue" -Method POST -Endpoint "/api/revenue" -Headers @{
        Authorization = "Bearer $user1Token"
    } -Body @{
        asset_id = $assetId
        amount = 15000
        revenue_type = "rental_income"
        period_start = (Get-Date).AddMonths(-1).ToString("yyyy-MM-dd")
        period_end = (Get-Date).ToString("yyyy-MM-dd")
    }
    
    # Calculate distributions
    $distribution = Test-Endpoint -Name "Calculate Distributions" -Method POST -Endpoint "/api/revenue/distributions/calculate" -Headers @{
        Authorization = "Bearer $user1Token"
    } -Body @{
        asset_id = $assetId
        revenue_id = $revenue.id
    }
}

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Phase 8: Compliance Reporting" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

if ($user1Token) {
    # Check BOI reporting requirements
    $boi = Test-Endpoint -Name "Check BOI Reporting" -Method GET -Endpoint "/api/compliance/boi/status" -Headers @{
        Authorization = "Bearer $user1Token"
    }
    
    # Check tax reporting
    $tax = Test-Endpoint -Name "Generate Tax Documents" -Method POST -Endpoint "/api/compliance/tax/generate" -Headers @{
        Authorization = "Bearer $user1Token"
    } -Body @{
        tax_year = 2024
        user_id = $user1Id
    }
    
    # Check disclosure requirements
    $disclosure = Test-Endpoint -Name "Check Disclosure Requirements" -Method GET -Endpoint "/api/compliance/disclosure/requirements" -Headers @{
        Authorization = "Bearer $user1Token"
    }
}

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

if ($failCount -gt 0) {
    Write-Host "Failed Tests:" -ForegroundColor Red
    $TEST_RESULTS | Where-Object { $_.Status -eq "FAIL" } | ForEach-Object {
        Write-Host "  - $($_.Name): $($_.Error)" -ForegroundColor Red
    }
}

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Test Complete!" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan

# Save results to file
$TEST_RESULTS | ConvertTo-Json -Depth 10 | Out-File "test-results-$timestamp.json"
Write-Host ""
Write-Host "Results saved to: test-results-$timestamp.json" -ForegroundColor Cyan
