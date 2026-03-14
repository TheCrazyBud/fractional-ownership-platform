# Simple Platform Test Script
$API_BASE = "http://localhost:8081/api"

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "CO-OWNERSHIP MARKETPLACE - PLATFORM TEST" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Test 1: Health Check
Write-Host "1. Health Check" -ForegroundColor Yellow
try {
    $health = Invoke-RestMethod -Uri "http://localhost:8081/health" -Method GET
    Write-Host "  Status: $($health.status)" -ForegroundColor Green
    Write-Host "  Service: $($health.service)" -ForegroundColor Green
    Write-Host "  Version: $($health.version)" -ForegroundColor Green
} catch {
    Write-Host "  FAILED: $($_.Exception.Message)" -ForegroundColor Red
}
Write-Host ""

# Test 2: List Users
Write-Host "2. List Users (Demo Data)" -ForegroundColor Yellow
try {
    $users = Invoke-RestMethod -Uri "$API_BASE/users" -Method GET
    Write-Host "  Found $($users.Count) users" -ForegroundColor Green
    if ($users.Count -gt 0) {
        Write-Host "  Sample user: $($users[0].email)" -ForegroundColor Gray
    }
} catch {
    Write-Host "  FAILED: $($_.Exception.Message)" -ForegroundColor Red
}
Write-Host ""

# Test 3: List Assets
Write-Host "3. List Assets" -ForegroundColor Yellow
try {
    $assets = Invoke-RestMethod -Uri "$API_BASE/assets" -Method GET
    Write-Host "  Found $($assets.Count) assets" -ForegroundColor Green
    if ($assets.Count -gt 0) {
        $asset = $assets[0]
        Write-Host "  Sample asset: $($asset.title)" -ForegroundColor Gray
        Write-Host "  Valuation: `$$($asset.valuation)" -ForegroundColor Gray
        Write-Host "  Type: $($asset.asset_type)" -ForegroundColor Gray
    }
} catch {
    Write-Host "  FAILED: $($_.Exception.Message)" -ForegroundColor Red
}
Write-Host ""

# Test 4: Get Asset Details
if ($assets -and $assets.Count -gt 0) {
    Write-Host "4. Get Asset Details" -ForegroundColor Yellow
    try {
        $assetId = $assets[0].id
        $assetDetail = Invoke-RestMethod -Uri "$API_BASE/assets/$assetId" -Method GET
        Write-Host "  Asset ID: $($assetDetail.id)" -ForegroundColor Green
        Write-Host "  Title: $($assetDetail.title)" -ForegroundColor Green
        Write-Host "  Total Fractions: $($assetDetail.total_fractions)" -ForegroundColor Green
        Write-Host "  Available: $($assetDetail.available_fractions)" -ForegroundColor Green
    } catch {
        Write-Host "  FAILED: $($_.Exception.Message)" -ForegroundColor Red
    }
    Write-Host ""
}

# Test 5: Get Asset Ownership
if ($assets -and $assets.Count -gt 0) {
    Write-Host "5. Get Asset Ownership" -ForegroundColor Yellow
    try {
        $assetId = $assets[0].id
        $ownership = Invoke-RestMethod -Uri "$API_BASE/assets/$assetId/ownership" -Method GET
        Write-Host "  Found $($ownership.Count) owners" -ForegroundColor Green
        if ($ownership.Count -gt 0) {
            Write-Host "  Sample owner owns $($ownership[0].fraction_count) fractions" -ForegroundColor Gray
        }
    } catch {
        Write-Host "  FAILED: $($_.Exception.Message)" -ForegroundColor Red
    }
    Write-Host ""
}

# Test 6: Check Compliance Records
if ($users -and $users.Count -gt 0) {
    Write-Host "6. Check User Compliance" -ForegroundColor Yellow
    try {
        $userId = $users[0].id
        $compliance = Invoke-RestMethod -Uri "$API_BASE/compliance/user/$userId" -Method GET
        Write-Host "  Found $($compliance.Count) compliance records" -ForegroundColor Green
    } catch {
        Write-Host "  FAILED: $($_.Exception.Message)" -ForegroundColor Red
    }
    Write-Host ""
}

# Test 7: List Proposals
Write-Host "7. List Governance Proposals" -ForegroundColor Yellow
try {
    $proposals = Invoke-RestMethod -Uri "$API_BASE/governance/proposals" -Method GET
    Write-Host "  Found $($proposals.Count) proposals" -ForegroundColor Green
} catch {
    Write-Host "  FAILED: $($_.Exception.Message)" -ForegroundColor Red
}
Write-Host ""

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "TEST COMPLETE" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
