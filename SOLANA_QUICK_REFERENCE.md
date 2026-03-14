# Solana Quick Reference Card

## Installation

```powershell
# Automated setup
.\scripts\setup-solana-tools.ps1

# Verify installation
solana --version
anchor --version
```

## Configuration

```powershell
# Set to devnet
solana config set --url devnet

# Set to mainnet
solana config set --url mainnet-beta

# Set to localhost
solana config set --url localhost

# View config
solana config get
```

## Wallet Management

```powershell
# Create new keypair
solana-keygen new

# View public key
solana address

# Check balance
solana balance

# Airdrop (devnet only)
solana airdrop 2
```

## Building & Testing

```powershell
# Build all programs
anchor build

# Run all tests
anchor test

# Test specific program
cd programs\<program-name>
cargo test

# Clean build
anchor clean
```

## Deployment

```powershell
# Deploy to devnet
anchor deploy --provider.cluster devnet

# Deploy specific program
solana program deploy target\deploy\<program>.so

# Verify deployment
solana program show <PROGRAM_ID>
```

## Program Testing

```powershell
# Test all programs
.\scripts\test-solana-programs.ps1

# Test ownership-token
cd programs\ownership-token && cargo test

# Test escrow
cd programs\escrow && cargo test

# Test governance
cd programs\governance && cargo test

# Test multisig
cd programs\multisig && cargo test
```

## Local Validator

```powershell
# Start local validator
solana-test-validator

# Stop validator
# Press Ctrl+C

# Reset validator
solana-test-validator --reset
```

## Debugging

```powershell
# View program logs
solana logs <PROGRAM_ID>

# View transaction
solana confirm <SIGNATURE>

# Get account info
solana account <ADDRESS>

# View recent transactions
solana transaction-history
```

## Common Issues

| Issue | Solution |
|-------|----------|
| Command not found | Restart terminal or add to PATH |
| Insufficient funds | Run `solana airdrop 2` |
| Build fails | Install Visual Studio Build Tools |
| RPC timeout | Switch RPC endpoint |
| Tests fail | Check validator is running |

## Program IDs

After building, find program IDs in:
```
target\deploy\<program>-keypair.json
```

View with:
```powershell
solana address -k target\deploy\<program>-keypair.json
```

## Environment Variables

```powershell
# Enable detailed logs
$env:RUST_LOG="debug"

# Set custom RPC
$env:ANCHOR_PROVIDER_URL="https://api.devnet.solana.com"

# Set wallet path
$env:ANCHOR_WALLET="$env:USERPROFILE\.config\solana\id.json"
```

## Useful Links

- Devnet Explorer: https://explorer.solana.com/?cluster=devnet
- Mainnet Explorer: https://explorer.solana.com/
- Solana Status: https://status.solana.com/
- Faucet: https://faucet.solana.com/

## Project Structure

```
programs/
├── ownership-token/    # Fractional ownership NFTs
├── escrow/            # Token escrow & swaps
├── governance/        # DAO governance
└── multisig/          # Multi-signature wallet
```

## Testing Workflow

1. **Setup**: `.\scripts\setup-solana-tools.ps1`
2. **Build**: `anchor build`
3. **Test**: `.\scripts\test-solana-programs.ps1`
4. **Deploy**: `anchor deploy --provider.cluster devnet`
5. **Verify**: Check on Solana Explorer

## Performance Tips

- Use local validator for faster testing
- Run tests in parallel: `cargo test -- --test-threads=4`
- Cache builds: Don't run `anchor clean` unless necessary
- Use `--skip-local-validator` for faster anchor tests

## Security Checklist

- [ ] Never commit keypair files
- [ ] Use different keys for dev/prod
- [ ] Test on devnet first
- [ ] Audit programs before mainnet
- [ ] Use hardware wallet for mainnet
- [ ] Keep private keys encrypted
