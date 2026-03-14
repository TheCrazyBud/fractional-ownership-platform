# Direct Database Seeding Script using .NET PostgreSQL driver
$ErrorActionPreference = "Stop"

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "DATABASE SEEDING - DIRECT CONNECTION" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Connection string
$connectionString = "Host=localhost;Port=5432;Database=co_ownership_marketplace;Username=postgres;Password=postgres"

Write-Host "Reading seed script..." -ForegroundColor Yellow
$seedScript = Get-Content -Path "scripts/seed_test_data.sql" -Raw

Write-Host "Connecting to database..." -ForegroundColor Yellow

try {
    # Load Npgsql assembly if available
    Add-Type -Path "C:\Program Files\PostgreSQL\*\Npgsql.dll" -ErrorAction SilentlyContinue
    
    # Try using System.Data.Odbc as fallback
    $connection = New-Object System.Data.Odbc.OdbcConnection
    $connection.ConnectionString = "Driver={PostgreSQL Unicode};Server=localhost;Port=5432;Database=co_ownership_marketplace;Uid=postgres;Pwd=postgres;"
    $connection.Open()
    
    Write-Host "Connected successfully!" -ForegroundColor Green
    
    $command = $connection.CreateCommand()
    $command.CommandText = $seedScript
    $command.CommandTimeout = 300
    
    Write-Host "Executing seed script..." -ForegroundColor Yellow
    $result = $command.ExecuteNonQuery()
    
    Write-Host ""
    Write-Host "Database seeded successfully!" -ForegroundColor Green
    Write-Host "Rows affected: $result" -ForegroundColor Gray
    
    $connection.Close()
    exit 0
}
catch {
    Write-Host ""
    Write-Host "Failed to seed database using .NET connection" -ForegroundColor Red
    Write-Host "Error: $($_.Exception.Message)" -ForegroundColor Red
    Write-Host ""
    Write-Host "Alternative: Use the backend API to create test data" -ForegroundColor Yellow
    exit 1
}
