# Solana Programs Mainnet Deployment Guide

## Overview

This guide provides step-by-step instructions for deploying the Co-Ownership Marketplace Solana programs to mainnet-beta.

## Prerequisites

### Required Tools

```bash
# Solana CLI (v1.18+)
sh -c "$(curl -sSfL https://release.solana.com/v1.18.0/install)"

# Anchor CLI (v0.29+)
cargo install --git https://github.com/coral-xyz/anchor avm --locked --force
avm install 0.29.0
avm use 0.29.0

# Verify installations
solana --version
anchor --version
```

### Required Accounts

- [ ] Mainnet wallet with sufficient SOL for deployment (~10 SOL per program)
- [ ] Upgrade authority wallet (multisig recommended)
- [ ] Program authority wallet (multisig recommended)

### Pre-Deployment Checklist

- [ ] All programs pass tests (`anchor test`)
- [ ] Security audits completed and findings addressed
- [ ] Program size optimized (<200KB per program)
- [ ] Upgrade authority configured
- [ ] Emergency pause mechanism tested
- [ ] Deployment wallet funded
- [ ] Backup of all program keypairs

## Programs to Deploy

1. **OwnershipToken** - Fractional ownership tokens
2. **Escrow** - Secondary market escrow
3. **Governance** - DAO governance
4. **MultiSig** - Multi-signature wallet

## Deployment Process

### Step 1: Configure Solana CLI

```bash
# Set cluster to mainnet-beta
solana config set --url https://api.mainnet-beta.solana.com

# Set keypair (deployment wallet)
solana config set --keypair ~/.config/solana/mainnet-deployer.json

# Verify configuration
solana config get

# Check balance (need ~10 SOL per program)
solana balance
```

### Step 2: Generate Program Keypairs

```bash
# Generate keypairs for each program (if not already generated)
solana-keygen new --outfile ~/.config/solana/ownership-token-keypair.json
solana-keygen new --outfile ~/.config/solana/escrow-keypair.json
solana-keygen new --outfile ~/.config/solana/governance-keypair.json
solana-keygen new --outfile ~/.config/solana/multisig-keypair.json

# IMPORTANT: Backup these keypairs securely!
# Store in encrypted vault (e.g., 1Password, AWS Secrets Manager)
```

### Step 3: Update Anchor.toml

```toml
[provider]
cluster = "mainnet"
wallet = "~/.config/solana/mainnet-deployer.json"

[programs.mainnet]
ownership_token = "OWNERSHIP_TOKEN_PROGRAM_ID"
escrow = "ESCROW_PROGRAM_ID"
governance = "GOVERNANCE_PROGRAM_ID"
multisig = "MULTISIG_PROGRAM_ID"

[scripts]
test = "yarn run ts-mocha -p ./tsconfig.json -t 1000000 tests/**/*.ts"
```

### Step 4: Build Programs

```bash
# Build all programs in release mode
anchor build --verifiable

# Verify program sizes (should be <200KB each)
ls -lh target/deploy/*.so

# Expected sizes:
# ownership_token.so: ~150KB
# escrow.so: ~80KB
# governance.so: ~100KB
# multisig.so: ~90KB
```

### Step 5: Deploy OwnershipToken Program

```bash
# Deploy program
anchor deploy --program-name ownership_token \
  --program-keypair ~/.config/solana/ownership-token-keypair.json

# Verify deployment
solana program show <OWNERSHIP_TOKEN_PROGRAM_ID>

# Set upgrade authority to multisig
solana program set-upgrade-authority <OWNERSHIP_TOKEN_PROGRAM_ID> \
  --new-upgrade-authority <MULTISIG_ADDRESS>

# Verify upgrade authority
solana program show <OWNERSHIP_TOKEN_PROGRAM_ID> | grep "Upgrade Authority"
```

### Step 6: Deploy Escrow Program

```bash
# Deploy program
anchor deploy --program-name escrow \
  --program-keypair ~/.config/solana/escrow-keypair.json

# Verify deployment
solana program show <ESCROW_PROGRAM_ID>

# Set upgrade authority to multisig
solana program set-upgrade-authority <ESCROW_PROGRAM_ID> \
  --new-upgrade-authority <MULTISIG_ADDRESS>
```

### Step 7: Deploy Governance Program

