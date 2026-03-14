# Demo Data Seeder Runner
# This script seeds the platform with demo users, assets, and transactions

Write-Host ""
Write-Host "═══════════════════════════════════════════════════════════" -ForegroundColor Cyan
Write-Host "  CO-OWNERSHIP MARKETPLACE - DEMO DATA SEEDER" -ForegroundColor Cyan
Write-Host "═══════════════════════════════════════════════════════════" -ForegroundColor Cyan
Write-Host ""

# Check if backend is running
Write-Host "🔍 Checking if backend is running..." -ForegroundColor Yellow
try {
    $response = Invoke-WebRequest -Uri "http://localhost:8081/health" -UseBasicParsing -TimeoutSec 5
    if ($response.StatusCode -eq 200) {
        Write-Host "✅ Backend is running on port 8081" -ForegroundColor Green
    }
} catch {
    Write-Host "❌ Backend is not running!" -ForegroundColor Red
    Write-Host "   Please start the backend first:" -ForegroundColor Yellow
    Write-Host "   cd backend && cargo run --release" -ForegroundColor White
    Write-Host ""
    exit 1
}

Write-Host ""
Write-Host "🚀 Starting demo data seeder..." -ForegroundColor Yellow
Write-Host ""

# Run the seeder
Set-Location scripts
cargo run --bin seed_demo_data --release

Write-Host ""
Write-Host "═══════════════════════════════════════════════════════════" -ForegroundColor Cyan
Write-Host "  DEMO DATA SEEDING COMPLETE!" -ForegroundColor Green
Write-Host "═══════════════════════════════════════════════════════════" -ForegroundColor Cyan
Write-Host ""
Write-Host "📊 Next Steps:" -ForegroundColor Yellow
Write-Host "  1. Open the frontend: http://localhost:3000" -ForegroundColor White
Write-Host "  2. View the transaction log: demo_transactions.json" -ForegroundColor White
Write-Host "  3. Check the database for seeded data" -ForegroundColor White
Write-Host ""
