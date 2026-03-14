# Solana Programs Testing Script
# Tests all Solana programs in the project

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Solana Programs Testing Suite" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Check if Solana CLI is installed
if (-not (Get-Command "solana" -ErrorAction SilentlyContinue)) {
    Write-Host "✗ Solana CLI is not installed" -ForegroundColor Red
    Write-Host "Please run .\scripts\setup-solana-tools.ps1 first" -ForegroundColor Yellow
    exit 1
}

# Check if Anchor CLI is installed
if (-not (Get-Command "anchor" -ErrorAction SilentlyContinue)) {
    Write-Host "✗ Anchor CLI is not installed" -ForegroundColor Red
    Write-Host "Please run .\scripts\setup-solana-tools.ps1 first" -ForegroundColor Yellow
    exit 1
}

# Display current configuration
Write-Host "Current Solana Configuration:" -ForegroundColor Green
solana config get
Write-Host ""

# Check balance
Write-Host "Checking SOL balance..." -ForegroundColor Green
$balance = solana balance
Write-Host "Balance: $balance" -ForegroundColor Cyan

if ($balance -match "^0") {
    Write-Host "Low balance detected. Requesting airdrop..." -ForegroundColor Yellow
    solana airdrop 2
    Start-Sleep -Seconds 2
    $balance = solana balance
    Write-Host "New balance: $balance" -ForegroundColor Cyan
}

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Building All Programs" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Build all programs
Write-Host "Running: anchor build" -ForegroundColor Yellow
$buildResult = anchor build 2>&1
if ($LASTEXITCODE -eq 0) {
    Write-Host "✓ All programs built successfully" -ForegroundColor Green
} else {
    Write-Host "✗ Build failed" -ForegroundColor Red
    Write-Host $buildResult
    exit 1
}

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Running Tests" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Run all tests
Write-Host "Running: anchor test" -ForegroundColor Yellow
$testResult = anchor test 2>&1
if ($LASTEXITCODE -eq 0) {
    Write-Host "✓ All tests passed" -ForegroundColor Green
} else {
    Write-Host "✗ Some tests failed" -ForegroundColor Red
    Write-Host $testResult
}

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Individual Program Tests" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

$programs = @(
    "ownership-token",
    "escrow",
    "governance",
    "multisig"
)

foreach ($program in $programs) {
    Write-Host "Testing: $program" -ForegroundColor Yellow
    Write-Host "----------------------------------------" -ForegroundColor Gray
    
    if (Test-Path "programs\$program") {
        Push-Location "programs\$program"
        
        # Run cargo test
        Write-Host "Running cargo test..." -ForegroundColor Cyan
        cargo test --lib 2>&1 | Out-String | Write-Host
        
        if ($LASTEXITCODE -eq 0) {
            Write-Host "✓ $program tests passed" -ForegroundColor Green
        } else {
            Write-Host "✗ $program tests failed" -ForegroundColor Red
        }
        
        Pop-Location
    } else {
        Write-Host "✗ Program directory not found: programs\$program" -ForegroundColor Red
    }
    
    Write-Host ""
}

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Program Information" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Display program IDs
if (Test-Path "target\deploy") {
    Write-Host "Deployed Program IDs:" -ForegroundColor Green
    Get-ChildItem "target\deploy\*.json" | ForEach-Object {
        $programName = $_.BaseName -replace "-", "_"
        $content = Get-Content $_.FullName | ConvertFrom-Json
        Write-Host "  $programName : $content" -ForegroundColor Cyan
    }
} else {
    Write-Host "No deployed programs found in target\deploy" -ForegroundColor Yellow
}

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Testing Complete" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""
Write-Host "Summary:" -ForegroundColor Green
Write-Host "- Build: " -NoNewline
if ($buildResult -match "error") {
    Write-Host "FAILED" -ForegroundColor Red
} else {
    Write-Host "PASSED" -ForegroundColor Green
}
Write-Host "- Tests: " -NoNewline
if ($testResult -match "test result: ok") {
    Write-Host "PASSED" -ForegroundColor Green
} else {
    Write-Host "CHECK OUTPUT" -ForegroundColor Yellow
}

Write-Host ""
Write-Host "For more detailed testing, you can:" -ForegroundColor Cyan
Write-Host "1. Deploy to devnet: anchor deploy --provider.cluster devnet" -ForegroundColor White
Write-Host "2. Run specific program tests: cd programs\<program> && cargo test" -ForegroundColor White
Write-Host "3. Run integration tests: anchor test --skip-local-validator" -ForegroundColor White
