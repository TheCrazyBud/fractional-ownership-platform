# Start Backend and Frontend (Without Docker)
# Note: You need to have PostgreSQL installed and running separately

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Starting Backend and Frontend" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

Write-Host "Prerequisites Check:" -ForegroundColor Yellow
Write-Host "  Make sure PostgreSQL is installed and running" -ForegroundColor White
Write-Host "  Database: co_ownership_marketplace" -ForegroundColor White
Write-Host "  User: postgres" -ForegroundColor White
Write-Host ""

$continue = Read-Host "Is PostgreSQL running? (y/n)"
if ($continue -ne "y") {
    Write-Host "Please start PostgreSQL first, then run this script again." -ForegroundColor Yellow
    exit 0
}

Write-Host ""

# Check if .env exists
if (-not (Test-Path ".env")) {
    Write-Host "Creating .env file..." -ForegroundColor Yellow
    Copy-Item ".env.example" ".env" -ErrorAction SilentlyContinue
    Write-Host "Created .env file. Using default configuration." -ForegroundColor Green
}

# Check if frontend .env.local exists
if (-not (Test-Path "frontend\.env.local")) {
    Write-Host "Creating frontend .env.local..." -ForegroundColor Yellow
    @"
NEXT_PUBLIC_API_URL=http://localhost:8080/api
NEXT_PUBLIC_SOLANA_NETWORK=devnet
NEXT_PUBLIC_SOLANA_RPC_URL=https://api.devnet.solana.com
"@ | Out-File -FilePath "frontend\.env.local" -Encoding UTF8
    Write-Host "Created frontend/.env.local" -ForegroundColor Green
}

Write-Host ""

# Start Backend
Write-Host "[1/2] Starting Backend API..." -ForegroundColor Yellow
Write-Host "Backend will be available at: http://localhost:8080" -ForegroundColor Cyan
Write-Host ""

Start-Process powershell -ArgumentList "-NoExit", "-Command", @"
`$Host.UI.RawUI.WindowTitle = 'Backend API Server'
Write-Host '========================================' -ForegroundColor Cyan
Write-Host 'Backend API Server' -ForegroundColor Cyan
Write-Host '========================================' -ForegroundColor Cyan
Write-Host ''
Write-Host 'Starting backend...' -ForegroundColor Yellow
Write-Host 'API URL: http://localhost:8080' -ForegroundColor Green
Write-Host 'Health: http://localhost:8080/health' -ForegroundColor Green
Write-Host ''
cd '$PWD\backend'
cargo run --release
"@

Write-Host "Backend starting in new window..." -ForegroundColor Green
Write-Host "Waiting for backend to initialize..." -ForegroundColor Yellow
Start-Sleep -Seconds 15

Write-Host ""

# Start Frontend
Write-Host "[2/2] Starting Frontend..." -ForegroundColor Yellow
Write-Host "Frontend will be available at: http://localhost:3000" -ForegroundColor Cyan
Write-Host ""

# Check if node_modules exists
if (-not (Test-Path "frontend\node_modules")) {
    Write-Host "Installing frontend dependencies (this may take a few minutes)..." -ForegroundColor Yellow
    Set-Location frontend
    npm install
    Set-Location ..
    Write-Host "Dependencies installed" -ForegroundColor Green
}

Start-Process powershell -ArgumentList "-NoExit", "-Command", @"
`$Host.UI.RawUI.WindowTitle = 'Frontend Application'
Write-Host '========================================' -ForegroundColor Cyan
Write-Host 'Frontend Application' -ForegroundColor Cyan
Write-Host '========================================' -ForegroundColor Cyan
Write-Host ''
Write-Host 'Starting frontend...' -ForegroundColor Yellow
Write-Host 'App URL: http://localhost:3000' -ForegroundColor Green
Write-Host ''
cd '$PWD\frontend'
npm run dev
"@

Write-Host "Frontend starting in new window..." -ForegroundColor Green
Write-Host ""

# Summary
Write-Host "========================================" -ForegroundColor Green
Write-Host "Services Started!" -ForegroundColor Green
Write-Host "========================================" -ForegroundColor Green
Write-Host ""
Write-Host "URLs:" -ForegroundColor White
Write-Host "  Backend API: http://localhost:8080" -ForegroundColor Cyan
Write-Host "  Frontend:    http://localhost:3000" -ForegroundColor Cyan
Write-Host ""
Write-Host "Wait 30-60 seconds for services to fully start." -ForegroundColor Yellow
Write-Host ""
Write-Host "To check status:" -ForegroundColor White
Write-Host "  Backend:  curl http://localhost:8080/health" -ForegroundColor Gray
Write-Host "  Frontend: Open http://localhost:3000 in browser" -ForegroundColor Gray
Write-Host ""
Write-Host "To stop: Close the terminal windows or press Ctrl+C in each" -ForegroundColor Yellow
Write-Host ""
