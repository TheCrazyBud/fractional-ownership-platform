# Comprehensive Solana Programs Testing Script
# Provides detailed testing and validation of all Solana programs

param(
    [switch]$SkipBuild,
    [switch]$Verbose,
    [switch]$DeployDevnet,
    [string]$Program = ""
)

$ErrorActionPreference = "Continue"

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Comprehensive Solana Testing Suite" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Initialize results tracking
$results = @{
    Build = @{}
    Tests = @{}
    Deploy = @{}
}

# Function to run command and capture output
function Invoke-TestCommand {
    param(
        [string]$Command,
        [string]$Description,
        [string]$WorkingDir = "."
    )
    
    Write-Host "Running: $Description" -ForegroundColor Yellow
    Write-Host "Command: $Command" -ForegroundColor Gray
    
    $output = ""
    $success = $false
    
    try {
        Push-Location $WorkingDir
        $output = Invoke-Expression $Command 2>&1 | Out-String
        $success = $LASTEXITCODE -eq 0
        Pop-Location
    }
    catch {
        $output = $_.Exception.Message
        $success = $false
        Pop-Location
    }
    
    if ($Verbose) {
        Write-Host $output
    }
    
    if ($success) {
        Write-Host "✓ $Description - PASSED" -ForegroundColor Green
    }
    else {
        Write-Host "✗ $Description - FAILED" -ForegroundColor Red
        if (-not $Verbose) {
            Write-Host "Error output:" -ForegroundColor Red
            Write-Host $output -ForegroundColor Gray
        }
    }
    
    Write-Host ""
    
    return @{
        Success = $success
        Output = $output
    }
}

# Check prerequisites
Write-Host "Checking prerequisites..." -ForegroundColor Green
Write-Host ""

$prereqs = @{
    "Rust" = "rustc --version"
    "Cargo" = "cargo --version"
    "Solana CLI" = "solana --version"
    "Anchor CLI" = "anchor --version"
}

$allPrereqsMet = $true
foreach ($prereq in $prereqs.GetEnumerator()) {
    try {
        $version = Invoke-Expression $prereq.Value 2>&1
        Write-Host "✓ $($prereq.Key): $version" -ForegroundColor Green
    }
    catch {
        Write-Host "✗ $($prereq.Key): Not found" -ForegroundColor Red
        $allPrereqsMet = $false
    }
}

if (-not $allPrereqsMet) {
    Write-Host ""
    Write-Host "Missing prerequisites. Please run .\scripts\setup-solana-tools.ps1" -ForegroundColor Red
    exit 1
}

Write-Host ""

# Display Solana configuration
Write-Host "Solana Configuration:" -ForegroundColor Green
solana config get
Write-Host ""

# Check and request SOL if needed
Write-Host "Checking SOL balance..." -ForegroundColor Green
$balance = solana balance 2>&1
Write-Host "Current balance: $balance" -ForegroundColor Cyan

if ($balance -match "^0" -or $balance -match "error") {
    Write-Host "Requesting airdrop..." -ForegroundColor Yellow
    solana airdrop 2 2>&1 | Out-Null
    Start-Sleep -Seconds 3
    $balance = solana balance 2>&1
    Write-Host "New balance: $balance" -ForegroundColor Cyan
}

Write-Host ""

# Define programs to test
$programs = @(
    @{
        Name = "ownership-token"
        Path = "programs\ownership-token"
        Description = "Fractional Ownership Token Program"
    },
    @{
        Name = "escrow"
        Path = "programs\escrow"
        Description = "Escrow Program for Token Swaps"
    },
    @{
        Name = "governance"
        Path = "programs\governance"
        Description = "DAO Governance Program"
    },
    @{
        Name = "multisig"
        Path = "programs\multisig"
        Description = "Multi-Signature Wallet Program"
    }
)

# Filter programs if specific program requested
if ($Program) {
    $programs = $programs | Where-Object { $_.Name -eq $Program }
    if ($programs.Count -eq 0) {
        Write-Host "✗ Program '$Program' not found" -ForegroundColor Red
        exit 1
    }
}

