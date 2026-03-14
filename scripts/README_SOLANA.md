# Solana Testing Scripts

This directory contains PowerShell scripts for setting up and testing Solana programs.

## Scripts Overview

### 1. setup-solana-tools.ps1

**Purpose:** Automated installation and configuration of Solana development tools

**What it does:**
- Checks for and installs Rust
- Installs Solana CLI v1.18.4
- Installs Anchor Framework
- Configures Solana for devnet
- Generates keypair if needed
- Verifies all installations

**Usage:**
```powershell
.\scripts\setup-solana-tools.ps1
```

**Requirements:**
- Windows 10/11
- PowerShell 5.1+
- Internet connection
- ~5GB disk space

**Time:** 15-20 minutes (first run)

---

### 2. test-solana-programs.ps1

**Purpose:** Quick test runner for all Solana programs

**What it does:**
- Checks Solana CLI installation
- Verifies SOL balance (requests airdrop if needed)
- Builds all programs with Anchor
- Runs all tests
- Tests individual programs
- Displays program IDs

**Usage:**
```powershell
.\scripts\test-solana-programs.ps1
```

**Requirements:**
- Solana CLI installed
- Anchor CLI installed
- Devnet SOL balance

**Time:** 5-10 minutes

---

### 3. test-solana-comprehensive.ps1

**Purpose:** Comprehensive testing suite with detailed reporting

**What it does:**
- Verifies prerequisites
- Builds all programs
- Runs unit tests
- Runs integration tests
- Optionally deploys to devnet
- Generates JSON report
- Provides detailed statistics

**Usage:**
```powershell
# Basic test
.\scripts\test-solana-comprehensive.ps1

# With verbose output
.\scripts\test-solana-comprehensive.ps1 -Verbose

# Skip build phase
.\scripts\test-solana-comprehensive.ps1 -SkipBuild

# Deploy to devnet
.\scripts\test-solana-comprehensive.ps1 -DeployDevnet

# Test specific program
.\scripts\test-solana-comprehensive.ps1 -Program "ownership-token"

# Combine options
.\scripts\test-solana-comprehensive.ps1 -Verbose -DeployDevnet
```

**Parameters:**
- `-SkipBuild`: Skip the build phase
- `-Verbose`: Show detailed output
- `-DeployDevnet`: Deploy programs to devnet after testing
- `-Program <name>`: Test only specified program

**Requirements:**
- Solana CLI installed
- Anchor CLI installed
- Devnet SOL balance

**Time:** 10-20 minutes (depending on options)

**Output:**
- Console output with color-coded results
- JSON report: `test-results-solana-<timestamp>.json`

---

## Quick Start

### First Time Setup

1. Install tools:
```powershell
.\scripts\setup-solana-tools.ps1
```

2. Close and reopen terminal

3. Run tests:
```powershell
.\scripts\test-solana-programs.ps1
```

### Daily Development

```powershell
# Quick test after changes
.\scripts\test-solana-programs.ps1

# Comprehensive test before commit
.\scripts\test-solana-comprehensive.ps1 -Verbose

# Deploy and test on devnet
.\scripts\test-solana-comprehensive.ps1 -DeployDevnet
```

## Programs Tested

All scripts test these 4 Solana programs:

1. **ownership-token** - Fractional ownership NFTs
2. **escrow** - Token escrow and swaps
3. **governance** - DAO governance
4. **multisig** - Multi-signature wallet

## Common Workflows

### Workflow 1: Initial Setup

```powershell
# Step 1: Install tools
.\scripts\setup-solana-tools.ps1

# Step 2: Restart terminal

# Step 3: Verify installation
solana --version
anchor --version

# Step 4: Run tests
.\scripts\test-solana-programs.ps1
```

### Workflow 2: Development Cycle

```powershell
# 1. Make code changes
# 2. Run quick test
.\scripts\test-solana-programs.ps1

# 3. If tests pass, run comprehensive test
.\scripts\test-solana-comprehensive.ps1

# 4. Deploy to devnet for integration testing
.\scripts\test-solana-comprehensive.ps1 -DeployDevnet
```

### Workflow 3: CI/CD Integration

