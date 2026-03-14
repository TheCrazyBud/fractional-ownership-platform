# Prerequisites Check Script
# Verifies all required tools are installed before starting DevOps implementation

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "DevOps Prerequisites Check" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

$allGood = $true

# Check Terraform
Write-Host "Checking Terraform..." -ForegroundColor Yellow
try {
    $tfVersion = terraform version 2>&1
    if ($tfVersion -match "Terraform v(\d+\.\d+\.\d+)") {
        Write-Host "✓ Terraform installed: $($Matches[1])" -ForegroundColor Green
    } else {
        throw "Terraform not found"
    }
} catch {
    Write-Host "✗ Terraform not installed" -ForegroundColor Red
    Write-Host "  Install: choco install terraform" -ForegroundColor Yellow
    Write-Host "  Or download from: https://www.terraform.io/downloads" -ForegroundColor Yellow
    $allGood = $false
}

# Check AWS CLI
Write-Host "`nChecking AWS CLI..." -ForegroundColor Yellow
try {
    $awsVersion = aws --version 2>&1
    if ($awsVersion -match "aws-cli/(\d+\.\d+\.\d+)") {
        Write-Host "✓ AWS CLI installed: $($Matches[1])" -ForegroundColor Green
    } else {
        Write-Host "✓ AWS CLI installed: $awsVersion" -ForegroundColor Green
    }
} catch {
    Write-Host "✗ AWS CLI not installed" -ForegroundColor Red
    Write-Host "  Install: choco install awscli" -ForegroundColor Yellow
    Write-Host "  Or download from: https://aws.amazon.com/cli/" -ForegroundColor Yellow
    $allGood = $false
}

# Check AWS credentials
Write-Host "`nChecking AWS credentials..." -ForegroundColor Yellow
try {
    $identity = aws sts get-caller-identity 2>&1 | ConvertFrom-Json
    Write-Host "✓ AWS credentials configured" -ForegroundColor Green
    Write-Host "  Account: $($identity.Account)" -ForegroundColor Gray
    Write-Host "  User: $($identity.Arn)" -ForegroundColor Gray
} catch {
    Write-Host "✗ AWS credentials not configured" -ForegroundColor Red
    Write-Host "  Run: aws configure" -ForegroundColor Yellow
    $allGood = $false
}

# Check Docker
Write-Host "`nChecking Docker..." -ForegroundColor Yellow
try {
    $dockerVersion = docker --version 2>&1
    if ($dockerVersion -match "Docker version (\d+\.\d+\.\d+)") {
        Write-Host "✓ Docker installed: $($Matches[1])" -ForegroundColor Green
    } else {
        Write-Host "✓ Docker installed: $dockerVersion" -ForegroundColor Green
    }
    
    # Check if Docker is running
    $dockerInfo = docker info 2>&1
    if ($LASTEXITCODE -eq 0) {
        Write-Host "✓ Docker daemon is running" -ForegroundColor Green
    } else {
        Write-Host "✗ Docker daemon is not running" -ForegroundColor Red
        Write-Host "  Start Docker Desktop" -ForegroundColor Yellow
        $allGood = $false
    }
} catch {
    Write-Host "✗ Docker not installed" -ForegroundColor Red
    Write-Host "  Install: choco install docker-desktop" -ForegroundColor Yellow
    Write-Host "  Or download from: https://www.docker.com/products/docker-desktop" -ForegroundColor Yellow
    $allGood = $false
}

# Check Git
Write-Host "`nChecking Git..." -ForegroundColor Yellow
try {
    $gitVersion = git --version 2>&1
    if ($gitVersion -match "git version (\d+\.\d+\.\d+)") {
        Write-Host "✓ Git installed: $($Matches[1])" -ForegroundColor Green
    } else {
        Write-Host "✓ Git installed: $gitVersion" -ForegroundColor Green
    }
} catch {
    Write-Host "✗ Git not installed" -ForegroundColor Red
    Write-Host "  Install: choco install git" -ForegroundColor Yellow
    $allGood = $false
}

# Check PowerShell version
Write-Host "`nChecking PowerShell..." -ForegroundColor Yellow
$psVersion = $PSVersionTable.PSVersion
if ($psVersion.Major -ge 5) {
    Write-Host "✓ PowerShell $($psVersion.Major).$($psVersion.Minor) installed" -ForegroundColor Green
} else {
    Write-Host "✗ PowerShell version too old: $($psVersion.Major).$($psVersion.Minor)" -ForegroundColor Red
    Write-Host "  Upgrade to PowerShell 5.0 or later" -ForegroundColor Yellow
    $allGood = $false
}

# Summary
Write-Host "`n========================================" -ForegroundColor Cyan
if ($allGood) {
    Write-Host "All Prerequisites Met! ✓" -ForegroundColor Green
    Write-Host "========================================" -ForegroundColor Cyan
    Write-Host ""
    Write-Host "You're ready to start the DevOps implementation!" -ForegroundColor Green
    Write-Host ""
    Write-Host "Next steps:" -ForegroundColor Yellow
    Write-Host "  1. Run: .\scripts\setup-aws-backend.ps1" -ForegroundColor White
    Write-Host "  2. Configure Terraform variables" -ForegroundColor White
    Write-Host "  3. Deploy infrastructure" -ForegroundColor White
} else {
    Write-Host "Prerequisites Missing ✗" -ForegroundColor Red
    Write-Host "========================================" -ForegroundColor Cyan
    Write-Host ""
    Write-Host "Please install the missing tools and try again." -ForegroundColor Yellow
}
Write-Host ""
