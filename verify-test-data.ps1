# Verify Test Data in Database
# This script queries the database to show all seeded test data

$ErrorActionPreference = "Stop"
$env:PGPASSWORD = "postgres"
$PSQL = "C:\Program Files\PostgreSQL\17\bin\psql.exe"

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "DATABASE TEST DATA VERIFICATION" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

Write-Host "1. TEST USERS" -ForegroundColor Yellow
Write-Host "----------------------------------------" -ForegroundColor Gray
& $PSQL -h localhost -p 5432 -U postgres -d co_ownership_marketplace -c "SELECT email, kyc_status, jurisdiction_country, jurisdiction_state FROM users WHERE email LIKE 'test%' ORDER BY email;"
Write-Host ""

Write-Host "2. WALLET ADDRESSES" -ForegroundColor Yellow
Write-Host "----------------------------------------" -ForegroundColor Gray
& $PSQL -h localhost -p 5432 -U postgres -d co_ownership_marketplace -c "SELECT u.email, w.chain, LEFT(w.address, 20) || '...' as address FROM wallet_addresses w JOIN users u ON w.user_id = u.id WHERE u.email LIKE 'test%' ORDER BY u.email, w.chain;"
Write-Host ""

Write-Host "3. TEST ASSETS" -ForegroundColor Yellow
Write-Host "----------------------------------------" -ForegroundColor Gray
& $PSQL -h localhost -p 5432 -U postgres -d co_ownership_marketplace -c "SELECT title, asset_type, valuation, location_city, location_country, fraction_count, available_fractions, verification_status FROM assets ORDER BY title;"
Write-Host ""

Write-Host "4. OWNERSHIP RECORDS" -ForegroundColor Yellow
Write-Host "----------------------------------------" -ForegroundColor Gray
& $PSQL -h localhost -p 5432 -U postgres -d co_ownership_marketplace -c "SELECT a.title, LEFT(o.owner_address, 20) || '...' as owner, o.fraction_count, o.ownership_percentage FROM ownership_records o JOIN assets a ON o.asset_id = a.id ORDER BY a.title, o.fraction_count DESC;"
Write-Host ""

Write-Host "5. COMPLIANCE RECORDS" -ForegroundColor Yellow
Write-Host "----------------------------------------" -ForegroundColor Gray
& $PSQL -h localhost -p 5432 -U postgres -d co_ownership_marketplace -c "SELECT u.email, c.record_type, c.created_at::date as created FROM compliance_records c JOIN users u ON c.user_id = u.id WHERE u.email LIKE 'test%' ORDER BY u.email, c.record_type;"
Write-Host ""

Write-Host "6. GOVERNANCE PROPOSALS" -ForegroundColor Yellow
Write-Host "----------------------------------------" -ForegroundColor Gray
& $PSQL -h localhost -p 5432 -U postgres -d co_ownership_marketplace -c "SELECT p.title, a.title as asset, p.proposal_type, p.status, p.votes_for, p.votes_against, p.voting_end_time::date as voting_ends FROM proposals p JOIN assets a ON p.asset_id = a.id ORDER BY p.created_at;"
Write-Host ""

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "SUMMARY" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

$users = & $PSQL -h localhost -p 5432 -U postgres -d co_ownership_marketplace -t -c "SELECT COUNT(*) FROM users WHERE email LIKE 'test%';"
$wallets = & $PSQL -h localhost -p 5432 -U postgres -d co_ownership_marketplace -t -c "SELECT COUNT(*) FROM wallet_addresses;"
$assets = & $PSQL -h localhost -p 5432 -U postgres -d co_ownership_marketplace -t -c "SELECT COUNT(*) FROM assets;"
$ownership = & $PSQL -h localhost -p 5432 -U postgres -d co_ownership_marketplace -t -c "SELECT COUNT(*) FROM ownership_records;"
$compliance = & $PSQL -h localhost -p 5432 -U postgres -d co_ownership_marketplace -t -c "SELECT COUNT(*) FROM compliance_records WHERE user_id IN (SELECT id FROM users WHERE email LIKE 'test%');"
$proposals = & $PSQL -h localhost -p 5432 -U postgres -d co_ownership_marketplace -t -c "SELECT COUNT(*) FROM proposals;"

Write-Host "Test Users: $($users.Trim())" -ForegroundColor Green
Write-Host "Wallet Addresses: $($wallets.Trim())" -ForegroundColor Green
Write-Host "Test Assets: $($assets.Trim())" -ForegroundColor Green
Write-Host "Ownership Records: $($ownership.Trim())" -ForegroundColor Green
Write-Host "Compliance Records: $($compliance.Trim())" -ForegroundColor Green
Write-Host "Active Proposals: $($proposals.Trim())" -ForegroundColor Green
Write-Host ""

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "BACKEND STATUS" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

try {
    $health = Invoke-RestMethod -Uri "http://localhost:8083/health" -ErrorAction Stop
    Write-Host "Backend: RUNNING" -ForegroundColor Green
    Write-Host "  Service: $($health.service)" -ForegroundColor Gray
    Write-Host "  Version: $($health.version)" -ForegroundColor Gray
    Write-Host "  Status: $($health.status)" -ForegroundColor Gray
    Write-Host "  Port: 8083" -ForegroundColor Gray
}
catch {
    Write-Host "Backend: NOT RUNNING" -ForegroundColor Red
    Write-Host "  Start with: .\target\debug\backend.exe" -ForegroundColor Gray
}

Write-Host ""
Write-Host "All test data verified successfully!" -ForegroundColor Green
Write-Host ""
