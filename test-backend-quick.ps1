# Quick Backend Test Script
$baseUrl = "http://localhost:8081"

Write-Host "Quick Backend Test" -ForegroundColor Cyan
Write-Host ""

# Test 1: Health Check
Write-Host "Test 1: Health Check..." -ForegroundColor Yellow
try {
    $response = Invoke-RestMethod -Uri "$baseUrl/health" -Method Get
    Write-Host "PASS: Health check" -ForegroundColor Green
} catch {
    Write-Host "FAIL: Health check - $_" -ForegroundColor Red
}

# Test 2: Create User
Write-Host "Test 2: Create User..." -ForegroundColor Yellow
$userData = @{
    email = "test@example.com"
    wallet_address = "0x1234567890123456789012345678901234567890"
    first_name = "Test"
    last_name = "User"
} | ConvertTo-Json

try {
    $user = Invoke-RestMethod -Uri "$baseUrl/api/users/register" -Method Post -Body $userData -ContentType "application/json"
    Write-Host "PASS: User created - ID: $($user.id)" -ForegroundColor Green
} catch {
    Write-Host "FAIL: User creation - $_" -ForegroundColor Red
}

# Test 3: List Assets
Write-Host "Test 3: List Assets..." -ForegroundColor Yellow
try {
    $assets = Invoke-RestMethod -Uri "$baseUrl/api/assets?limit=5" -Method Get
    Write-Host "PASS: Assets listed - Found $($assets.Count) assets" -ForegroundColor Green
} catch {
    Write-Host "FAIL: Asset listing - $_" -ForegroundColor Red
}

Write-Host ""
Write-Host "Test Complete" -ForegroundColor Cyan
