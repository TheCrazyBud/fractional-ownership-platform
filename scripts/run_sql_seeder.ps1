# SQL Database Seeder Runner
# This script seeds the PostgreSQL database with demo data

Write-Host ""
Write-Host "===================================================================" -ForegroundColor Cyan
Write-Host "  CO-OWNERSHIP MARKETPLACE - DATABASE SEEDER" -ForegroundColor Cyan
Write-Host "===================================================================" -ForegroundColor Cyan
Write-Host ""

# Database connection parameters
$DB_NAME = "co_ownership_marketplace"
$DB_USER = "postgres"
$DB_HOST = "localhost"
$DB_PORT = "5432"

# PostgreSQL binary path
$PSQL_PATH = "C:\Program Files\PostgreSQL\17\bin\psql.exe"

if (-not (Test-Path $PSQL_PATH)) {
    Write-Host "PostgreSQL psql not found at: $PSQL_PATH" -ForegroundColor Red
    Write-Host "Please update the PSQL_PATH variable in this script" -ForegroundColor Yellow
    exit 1
}

Write-Host ""
Write-Host "Checking database connection..." -ForegroundColor Yellow

# Test database connection
try {
    $env:PGPASSWORD = "postgres"
    $testQuery = "SELECT 1"
    $result = & $PSQL_PATH -h $DB_HOST -p $DB_PORT -U $DB_USER -d $DB_NAME -c $testQuery 2>&1
    
    if ($LASTEXITCODE -eq 0) {
        Write-Host "Database connection successful" -ForegroundColor Green
    } else {
        throw "Connection failed"
    }
} catch {
    Write-Host "Cannot connect to database!" -ForegroundColor Red
    Write-Host "   Please ensure PostgreSQL is running and accessible" -ForegroundColor Yellow
    Write-Host "   Database: $DB_NAME" -ForegroundColor White
    Write-Host "   Host: ${DB_HOST}:${DB_PORT}" -ForegroundColor White
    Write-Host ""
    Write-Host "   To start PostgreSQL:" -ForegroundColor Yellow
    Write-Host "   - Windows: Start PostgreSQL service from Services" -ForegroundColor White
    Write-Host "   - Or use Docker: docker run -d -p 5432:5432 -e POSTGRES_PASSWORD=postgres postgres" -ForegroundColor White
    Write-Host ""
    exit 1
}

Write-Host ""
Write-Host "Seeding database with demo data..." -ForegroundColor Yellow
Write-Host ""

# Run the SQL seeding script
$env:PGPASSWORD = "postgres"
$sqlFile = Join-Path $PSScriptRoot "seed_database.sql"

if (Test-Path $sqlFile) {
    Write-Host "  Running SQL script: $sqlFile" -ForegroundColor White
    & $PSQL_PATH -h $DB_HOST -p $DB_PORT -U $DB_USER -d $DB_NAME -f $sqlFile
    
    if ($LASTEXITCODE -eq 0) {
        Write-Host ""
        Write-Host "Database seeding completed successfully!" -ForegroundColor Green
    } else {
        Write-Host ""
        Write-Host "Database seeding failed!" -ForegroundColor Red
        exit 1
    }
} else {
    Write-Host "SQL file not found: $sqlFile" -ForegroundColor Red
    exit 1
}

Write-Host ""
Write-Host "===================================================================" -ForegroundColor Cyan
Write-Host "  DATABASE SEEDING SUMMARY" -ForegroundColor Green
Write-Host "===================================================================" -ForegroundColor Cyan
Write-Host ""

# Show summary statistics
Write-Host "Querying database statistics..." -ForegroundColor Yellow
Write-Host ""

$env:PGPASSWORD = "postgres"

# Count users
$userCount = & $PSQL_PATH -h $DB_HOST -p $DB_PORT -U $DB_USER -d $DB_NAME -t -c "SELECT COUNT(*) FROM users WHERE email LIKE '%@demo.marketplace.com';"
Write-Host "  Demo Users Created: $($userCount.Trim())" -ForegroundColor White

# Count assets
$assetCount = & $PSQL_PATH -h $DB_HOST -p $DB_PORT -U $DB_USER -d $DB_NAME -t -c "SELECT COUNT(*) FROM assets WHERE status = 'active';"
Write-Host "  Assets Created: $($assetCount.Trim())" -ForegroundColor White

# Count ownership records
$ownershipCount = & $PSQL_PATH -h $DB_HOST -p $DB_PORT -U $DB_USER -d $DB_NAME -t -c "SELECT COUNT(*) FROM ownership_records;"
Write-Host "  Ownership Records: $($ownershipCount.Trim())" -ForegroundColor White

# Count compliance records
$complianceCount = & $PSQL_PATH -h $DB_HOST -p $DB_PORT -U $DB_USER -d $DB_NAME -t -c "SELECT COUNT(*) FROM compliance_records;"
Write-Host "  Compliance Records: $($complianceCount.Trim())" -ForegroundColor White

Write-Host ""
Write-Host "===================================================================" -ForegroundColor Cyan
Write-Host ""
Write-Host "All demo data has been seeded successfully!" -ForegroundColor Green
Write-Host ""
Write-Host "Next Steps:" -ForegroundColor Yellow
Write-Host "  1. Start the backend: cd backend; cargo run --release" -ForegroundColor White
Write-Host "  2. Start the frontend: cd frontend; npm run dev" -ForegroundColor White
Write-Host "  3. Open the platform: http://localhost:3000" -ForegroundColor White
Write-Host "  4. View demo users and assets in the UI" -ForegroundColor White
Write-Host ""
Write-Host "All ownership records are tracked and ready for blockchain sync" -ForegroundColor Cyan
Write-Host ""
