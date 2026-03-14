# Solana Development Environment Setup Guide

This guide will help you set up the complete Solana development environment on Windows to test all Solana programs in this project.

## Prerequisites

- Windows 10/11
- PowerShell 5.1 or later
- Internet connection
- At least 5GB of free disk space

## Quick Setup

### Option 1: Automated Setup (Recommended)

Run the automated setup script:

```powershell
.\scripts\setup-solana-tools.ps1
```

This script will:
1. Check and install Rust (if needed)
2. Install Solana CLI v1.18.4
3. Install Anchor Framework
4. Configure Solana for devnet
5. Generate a keypair (if needed)

### Option 2: Manual Setup

If the automated script fails, follow these manual steps:

#### 1. Install Rust

Download and run the Rust installer:
```powershell
# Download rustup-init
Invoke-WebRequest -Uri "https://win.rustup.rs/x86_64" -OutFile "$env:TEMP\rustup-init.exe"

# Run installer
& "$env:TEMP\rustup-init.exe" -y
```

Restart your terminal after installation.

#### 2. Install Solana CLI

```powershell
# Download Solana installer
Invoke-WebRequest -Uri "https://release.solana.com/v1.18.4/solana-install-init-x86_64-pc-windows-msvc.exe" -OutFile "$env:TEMP\solana-install-init.exe"

# Run installer
& "$env:TEMP\solana-install-init.exe" v1.18.4
```

Add Solana to your PATH:
```powershell
$solanaPath = "$env:USERPROFILE\.local\share\solana\install\active_release\bin"
[Environment]::SetEnvironmentVariable("Path", "$env:Path;$solanaPath", "User")
```

#### 3. Configure Solana

```powershell
# Set to devnet
solana config set --url devnet

# Generate keypair
solana-keygen new --no-bip39-passphrase

# Get some devnet SOL
solana airdrop 2
```

#### 4. Install Anchor

```powershell
# Install AVM (Anchor Version Manager)
cargo install --git https://github.com/coral-xyz/anchor avm --locked --force

# Install latest Anchor
avm install latest
avm use latest
```

## Verify Installation

Check that all tools are installed correctly:

```powershell
# Check Rust
rustc --version
cargo --version

# Check Solana
solana --version
solana config get
solana balance

# Check Anchor
anchor --version
```

Expected output:
```
rustc 1.75.0 (or later)
cargo 1.75.0 (or later)
solana-cli 1.18.4
anchor-cli 0.29.0 (or later)
```

## Testing Your Programs

### Run All Tests

Use the comprehensive test script:

```powershell
.\scripts\test-solana-programs.ps1
```

This will:
1. Build all Solana programs
2. Run all Anchor tests
3. Run individual program tests
4. Display program IDs

### Manual Testing

#### Build Programs

```powershell
# Build all programs
anchor build

# Build specific program
cd programs\ownership-token
cargo build-bpf
```

#### Run Tests

```powershell
# Run all Anchor tests
anchor test

# Run tests without starting local validator
anchor test --skip-local-validator

# Run specific program tests
cd programs\ownership-token
cargo test
```

#### Deploy to Devnet

```powershell
# Deploy all programs
anchor deploy --provider.cluster devnet

# Deploy specific program
solana program deploy target\deploy\ownership_token.so
```

## Project Programs

This project contains 4 Solana programs:

### 1. Ownership Token (`programs/ownership-token`)
- Fractional ownership NFT tokens
- Transfer and ownership management
- Integration with SPL Token

**Test:**
```powershell
cd programs\ownership-token
cargo test
```

### 2. Escrow (`programs/escrow`)
- Secure escrow for token transfers
- Buy/sell order management
- Atomic swaps

**Test:**
```powershell
cd programs\escrow
cargo test
```

### 3. Governance (`programs/governance`)
- DAO proposal creation
- Voting mechanism
- Proposal execution

**Test:**
```powershell
cd programs\governance
cargo test
```

