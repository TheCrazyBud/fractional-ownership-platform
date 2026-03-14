# Seed Database Script
# This script seeds the database with test data for E2E testing

$ErrorActionPreference = "Stop"

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "DATABASE SEEDING SCRIPT" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Check if PostgreSQL is accessible
Write-Host "Checking database connection..." -ForegroundColor Yellow

$env:PGPASSWORD = "postgres"
$dbHost = "localhost"
$dbPort = "5432"
$dbName = "co_ownership_marketplace"
$dbUser = "postgres"

# Try to connect using psql if available
$psqlPath = Get-Command psql -ErrorAction SilentlyContinue

if ($psqlPath) {
    Write-Host "Found psql, using direct connection..." -ForegroundColor Green
    
    # Execute seed script
    psql -h $dbHost -p $dbPort -U $dbUser -d $dbName -f scripts/seed_test_data.sql
    
    if ($LASTEXITCODE -eq 0) {
        Write-Host ""
        Write-Host "Database seeded successfully!" -ForegroundColor Green
        exit 0
    } else {
        Write-Host ""
        Write-Host "Failed to seed database" -ForegroundColor Red
        exit 1
    }
} else {
    Write-Host "psql not found, checking for Docker..." -ForegroundColor Yellow
    
    # Try Docker
    $dockerPath = Get-Command docker -ErrorAction SilentlyContinue
    
    if ($dockerPath) {
        Write-Host "Found Docker, using container connection..." -ForegroundColor Green
        
        # Check if postgres container is running
        $container = docker ps --filter "name=postgres" --format "{{.Names}}" 2>$null
        
        if ($container) {
            Write-Host "Found PostgreSQL container: $container" -ForegroundColor Green
            
            # Copy seed script to container and execute
            docker cp scripts/seed_test_data.sql ${container}:/tmp/seed_test_data.sql
            docker exec -i $container psql -U postgres -d co_ownership_marketplace -f /tmp/seed_test_data.sql
            
            if ($LASTEXITCODE -eq 0) {
                Write-Host ""
                Write-Host "Database seeded successfully!" -ForegroundColor Green
                exit 0
            } else {
                Write-Host ""
                Write-Host "Failed to seed database" -ForegroundColor Red
                exit 1
            }
        } else {
            Write-Host "PostgreSQL container not running" -ForegroundColor Red
            Write-Host ""
            Write-Host "Please start the database with:" -ForegroundColor Yellow
            Write-Host "  docker-compose up -d postgres" -ForegroundColor White
            exit 1
        }
    } else {
        Write-Host ""
        Write-Host "Neither psql nor Docker found!" -ForegroundColor Red
        Write-Host ""
        Write-Host "Options:" -ForegroundColor Yellow
        Write-Host "1. Install PostgreSQL client tools" -ForegroundColor White
        Write-Host "2. Install Docker Desktop" -ForegroundColor White
        Write-Host "3. Use a database GUI tool (pgAdmin, DBeaver, etc.)" -ForegroundColor White
        Write-Host ""
        Write-Host "Seed script location: scripts/seed_test_data.sql" -ForegroundColor Cyan
        exit 1
    }
}
