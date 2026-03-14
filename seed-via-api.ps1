# Seed Database via Backend API
# This script creates test data by calling the backend API endpoints

$ErrorActionPreference = "Continue"
$API_BASE = "http://localhost:8082"

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "DATABASE SEEDING VIA API" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Check backend health
Write-Host "Checking backend status..." -ForegroundColor Yellow
try {
    $health = Invoke-RestMethod -Uri "$API_BASE/health" -ErrorAction Stop
    Write-Host "Backend is healthy!" -ForegroundColor Green
    Write-Host "  Service: $($health.service)" -ForegroundColor Gray
    Write-Host "  Version: $($health.version)" -ForegroundColor Gray
}
catch {
    Write-Host "Backend is not accessible!" -ForegroundColor Red
    Write-Host "Please ensure the backend is running on port 8082" -ForegroundColor Yellow
    exit 1
}

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "CREATING TEST USERS" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Test users to create
$testUsers = @(
    @{ email = "test1@example.com"; password = "TestPassword123!"; country = "US"; state = "NY" },
    @{ email = "test2@example.com"; password = "TestPassword123!"; country = "US"; state = "CA" },
    @{ email = "test3@example.com"; password = "TestPassword123!"; country = "GB"; state = $null },
    @{ email = "test4@example.com"; password = "TestPassword123!"; country = "DE"; state = $null },
    @{ email = "test5@example.com"; password = "TestPassword123!"; country = "JP"; state = $null }
)

$createdUsers = @()

foreach ($user in $testUsers) {
    Write-Host "Creating user: $($user.email)..." -ForegroundColor Yellow
    
    $registerData = @{
        email = $user.email
        password = $user.password
    }
    
    try {
        $response = Invoke-RestMethod -Uri "$API_BASE/api/users/register" -Method POST -Body ($registerData | ConvertTo-Json) -ContentType "application/json" -ErrorAction Stop
        Write-Host "  Created successfully!" -ForegroundColor Green
        $createdUsers += @{
            email = $user.email
            password = $user.password
            id = $response.id
        }
    }
    catch {
        $statusCode = $_.Exception.Response.StatusCode.value__
        if ($statusCode -eq 409) {
            Write-Host "  User already exists, skipping..." -ForegroundColor Gray
            $createdUsers += @{
                email = $user.email
                password = $user.password
                id = $null
            }
        }
        else {
            Write-Host "  Failed: $($_.Exception.Message)" -ForegroundColor Red
        }
    }
}

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "AUTHENTICATING TEST USER" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Login with first test user to get auth token
$loginData = @{
    email = "test1@example.com"
    password = "TestPassword123!"
}

Write-Host "Logging in as test1@example.com..." -ForegroundColor Yellow

try {
    $authResponse = Invoke-RestMethod -Uri "$API_BASE/api/auth/login" -Method POST -Body ($loginData | ConvertTo-Json) -ContentType "application/json" -ErrorAction Stop
    $authToken = $authResponse.token
    Write-Host "  Login successful!" -ForegroundColor Green
    Write-Host "  Token: $($authToken.Substring(0, 20))..." -ForegroundColor Gray
}
catch {
    Write-Host "  Login failed: $($_.Exception.Message)" -ForegroundColor Red
    Write-Host ""
    Write-Host "Cannot proceed without authentication" -ForegroundColor Yellow
    exit 1
}

$headers = @{
    "Authorization" = "Bearer $authToken"
    "Content-Type" = "application/json"
}

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "CREATING TEST ASSETS" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Test assets to create
$testAssets = @(
    @{
        asset_type = "REAL_ESTATE"
        title = "Luxury Yacht - Mediterranean Dream"
        description = "85-foot luxury yacht with 4 cabins, modern amenities, and professional crew quarters."
        valuation = "5000000.00"
        location = @{
            country = "MC"
            state = $null
            city = "Monaco"
        }
        fraction_count = 10000
    },
    @{
        asset_type = "REAL_ESTATE"
        title = "Commercial Building - Downtown Manhattan"
        description = "12-story office building in prime Manhattan location with retail ground floor."
        valuation = "25000000.00"
        location = @{
            country = "US"
            state = "NY"
            city = "New York"
        }
        fraction_count = 50000
    },
    @{
        asset_type = "REAL_ESTATE"
        title = "Private Jet - Gulfstream G650"
        description = "Long-range business jet with luxury interior, seating for 18 passengers."
        valuation = "65000000.00"
        location = @{
            country = "GB"
            state = $null
            city = "London"
        }
        fraction_count = 130000
    }
)

$createdAssets = @()

foreach ($asset in $testAssets) {
    Write-Host "Creating asset: $($asset.title)..." -ForegroundColor Yellow
    
    try {
        $response = Invoke-RestMethod -Uri "$API_BASE/api/assets" -Method POST -Headers $headers -Body ($asset | ConvertTo-Json -Depth 10) -ErrorAction Stop
        Write-Host "  Created successfully! ID: $($response.id)" -ForegroundColor Green
        $createdAssets += $response
    }
    catch {
        Write-Host "  Failed: $($_.Exception.Message)" -ForegroundColor Red
    }
}

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "SEEDING SUMMARY" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""
Write-Host "Users created/verified: $($createdUsers.Count)" -ForegroundColor White
Write-Host "Assets created: $($createdAssets.Count)" -ForegroundColor White
Write-Host "Authentication token obtained: Yes" -ForegroundColor White
Write-Host ""
Write-Host "Test user credentials:" -ForegroundColor Cyan
Write-Host "  Email: test1@example.com" -ForegroundColor Gray
Write-Host "  Password: TestPassword123!" -ForegroundColor Gray
Write-Host "  Token: $authToken" -ForegroundColor Gray
Write-Host ""

if ($createdAssets.Count -gt 0) {
    Write-Host "Database seeding completed successfully!" -ForegroundColor Green
    Write-Host ""
    Write-Host "You can now run E2E tests with authentication" -ForegroundColor Cyan
    exit 0
}
else {
    Write-Host "Warning: No assets were created" -ForegroundColor Yellow
    Write-Host "Some tests may not work without asset data" -ForegroundColor Yellow
    exit 0
}