### 4. Multisig (`programs/multisig`)
- Multi-signature wallet
- Transaction approval workflow
- Threshold signatures

**Test:**
```powershell
cd programs\multisig
cargo test
```

## Common Commands

### Solana CLI

```powershell
# Check configuration
solana config get

# Switch to devnet
solana config set --url devnet

# Switch to mainnet-beta
solana config set --url mainnet-beta

# Check balance
solana balance

# Request airdrop (devnet only)
solana airdrop 2

# Get account info
solana account <ADDRESS>

# View recent transactions
solana transaction-history
```

### Anchor CLI

```powershell
# Initialize new project
anchor init <project-name>

# Build programs
anchor build

# Run tests
anchor test

# Deploy programs
anchor deploy

# Run local validator
anchor localnet

# Clean build artifacts
anchor clean
```

### Cargo (Rust)

```powershell
# Build program
cargo build-bpf

# Run tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Check for errors
cargo check

# Format code
cargo fmt

# Run clippy (linter)
cargo clippy
```

## Troubleshooting

### Issue: "solana: command not found"

**Solution:** Restart your terminal or manually add Solana to PATH:
```powershell
$env:Path += ";$env:USERPROFILE\.local\share\solana\install\active_release\bin"
```

### Issue: "anchor: command not found"

**Solution:** Ensure Cargo bin directory is in PATH:
```powershell
$env:Path += ";$env:USERPROFILE\.cargo\bin"
```

### Issue: "Insufficient funds"

**Solution:** Request an airdrop on devnet:
```powershell
solana airdrop 2
```

### Issue: Build fails with "linker error"

**Solution:** Install Visual Studio Build Tools:
1. Download from: https://visualstudio.microsoft.com/downloads/
2. Install "Desktop development with C++"
3. Restart terminal

### Issue: "RPC request failed"

**Solution:** Check your network connection and try a different RPC:
```powershell
solana config set --url https://api.devnet.solana.com
```

### Issue: Tests timeout

**Solution:** Increase timeout or use local validator:
```powershell
# Use local validator
anchor test

# Or increase timeout
anchor test --skip-local-validator -- --test-threads=1
```

## Advanced Testing

### Local Validator

Start a local Solana validator for faster testing:

```powershell
# Start validator
solana-test-validator

# In another terminal, configure to use local
solana config set --url localhost

# Deploy and test
anchor test --skip-deploy
```

### Program Logs

View program logs during testing:

```powershell
# Enable logs
$env:RUST_LOG="solana_runtime::system_instruction_processor=trace,solana_runtime::message_processor=debug,solana_bpf_loader=debug,solana_rbpf=debug"

# Run tests with logs
anchor test -- --nocapture
```

### Integration Testing

Run integration tests with the backend:

```powershell
# Start local validator
solana-test-validator

# Deploy programs
anchor deploy

# Run backend tests
cd backend
cargo test --test integration_test
```

## Resources

- [Solana Documentation](https://docs.solana.com/)
- [Anchor Documentation](https://www.anchor-lang.com/)
- [Solana Cookbook](https://solanacookbook.com/)
- [Solana Program Library](https://spl.solana.com/)
- [Anchor Examples](https://github.com/coral-xyz/anchor/tree/master/tests)

## Next Steps

After setup:

1. ✅ Run `.\scripts\test-solana-programs.ps1` to verify everything works
2. ✅ Review program code in `programs/` directory
3. ✅ Run individual program tests
4. ✅ Deploy to devnet for integration testing
5. ✅ Test with frontend integration

## Support

If you encounter issues:

1. Check the troubleshooting section above
2. Review error messages carefully
3. Ensure all prerequisites are installed
4. Try manual installation steps
5. Check Solana status: https://status.solana.com/

## Security Notes

- Never commit your keypair files (`id.json`)
- Use different keypairs for devnet and mainnet
- Keep your mainnet private keys secure
- Test thoroughly on devnet before mainnet deployment
