# Co-Ownership Marketplace Platform Startup Script
# This script helps you start the backend and frontend services

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Co-Ownership Marketplace Platform" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Check prerequisites
Write-Host "Checking prerequisites..." -ForegroundColor Yellow

# Check Rust
try {
    $rustVersion = cargo --version
    Write-Host "✓ Rust installed: $rustVersion" -ForegroundColor Green
} catch {
    Write-Host "✗ Rust not found. Please install from https://rustup.rs/" -ForegroundColor Red
    exit 1
}

# Check Node.js
try {
    $nodeVersion = node --version
    Write-Host "✓ Node.js installed: $nodeVersion" -ForegroundColor Green
} catch {
    Write-Host "✗ Node.js not found. Please install from https://nodejs.org/" -ForegroundColor Red
    exit 1
}

# Check PostgreSQL
try {
    $pgVersion = psql --version
    Write-Host "✓ PostgreSQL installed: $pgVersion" -ForegroundColor Green
} catch {
    Write-Host "⚠ PostgreSQL not found. You'll need to install it manually." -ForegroundColor Yellow
    Write-Host "  Download from: https://www.postgresql.org/download/windows/" -ForegroundColor Yellow
}

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Starting Platform Services" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Create .env file if it doesn't exist
if (-not (Test-Path ".env")) {
    Write-Host "Creating .env file from template..." -ForegroundColor Yellow
    Copy-Item ".env.example" ".env"
    Write-Host "✓ .env file created. Please update with your configuration." -ForegroundColor Green
}

# Create frontend .env.local if it doesn't exist
if (-not (Test-Path "frontend\.env.local")) {
    Write-Host "Creating frontend .env.local file..." -ForegroundColor Yellow
    @"
NEXT_PUBLIC_API_URL=http://localhost:8080
NEXT_PUBLIC_SOLANA_NETWORK=devnet
NEXT_PUBLIC_SOLANA_RPC_URL=https://api.devnet.solana.com
"@ | Out-File -FilePath "frontend\.env.local" -Encoding UTF8
    Write-Host "✓ frontend/.env.local created" -ForegroundColor Green
}

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Service Startup Options" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""
Write-Host "1. Start Backend Only" -ForegroundColor White
Write-Host "2. Start Frontend Only" -ForegroundColor White
Write-Host "3. Start Both (Recommended)" -ForegroundColor White
Write-Host "4. Setup Database" -ForegroundColor White
Write-Host "5. Exit" -ForegroundColor White
Write-Host ""

$choice = Read-Host "Enter your choice (1-5)"

switch ($choice) {
    "1" {
        Write-Host ""
        Write-Host "Starting Backend API..." -ForegroundColor Yellow
        Write-Host "Backend will be available at: http://localhost:8080" -ForegroundColor Cyan
        Write-Host "Press Ctrl+C to stop" -ForegroundColor Yellow
        Write-Host ""
        Set-Location backend
        cargo run --release
    }
    "2" {
        Write-Host ""
        Write-Host "Starting Frontend..." -ForegroundColor Yellow
        
        # Check if node_modules exists
        if (-not (Test-Path "frontend\node_modules")) {
            Write-Host "Installing frontend dependencies (this may take a few minutes)..." -ForegroundColor Yellow
            Set-Location frontend
            npm install
            Set-Location ..
        }
        
        Write-Host "Frontend will be available at: http://localhost:3000" -ForegroundColor Cyan
        Write-Host "Press Ctrl+C to stop" -ForegroundColor Yellow
        Write-Host ""
        Set-Location frontend
        npm run dev
    }
    "3" {
        Write-Host ""
        Write-Host "Starting Both Services..." -ForegroundColor Yellow
        Write-Host ""
        Write-Host "Backend: http://localhost:8080" -ForegroundColor Cyan
        Write-Host "Frontend: http://localhost:3000" -ForegroundColor Cyan
        Write-Host ""
        Write-Host "Opening two new terminal windows..." -ForegroundColor Yellow
        
        # Start backend in new window
        Start-Process powershell -ArgumentList "-NoExit", "-Command", "cd '$PWD\backend'; Write-Host 'Starting Backend API...' -ForegroundColor Yellow; cargo run --release"
        
        # Wait a bit for backend to start
        Start-Sleep -Seconds 2
        
        # Check if node_modules exists
        if (-not (Test-Path "frontend\node_modules")) {
            Write-Host "Installing frontend dependencies first..." -ForegroundColor Yellow
            Set-Location frontend
            npm install
            Set-Location ..
        }
        
        # Start frontend in new window
        Start-Process powershell -ArgumentList "-NoExit", "-Command", "cd '$PWD\frontend'; Write-Host 'Starting Frontend...' -ForegroundColor Yellow; npm run dev"
        
        Write-Host ""
        Write-Host "✓ Services started in separate windows" -ForegroundColor Green
        Write-Host ""
        Write-Host "To stop services: Close the terminal windows or press Ctrl+C in each" -ForegroundColor Yellow
        Write-Host ""
        Write-Host "Press any key to exit this script..."
        $null = $Host.UI.RawUI.ReadKey("NoEcho,IncludeKeyDown")
    }
    "4" {
        Write-Host ""
        Write-Host "Setting up database..." -ForegroundColor Yellow
        Write-Host ""
        
        # Check if sqlx-cli is installed
        try {
            $sqlxVersion = sqlx --version
            Write-Host "✓ sqlx-cli installed: $sqlxVersion" -ForegroundColor Green
        } catch {
            Write-Host "Installing sqlx-cli..." -ForegroundColor Yellow
            cargo install sqlx-cli --no-default-features --features postgres
        }
        
        Set-Location backend
        
        Write-Host "Creating database..." -ForegroundColor Yellow
        sqlx database create
        
        Write-Host "Running migrations..." -ForegroundColor Yellow
        sqlx migrate run
        
        Write-Host ""
        Write-Host "✓ Database setup complete!" -ForegroundColor Green
        Write-Host ""
        Write-Host "Press any key to continue..."
        $null = $Host.UI.RawUI.ReadKey("NoEcho,IncludeKeyDown")
        
        Set-Location ..
        & $PSCommandPath
    }
    "5" {
        Write-Host "Exiting..." -ForegroundColor Yellow
        exit 0
    }
    default {
        Write-Host "Invalid choice. Exiting..." -ForegroundColor Red
        exit 1
    }
}
