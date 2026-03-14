# Simple SQL Execution Script
# Reads the SQL file and outputs instructions for manual execution

$ErrorActionPreference = "Stop"

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "SQL SCRIPT READY FOR EXECUTION" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

$sqlFile = "scripts/seed_test_data.sql"

if (Test-Path $sqlFile) {
    Write-Host "SQL script found: $sqlFile" -ForegroundColor Green
    Write-Host ""
    Write-Host "To seed the database, you have these options:" -ForegroundColor Cyan
    Write-Host ""
    Write-Host "Option 1: Copy the SQL content and execute in a database tool" -ForegroundColor Yellow
    Write-Host "  - Open pgAdmin, DBeaver, or similar" -ForegroundColor Gray
    Write-Host "  - Connect to: localhost:5432" -ForegroundColor Gray
    Write-Host "  - Database: co_ownership_marketplace" -ForegroundColor Gray
    Write-Host "  - User: postgres, Password: postgres" -ForegroundColor Gray
    Write-Host "  - Copy and execute the SQL from: $sqlFile" -ForegroundColor Gray
    Write-Host ""
    Write-Host "Option 2: Use PowerShell to read and display the SQL" -ForegroundColor Yellow
    Write-Host "  Run: Get-Content $sqlFile | clip" -ForegroundColor Gray
    Write-Host "  Then paste into your database tool" -ForegroundColor Gray
    Write-Host ""
    Write-Host "Option 3: Install PostgreSQL client tools" -ForegroundColor Yellow
    Write-Host "  Download from: https://www.postgresql.org/download/windows/" -ForegroundColor Gray
    Write-Host "  Then run: psql -h localhost -U postgres -d co_ownership_marketplace -f $sqlFile" -ForegroundColor Gray
    Write-Host ""
    
    # Show first few lines of SQL
    Write-Host "SQL Script Preview:" -ForegroundColor Cyan
    Write-Host "-------------------" -ForegroundColor Gray
    Get-Content $sqlFile | Select-Object -First 20 | ForEach-Object { Write-Host $_ -ForegroundColor DarkGray }
    Write-Host "..." -ForegroundColor DarkGray
    Write-Host ""
    
    # Offer to copy to clipboard
    Write-Host "Would you like to copy the SQL to clipboard? (Y/N)" -ForegroundColor Yellow
    $response = Read-Host
    
    if ($response -eq "Y" -or $response -eq "y") {
        Get-Content $sqlFile | Set-Clipboard
        Write-Host "SQL copied to clipboard! Paste it into your database tool." -ForegroundColor Green
    }
}
else {
    Write-Host "SQL script not found: $sqlFile" -ForegroundColor Red
}