```powershell
# Run comprehensive test and capture results
.\scripts\test-solana-comprehensive.ps1 -Verbose

# Check exit code
if ($LASTEXITCODE -eq 0) {
    Write-Host "All tests passed"
} else {
    Write-Host "Tests failed"
    exit 1
}

# Parse JSON report
$results = Get-Content "test-results-solana-*.json" | ConvertFrom-Json
```

### Workflow 4: Debugging Failed Tests

```powershell
# Run with verbose output
.\scripts\test-solana-comprehensive.ps1 -Verbose -Program "ownership-token"

# Check specific program
cd programs\ownership-token
cargo test -- --nocapture

# View program logs
solana logs <PROGRAM_ID>
```

## Troubleshooting

### Script Execution Policy

If you get "script cannot be loaded" error:

```powershell
Set-ExecutionPolicy -ExecutionPolicy RemoteSigned -Scope CurrentUser
```

### Tools Not Found After Installation

Restart your terminal or manually refresh PATH:

```powershell
$env:Path = [System.Environment]::GetEnvironmentVariable("Path","Machine") + ";" + [System.Environment]::GetEnvironmentVariable("Path","User")
```

### Insufficient Permissions

Run PowerShell as Administrator:

```powershell
Start-Process powershell -Verb RunAs
```

### Build Failures

Clean and rebuild:

```powershell
anchor clean
anchor build
```

### Test Timeouts

Increase timeout or use local validator:

```powershell
# Start local validator
solana-test-validator

# Run tests
anchor test --skip-deploy
```

## Script Output Examples

### Successful Test Run

```
========================================
Solana Programs Testing Suite
========================================

✓ Rust: rustc 1.75.0
✓ Solana CLI: solana-cli 1.18.4
✓ Anchor CLI: anchor-cli 0.29.0

✓ All programs built successfully
✓ All tests passed

Testing: ownership-token
✓ ownership-token tests passed

Testing: escrow
✓ escrow tests passed

Testing: governance
✓ governance tests passed

Testing: multisig
✓ multisig tests passed

========================================
Testing Complete
========================================
```

### Failed Test Run

```
✗ Build failed
Error: compilation error in programs/escrow/src/lib.rs

✗ Some tests failed
Test failure in programs/governance/tests/proposal_test.rs
```

## Best Practices

1. **Run tests before committing**
   ```powershell
   .\scripts\test-solana-comprehensive.ps1
   ```

2. **Use verbose mode for debugging**
   ```powershell
   .\scripts\test-solana-comprehensive.ps1 -Verbose
   ```

3. **Test on devnet before mainnet**
   ```powershell
   .\scripts\test-solana-comprehensive.ps1 -DeployDevnet
   ```

4. **Keep tools updated**
   ```powershell
   # Update Solana
   solana-install update

   # Update Anchor
   avm install latest
   avm use latest
   ```

5. **Save test reports**
   - JSON reports are automatically saved
   - Review reports before deployment
   - Track test history

## Integration with CI/CD

### GitHub Actions Example

```yaml
name: Solana Tests

on: [push, pull_request]

jobs:
  test:
    runs-on: windows-latest
    steps:
      - uses: actions/checkout@v2
      
      - name: Setup Solana
        run: .\scripts\setup-solana-tools.ps1
      
      - name: Run Tests
        run: .\scripts\test-solana-comprehensive.ps1 -Verbose
      
      - name: Upload Results
        uses: actions/upload-artifact@v2
        with:
          name: test-results
          path: test-results-solana-*.json
```

## Additional Resources

- **Setup Guide:** `../SOLANA_SETUP_GUIDE.md`
- **Quick Reference:** `../SOLANA_QUICK_REFERENCE.md`
- **Complete Guide:** `../SOLANA_TESTING_COMPLETE.md`

## Support

For issues or questions:

1. Check troubleshooting section above
2. Review main documentation files
3. Check Solana documentation: https://docs.solana.com/
4. Check Anchor documentation: https://www.anchor-lang.com/

## Version History

- **v1.0** - Initial release with setup and testing scripts
- Supports Solana CLI 1.18.4
- Supports Anchor 0.29.0+
- Windows PowerShell compatible
