# Solana CLI Installation Script for Windows
# This script downloads and installs Solana CLI

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Solana CLI Installation" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Check if running as Administrator
$isAdmin = ([Security.Principal.WindowsPrincipal] [Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)

if (-not $isAdmin) {
    Write-Host "Note: Running without administrator privileges" -ForegroundColor Yellow
    Write-Host "Installation will proceed to user directory" -ForegroundColor Yellow
    Write-Host ""
}

# Create temp directory
$tempDir = "$env:TEMP\solana-install"
if (-not (Test-Path $tempDir)) {
    New-Item -ItemType Directory -Path $tempDir -Force | Out-Null
}

Write-Host "Downloading Solana CLI installer..." -ForegroundColor Yellow

# Download URL for latest stable version
$installerUrl = "https://release.solana.com/v1.18.0/solana-install-init-x86_64-pc-windows-msvc.exe"
$installerPath = "$tempDir\solana-install-init.exe"

try {
    # Download installer
    Invoke-WebRequest -Uri $installerUrl -OutFile $installerPath -UseBasicParsing
    Write-Host "OK Downloaded installer" -ForegroundColor Green
    
    Write-Host ""
    Write-Host "Installing Solana CLI v1.18.0..." -ForegroundColor Yellow
    Write-Host "This may take a few minutes..." -ForegroundColor Gray
    Write-Host ""
    
    # Run installer
    Start-Process -FilePath $installerPath -ArgumentList "v1.18.0" -Wait -NoNewWindow
    
    Write-Host ""
    Write-Host "OK Solana CLI installed successfully!" -ForegroundColor Green
    Write-Host ""
    
    # Add to PATH for current session
    $solanaPath = "$env:USERPROFILE\.local\share\solana\install\active_release\bin"
    if (Test-Path $solanaPath) {
        $env:PATH = "$solanaPath;$env:PATH"
        Write-Host "Added Solana to PATH for current session" -ForegroundColor Green
    }
    
    Write-Host ""
    Write-Host "========================================" -ForegroundColor Cyan
    Write-Host "Verifying Installation" -ForegroundColor Cyan
    Write-Host "========================================" -ForegroundColor Cyan
    Write-Host ""
    
    # Verify installation
    $solanaExe = "$solanaPath\solana.exe"
    if (Test-Path $solanaExe) {
        & $solanaExe --version
        Write-Host ""
        Write-Host "OK Solana CLI is ready!" -ForegroundColor Green
        
        # Configure for devnet
        Write-Host ""
        Write-Host "Configuring for Solana devnet..." -ForegroundColor Yellow
        & $solanaExe config set --url devnet
        
        Write-Host ""
        Write-Host "OK Configuration complete!" -ForegroundColor Green
        
    } else {
        Write-Host "Warning: Solana executable not found at expected location" -ForegroundColor Yellow
        Write-Host "You may need to restart your terminal" -ForegroundColor Yellow
    }
    
    Write-Host ""
    Write-Host "========================================" -ForegroundColor Cyan
    Write-Host "Installation Complete!" -ForegroundColor Cyan
    Write-Host "========================================" -ForegroundColor Cyan
    Write-Host ""
    Write-Host "Next steps:" -ForegroundColor Yellow
    Write-Host "1. Close and reopen your terminal (or restart VS Code)" -ForegroundColor White
    Write-Host "2. Verify: solana --version" -ForegroundColor White
    Write-Host "3. Run tests: .\test-devnet-simple.ps1" -ForegroundColor White
    Write-Host ""
    
} catch {
    Write-Host ""
    Write-Host "X Installation failed: $($_.Exception.Message)" -ForegroundColor Red
    Write-Host ""
    Write-Host "Manual installation:" -ForegroundColor Yellow
    Write-Host "1. Download from: https://github.com/solana-labs/solana/releases" -ForegroundColor White
    Write-Host "2. Or visit: https://docs.solana.com/cli/install-solana-cli-tools" -ForegroundColor White
    Write-Host ""
}

# Cleanup
if (Test-Path $tempDir) {
    Remove-Item -Path $tempDir -Recurse -Force -ErrorAction SilentlyContinue
}