```bash
# Deploy program
anchor deploy --program-name governance \
  --program-keypair ~/.config/solana/governance-keypair.json

# Verify deployment
solana program show <GOVERNANCE_PROGRAM_ID>

# Set upgrade authority to multisig
solana program set-upgrade-authority <GOVERNANCE_PROGRAM_ID> \
  --new-upgrade-authority <MULTISIG_ADDRESS>
```

### Step 8: Deploy MultiSig Program

```bash
# Deploy program
anchor deploy --program-name multisig \
  --program-keypair ~/.config/solana/multisig-keypair.json

# Verify deployment
solana program show <MULTISIG_PROGRAM_ID>

# Set upgrade authority to multisig (self-referential)
solana program set-upgrade-authority <MULTISIG_PROGRAM_ID> \
  --new-upgrade-authority <MULTISIG_ADDRESS>
```

### Step 9: Verify Programs on Solana Explorer

Visit Solana Explorer and verify each program:

```
https://explorer.solana.com/address/<PROGRAM_ID>?cluster=mainnet-beta
```

Check:
- ✅ Program is executable
- ✅ Upgrade authority is set correctly
- ✅ Program size is reasonable
- ✅ No errors in deployment

### Step 10: Initialize Programs

```bash
# Initialize OwnershipToken program (if needed)
anchor run initialize-ownership-token --provider.cluster mainnet

# Initialize Governance program (if needed)
anchor run initialize-governance --provider.cluster mainnet

# Initialize MultiSig program
anchor run initialize-multisig --provider.cluster mainnet
```

## Post-Deployment

### Update Configuration

Update `.env` files with deployed program IDs:

```bash
# Backend .env
OWNERSHIP_TOKEN_PROGRAM_ID=<OWNERSHIP_TOKEN_PROGRAM_ID>
ESCROW_PROGRAM_ID=<ESCROW_PROGRAM_ID>
GOVERNANCE_PROGRAM_ID=<GOVERNANCE_PROGRAM_ID>
MULTISIG_PROGRAM_ID=<MULTISIG_PROGRAM_ID>

# Frontend .env
NEXT_PUBLIC_OWNERSHIP_TOKEN_PROGRAM_ID=<OWNERSHIP_TOKEN_PROGRAM_ID>
NEXT_PUBLIC_ESCROW_PROGRAM_ID=<ESCROW_PROGRAM_ID>
NEXT_PUBLIC_GOVERNANCE_PROGRAM_ID=<GOVERNANCE_PROGRAM_ID>
NEXT_PUBLIC_MULTISIG_PROGRAM_ID=<MULTISIG_PROGRAM_ID>
```

### Verify Program Functionality

```bash
# Run integration tests against mainnet
CLUSTER=mainnet anchor test --skip-build --skip-deploy

# Test each program individually
anchor test --program ownership_token --skip-build --skip-deploy
anchor test --program escrow --skip-build --skip-deploy
anchor test --program governance --skip-build --skip-deploy
anchor test --program multisig --skip-build --skip-deploy
```

### Monitor Programs

```bash
# Monitor program logs
solana logs <PROGRAM_ID>

# Check program account data
solana account <PROGRAM_ID>

# Monitor transactions
solana transaction-history <PROGRAM_ID>
```

## Program Upgrade Process

### Preparation

1. **Build new version**
   ```bash
   anchor build --verifiable
   ```

2. **Test thoroughly on devnet**
   ```bash
   anchor test --provider.cluster devnet
   ```

3. **Create upgrade proposal** (via Governance program)
   ```bash
   anchor run create-upgrade-proposal --provider.cluster mainnet
   ```

4. **Wait for 48-hour timelock**

### Execution

1. **Execute upgrade via MultiSig**
   ```bash
   solana program deploy target/deploy/program.so \
     --program-id <PROGRAM_ID> \
     --upgrade-authority <MULTISIG_ADDRESS>
   ```

2. **Verify upgrade**
   ```bash
   solana program show <PROGRAM_ID>
   ```

3. **Test upgraded program**
   ```bash
   anchor test --skip-build --skip-deploy
   ```

## Emergency Procedures

### Circuit Breaker Activation

If critical vulnerability discovered:

```bash
# Pause program (via admin instruction)
anchor run pause-program --program <PROGRAM_NAME> --provider.cluster mainnet

# Verify program is paused
anchor run check-program-status --program <PROGRAM_NAME>
```

### Emergency Upgrade

For critical security fixes:

