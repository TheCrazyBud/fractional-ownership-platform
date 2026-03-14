# Solana Development Tools Setup Script for Windows
# This script installs Solana CLI, Anchor Framework, and sets up the development environment

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Solana Development Tools Setup" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Check if running as Administrator
$isAdmin = ([Security.Principal.WindowsPrincipal] [Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
if (-not $isAdmin) {
    Write-Host "WARNING: Not running as Administrator. Some installations may fail." -ForegroundColor Yellow
    Write-Host "Consider running PowerShell as Administrator for best results." -ForegroundColor Yellow
    Write-Host ""
}

# Function to check if a command exists
function Test-Command {
    param($Command)
    try {
        if (Get-Command $Command -ErrorAction Stop) {
            return $true
        }
    }
    catch {
        return $false
    }
}

# Step 1: Check and Install Rust
Write-Host "Step 1: Checking Rust installation..." -ForegroundColor Green
if (Test-Command "rustc") {
    $rustVersion = rustc --version
    Write-Host "✓ Rust is already installed: $rustVersion" -ForegroundColor Green
} else {
    Write-Host "✗ Rust is not installed" -ForegroundColor Red
    Write-Host "Installing Rust..." -ForegroundColor Yellow
    
    # Download and run rustup-init
    $rustupUrl = "https://win.rustup.rs/x86_64"
    $rustupPath = "$env:TEMP\rustup-init.exe"
    
    Write-Host "Downloading rustup-init..." -ForegroundColor Yellow
    Invoke-WebRequest -Uri $rustupUrl -OutFile $rustupPath
    
    Write-Host "Running rustup-init (this may take a few minutes)..." -ForegroundColor Yellow
    Start-Process -FilePath $rustupPath -ArgumentList "-y" -Wait -NoNewWindow
    
    # Refresh environment variables
    $env:Path = [System.Environment]::GetEnvironmentVariable("Path","Machine") + ";" + [System.Environment]::GetEnvironmentVariable("Path","User")
    
    Write-Host "✓ Rust installed successfully" -ForegroundColor Green
}

Write-Host ""

# Step 2: Install Solana CLI
Write-Host "Step 2: Checking Solana CLI installation..." -ForegroundColor Green
if (Test-Command "solana") {
    $solanaVersion = solana --version
    Write-Host "✓ Solana CLI is already installed: $solanaVersion" -ForegroundColor Green
} else {
    Write-Host "✗ Solana CLI is not installed" -ForegroundColor Red
    Write-Host "Installing Solana CLI v1.18.4..." -ForegroundColor Yellow
    
    # Download Solana installer
    $solanaInstallerUrl = "https://release.solana.com/v1.18.4/solana-install-init-x86_64-pc-windows-msvc.exe"
    $solanaInstallerPath = "$env:TEMP\solana-install-init.exe"
    
    Write-Host "Downloading Solana installer..." -ForegroundColor Yellow
    Invoke-WebRequest -Uri $solanaInstallerUrl -OutFile $solanaInstallerPath
    
    Write-Host "Running Solana installer..." -ForegroundColor Yellow
    Start-Process -FilePath $solanaInstallerPath -ArgumentList "v1.18.4" -Wait -NoNewWindow
    
    # Add Solana to PATH
    $solanaPath = "$env:USERPROFILE\.local\share\solana\install\active_release\bin"
    $currentPath = [Environment]::GetEnvironmentVariable("Path", "User")
    if ($currentPath -notlike "*$solanaPath*") {
        [Environment]::SetEnvironmentVariable("Path", "$currentPath;$solanaPath", "User")
        $env:Path += ";$solanaPath"
    }
    
    Write-Host "✓ Solana CLI installed successfully" -ForegroundColor Green
}

Write-Host ""

# Step 3: Configure Solana CLI
Write-Host "Step 3: Configuring Solana CLI..." -ForegroundColor Green
try {
    # Set to devnet
    solana config set --url devnet 2>&1 | Out-Null
    Write-Host "✓ Solana CLI configured to use devnet" -ForegroundColor Green
    
    # Check if keypair exists
    $keypairPath = "$env:USERPROFILE\.config\solana\id.json"
    if (-not (Test-Path $keypairPath)) {
        Write-Host "Generating new keypair..." -ForegroundColor Yellow
        solana-keygen new --no-bip39-passphrase 2>&1 | Out-Null
        Write-Host "✓ Keypair generated" -ForegroundColor Green
    } else {
        Write-Host "✓ Keypair already exists" -ForegroundColor Green
    }
    
    # Get public key
    $pubkey = solana address
    Write-Host "Your Solana address: $pubkey" -ForegroundColor Cyan
    
} catch {
    Write-Host "✗ Failed to configure Solana CLI: $_" -ForegroundColor Red
}

Write-Host ""

# Step 4: Install Anchor CLI
Write-Host "Step 4: Checking Anchor CLI installation..." -ForegroundColor Green
if (Test-Command "anchor") {
    $anchorVersion = anchor --version
    Write-Host "✓ Anchor CLI is already installed: $anchorVersion" -ForegroundColor Green
} else {
    Write-Host "✗ Anchor CLI is not installed" -ForegroundColor Red
    Write-Host "Installing Anchor CLI (this may take 10-15 minutes)..." -ForegroundColor Yellow
    
    try {
        # Install AVM (Anchor Version Manager)
        Write-Host "Installing AVM (Anchor Version Manager)..." -ForegroundColor Yellow
        cargo install --git https://github.com/coral-xyz/anchor avm --locked --force
        
        # Refresh PATH
        $env:Path = [System.Environment]::GetEnvironmentVariable("Path","Machine") + ";" + [System.Environment]::GetEnvironmentVariable("Path","User")
        
        # Install latest Anchor version
        Write-Host "Installing latest Anchor version..." -ForegroundColor Yellow
        avm install latest
        avm use latest
        
        Write-Host "✓ Anchor CLI installed successfully" -ForegroundColor Green
    } catch {
        Write-Host "✗ Failed to install Anchor CLI: $_" -ForegroundColor Red
        Write-Host "You may need to install it manually. See: https://www.anchor-lang.com/docs/installation" -ForegroundColor Yellow
    }
}

Write-Host ""

# Step 5: Verify installations
Write-Host "Step 5: Verifying installations..." -ForegroundColor Green
Write-Host ""

$allGood = $true

# Check Rust
if (Test-Command "rustc") {
    $rustVersion = rustc --version
    Write-Host "✓ Rust: $rustVersion" -ForegroundColor Green
} else {
    Write-Host "✗ Rust: Not found" -ForegroundColor Red
    $allGood = $false
}

# Check Cargo
if (Test-Command "cargo") {
    $cargoVersion = cargo --version
    Write-Host "✓ Cargo: $cargoVersion" -ForegroundColor Green
} else {
    Write-Host "✗ Cargo: Not found" -ForegroundColor Red
    $allGood = $false
}

# Check Solana
if (Test-Command "solana") {
    $solanaVersion = solana --version
    Write-Host "✓ Solana CLI: $solanaVersion" -ForegroundColor Green
} else {
    Write-Host "✗ Solana CLI: Not found" -ForegroundColor Red
    $allGood = $false
}

# Check Anchor
if (Test-Command "anchor") {
    $anchorVersion = anchor --version
    Write-Host "✓ Anchor CLI: $anchorVersion" -ForegroundColor Green
} else {
    Write-Host "✗ Anchor CLI: Not found" -ForegroundColor Red
    $allGood = $false
}

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan

if ($allGood) {
    Write-Host "✓ All tools installed successfully!" -ForegroundColor Green
    Write-Host ""
    Write-Host "Next steps:" -ForegroundColor Cyan
    Write-Host "1. Close and reopen your terminal to refresh environment variables" -ForegroundColor White
    Write-Host "2. Run 'solana airdrop 2' to get devnet SOL" -ForegroundColor White
    Write-Host "3. Run '.\scripts\test-solana-programs.ps1' to test your programs" -ForegroundColor White
} else {
    Write-Host "✗ Some tools failed to install" -ForegroundColor Red
    Write-Host "Please check the errors above and try again" -ForegroundColor Yellow
    Write-Host "You may need to:" -ForegroundColor Yellow
    Write-Host "- Run PowerShell as Administrator" -ForegroundColor White
    Write-Host "- Manually install missing tools" -ForegroundColor White
    Write-Host "- Restart your terminal" -ForegroundColor White
}

Write-Host "========================================" -ForegroundColor Cyan