# Build phase
if (-not $SkipBuild) {
    Write-Host "========================================" -ForegroundColor Cyan
    Write-Host "BUILD PHASE" -ForegroundColor Cyan
    Write-Host "========================================" -ForegroundColor Cyan
    Write-Host ""
    
    # Build all programs with Anchor
    $buildResult = Invoke-TestCommand -Command "anchor build" -Description "Building all programs with Anchor"
    $results.Build["All"] = $buildResult.Success
    
    # Build individual programs
    foreach ($prog in $programs) {
        Write-Host "Building: $($prog.Description)" -ForegroundColor Yellow
        Write-Host "----------------------------------------" -ForegroundColor Gray
        
        $buildResult = Invoke-TestCommand `
            -Command "cargo build-bpf" `
            -Description "Build $($prog.Name)" `
            -WorkingDir $prog.Path
        
        $results.Build[$prog.Name] = $buildResult.Success
    }
}
else {
    Write-Host "Skipping build phase (--SkipBuild specified)" -ForegroundColor Yellow
    Write-Host ""
}

# Test phase
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "TEST PHASE" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Run Anchor tests
$testResult = Invoke-TestCommand -Command "anchor test --skip-local-validator" -Description "Running Anchor integration tests"
$results.Tests["Anchor"] = $testResult.Success

# Run individual program tests
foreach ($prog in $programs) {
    Write-Host "Testing: $($prog.Description)" -ForegroundColor Yellow
    Write-Host "----------------------------------------" -ForegroundColor Gray
    
    # Unit tests
    $unitTestResult = Invoke-TestCommand `
        -Command "cargo test --lib" `
        -Description "Unit tests for $($prog.Name)" `
        -WorkingDir $prog.Path
    
    $results.Tests["$($prog.Name)-unit"] = $unitTestResult.Success
    
    # Integration tests
    $integrationTestResult = Invoke-TestCommand `
        -Command "cargo test --test '*'" `
        -Description "Integration tests for $($prog.Name)" `
        -WorkingDir $prog.Path
    
    $results.Tests["$($prog.Name)-integration"] = $integrationTestResult.Success
}

# Deploy phase (optional)
if ($DeployDevnet) {
    Write-Host "========================================" -ForegroundColor Cyan
    Write-Host "DEPLOY PHASE (DEVNET)" -ForegroundColor Cyan
    Write-Host "========================================" -ForegroundColor Cyan
    Write-Host ""
    
    # Ensure we're on devnet
    solana config set --url devnet 2>&1 | Out-Null
    
    $deployResult = Invoke-TestCommand `
        -Command "anchor deploy --provider.cluster devnet" `
        -Description "Deploying all programs to devnet"
    
    $results.Deploy["All"] = $deployResult.Success
    
    if ($deployResult.Success) {
        Write-Host "Deployed Program IDs:" -ForegroundColor Green
        
        foreach ($prog in $programs) {
            $keypairPath = "target\deploy\$($prog.Name.Replace('-', '_'))-keypair.json"
            if (Test-Path $keypairPath) {
                $programId = solana address -k $keypairPath 2>&1
                Write-Host "  $($prog.Name): $programId" -ForegroundColor Cyan
                
                # Verify deployment
                $accountInfo = solana account $programId 2>&1
                if ($accountInfo -match "Executable: true") {
                    Write-Host "    ✓ Verified on-chain" -ForegroundColor Green
                }
            }
        }
    }
}

# Program information
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "PROGRAM INFORMATION" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

foreach ($prog in $programs) {
    Write-Host "$($prog.Description)" -ForegroundColor Yellow
    Write-Host "----------------------------------------" -ForegroundColor Gray
    
    # Get program size
    $soPath = "target\deploy\$($prog.Name.Replace('-', '_')).so"
    if (Test-Path $soPath) {
        $size = (Get-Item $soPath).Length
        $sizeKB = [math]::Round($size / 1KB, 2)
        Write-Host "  Binary size: $sizeKB KB" -ForegroundColor Cyan
    }
    
    # Get program ID
    $keypairPath = "target\deploy\$($prog.Name.Replace('-', '_'))-keypair.json"
    if (Test-Path $keypairPath) {
        $programId = solana address -k $keypairPath 2>&1
        Write-Host "  Program ID: $programId" -ForegroundColor Cyan
    }
    
    # Count tests
    $testCount = 0
    Get-ChildItem "$($prog.Path)\tests" -Filter "*.rs" -ErrorAction SilentlyContinue | ForEach-Object {
        $content = Get-Content $_.FullName
        $testCount += ($content | Select-String "#\[test\]" | Measure-Object).Count
        $testCount += ($content | Select-String "#\[tokio::test\]" | Measure-Object).Count
    }
    Write-Host "  Test count: $testCount" -ForegroundColor Cyan
    
    Write-Host ""
}

# Generate summary report
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "TEST SUMMARY" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

$totalTests = 0
$passedTests = 0

Write-Host "Build Results:" -ForegroundColor Green
foreach ($result in $results.Build.GetEnumerator()) {
    $totalTests++
    $status = if ($result.Value) { "✓ PASS"; $passedTests++; "Green" } else { "✗ FAIL"; "Red" }
    Write-Host "  $($result.Key): " -NoNewline
    Write-Host $status -ForegroundColor $status.Split(';')[1]
}

Write-Host ""
Write-Host "Test Results:" -ForegroundColor Green
foreach ($result in $results.Tests.GetEnumerator()) {
    $totalTests++
    $status = if ($result.Value) { "✓ PASS"; $passedTests++; "Green" } else { "✗ FAIL"; "Red" }
    Write-Host "  $($result.Key): " -NoNewline
    Write-Host $status -ForegroundColor $status.Split(';')[1]
}

if ($DeployDevnet) {
    Write-Host ""
    Write-Host "Deploy Results:" -ForegroundColor Green
    foreach ($result in $results.Deploy.GetEnumerator()) {
        $totalTests++
        $status = if ($result.Value) { "✓ PASS"; $passedTests++; "Green" } else { "✗ FAIL"; "Red" }
        Write-Host "  $($result.Key): " -NoNewline
        Write-Host $status -ForegroundColor $status.Split(';')[1]
    }
}

Write-Host ""
Write-Host "Overall: $passedTests/$totalTests tests passed" -ForegroundColor $(if ($passedTests -eq $totalTests) { "Green" } else { "Yellow" })

$successRate = [math]::Round(($passedTests / $totalTests) * 100, 2)
Write-Host "Success Rate: $successRate%" -ForegroundColor $(if ($successRate -eq 100) { "Green" } elseif ($successRate -ge 80) { "Yellow" } else { "Red" })

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan

# Save results to file
$timestamp = Get-Date -Format "yyyyMMdd_HHmmss"
$reportPath = "test-results-solana-$timestamp.json"
$results | ConvertTo-Json -Depth 10 | Out-File $reportPath
Write-Host "Detailed results saved to: $reportPath" -ForegroundColor Cyan

Write-Host ""
Write-Host "Next steps:" -ForegroundColor Green
if ($passedTests -lt $totalTests) {
    Write-Host "- Review failed tests above" -ForegroundColor White
    Write-Host "- Run with -Verbose flag for detailed output" -ForegroundColor White
    Write-Host "- Check program logs: solana logs <PROGRAM_ID>" -ForegroundColor White
}
else {
    Write-Host "✓ All tests passed!" -ForegroundColor Green
    if (-not $DeployDevnet) {
        Write-Host "- Deploy to devnet: .\scripts\test-solana-comprehensive.ps1 -DeployDevnet" -ForegroundColor White
    }
    Write-Host "- View on explorer: https://explorer.solana.com/?cluster=devnet" -ForegroundColor White
}

Write-Host "========================================" -ForegroundColor Cyan

# Exit with appropriate code
exit $(if ($passedTests -eq $totalTests) { 0 } else { 1 })