```bash
# 1. Build fix
anchor build --verifiable

# 2. Create emergency upgrade proposal
anchor run create-emergency-upgrade --program <PROGRAM_NAME>

# 3. Execute via MultiSig (requires all signers)
# 4. Verify fix
# 5. Resume program
anchor run resume-program --program <PROGRAM_NAME>
```

## Rollback Procedure

If upgrade causes issues:

```bash
# 1. Pause program
anchor run pause-program --program <PROGRAM_NAME>

# 2. Deploy previous version
solana program deploy target/deploy/program-v1.so \
  --program-id <PROGRAM_ID> \
  --upgrade-authority <MULTISIG_ADDRESS>

# 3. Verify rollback
solana program show <PROGRAM_ID>

# 4. Resume program
anchor run resume-program --program <PROGRAM_NAME>
```

## Security Considerations

### Upgrade Authority

- ✅ Use MultiSig wallet (3-of-5 or 5-of-7)
- ✅ Store signer keys in separate secure locations
- ✅ Implement 48-hour timelock for upgrades
- ✅ Require governance approval for upgrades

### Program Keys

- ✅ Backup all program keypairs
- ✅ Store in encrypted vault (AWS Secrets Manager, 1Password)
- ✅ Never commit keys to git
- ✅ Use hardware wallets for high-value keys

### Monitoring

- ✅ Set up alerts for unusual activity
- ✅ Monitor program logs continuously
- ✅ Track all program upgrades
- ✅ Regular security audits

## Cost Estimation

### Deployment Costs

| Program | Size | Deployment Cost | Rent Exemption | Total |
|---------|------|----------------|----------------|-------|
| OwnershipToken | 150KB | ~5 SOL | ~2 SOL | ~7 SOL |
| Escrow | 80KB | ~3 SOL | ~1 SOL | ~4 SOL |
| Governance | 100KB | ~4 SOL | ~1.5 SOL | ~5.5 SOL |
| MultiSig | 90KB | ~3.5 SOL | ~1.5 SOL | ~5 SOL |
| **Total** | | | | **~21.5 SOL** |

### Ongoing Costs

- Program rent: Exempt (one-time payment)
- Upgrade costs: ~5 SOL per upgrade
- Transaction fees: Minimal (~0.000005 SOL per tx)

## Troubleshooting

### Deployment Fails

```bash
# Check balance
solana balance

# Check program size
ls -lh target/deploy/*.so

# Increase compute budget
solana program deploy --max-len 200000 target/deploy/program.so
```

### Upgrade Authority Issues

```bash
# Check current authority
solana program show <PROGRAM_ID> | grep "Upgrade Authority"

# Transfer authority
solana program set-upgrade-authority <PROGRAM_ID> \
  --new-upgrade-authority <NEW_AUTHORITY>
```

### Program Not Executable

```bash
# Check program account
solana account <PROGRAM_ID>

# Redeploy if needed
anchor deploy --program-name <PROGRAM_NAME>
```

## Verification

### Verify Program Hashes

```bash
# Get deployed program hash
solana program dump <PROGRAM_ID> program.so
sha256sum program.so

# Compare with local build
sha256sum target/deploy/program.so

# Hashes should match
```

### Verify on Solscan

Visit: `https://solscan.io/account/<PROGRAM_ID>`

Check:
- Program is executable
- Upgrade authority is correct
- No errors or warnings

## Documentation

After deployment, update:

1. **README.md** - Add program IDs
2. **API Documentation** - Update endpoints
3. **Frontend Documentation** - Update configuration
4. **Audit Reports** - Link to deployed programs

## Deployment Checklist

- [ ] All tests passing
- [ ] Audits completed
- [ ] Program keypairs generated and backed up
- [ ] Deployment wallet funded
- [ ] Anchor.toml configured for mainnet
- [ ] Programs built in release mode
- [ ] Program sizes verified (<200KB)
- [ ] OwnershipToken deployed
- [ ] Escrow deployed
- [ ] Governance deployed
- [ ] MultiSig deployed
- [ ] Upgrade authorities set to multisig
- [ ] Programs verified on explorer
- [ ] Programs initialized
- [ ] Integration tests passed
- [ ] Configuration files updated
- [ ] Monitoring enabled
- [ ] Documentation updated
- [ ] Team notified

## Support

For deployment issues:
- **Technical Support**: devops@co-ownership-marketplace.com
- **Security Issues**: security@co-ownership-marketplace.com
- **Solana Discord**: https://discord.gg/solana

---

**Last Updated**: January 30, 2026  
**Deployment Team**: DevOps & Security
