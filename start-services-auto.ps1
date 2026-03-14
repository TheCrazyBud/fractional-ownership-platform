# Auto Start Backend and Frontend
# Automatically starts both services without prompts

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Co-Ownership Marketplace - Auto Start" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Create .env if needed
if (-not (Test-Path ".env")) {
    Write-Host "Creating .env file..." -ForegroundColor Yellow
    if (Test-Path ".env.example") {
        Copy-Item ".env.example" ".env"
    }
}

# Create frontend .env.local if needed
if (-not (Test-Path "frontend\.env.local")) {
    Write-Host "Creating frontend .env.local..." -ForegroundColor Yellow
    @"
NEXT_PUBLIC_API_URL=http://localhost:8080
NEXT_PUBLIC_SOLANA_NETWORK=devnet
NEXT_PUBLIC_SOLANA_RPC_URL=https://api.devnet.solana.com
"@ | Out-File -FilePath "frontend\.env.local" -Encoding UTF8
}

Write-Host ""

# Start Backend
Write-Host "[1/2] Starting Backend API..." -ForegroundColor Yellow
Write-Host "  URL: http://localhost:8080" -ForegroundColor Cyan

$backendScript = @"
Write-Host '========================================'  -ForegroundColor Cyan
Write-Host 'Backend API Server' -ForegroundColor Cyan
Write-Host '========================================'  -ForegroundColor Cyan
Write-Host ''
Write-Host 'URL: http://localhost:8080' -ForegroundColor Green
Write-Host 'Health: http://localhost:8080/health' -ForegroundColor Green
Write-Host ''
Write-Host 'Starting...' -ForegroundColor Yellow
Write-Host ''
Set-Location '$PWD\backend'
cargo run --release
"@

Start-Process powershell -ArgumentList "-NoExit", "-Command", $backendScript

Write-Host "  Backend starting in new window" -ForegroundColor Green
Write-Host ""

# Wait a bit
Start-Sleep -Seconds 5

# Start Frontend
Write-Host "[2/2] Starting Frontend..." -ForegroundColor Yellow
Write-Host "  URL: http://localhost:3000" -ForegroundColor Cyan

# Check if node_modules exists
if (-not (Test-Path "frontend\node_modules")) {
    Write-Host "  Installing dependencies (first time)..." -ForegroundColor Yellow
    Set-Location frontend
    npm install | Out-Null
    Set-Location ..
}

$frontendScript = @"
Write-Host '========================================'  -ForegroundColor Cyan
Write-Host 'Frontend Application' -ForegroundColor Cyan
Write-Host '========================================'  -ForegroundColor Cyan
Write-Host ''
Write-Host 'URL: http://localhost:3000' -ForegroundColor Green
Write-Host ''
Write-Host 'Starting...' -ForegroundColor Yellow
Write-Host ''
Set-Location '$PWD\frontend'
npm run dev
"@

Start-Process powershell -ArgumentList "-NoExit", "-Command", $frontendScript

Write-Host "  Frontend starting in new window" -ForegroundColor Green
Write-Host ""

# Summary
Write-Host "========================================" -ForegroundColor Green
Write-Host "Services Started!" -ForegroundColor Green
Write-Host "========================================" -ForegroundColor Green
Write-Host ""
Write-Host "Backend:  http://localhost:8080" -ForegroundColor Cyan
Write-Host "Frontend: http://localhost:3000" -ForegroundColor Cyan
Write-Host ""
Write-Host "Wait 30-60 seconds for full startup" -ForegroundColor Yellow
Write-Host ""
Write-Host "Note: Make sure PostgreSQL is running!" -ForegroundColor Yellow
Write-Host "Database: co_ownership_marketplace" -ForegroundColor Gray
Write-Host ""
