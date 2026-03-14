# Devnet Configuration Guide

## Overview

This platform is now configured to use **devnet/testnet only** for all blockchain transactions. This is for testing purposes and ensures no real funds are used.

## Network Configuration

### Solana - Devnet
- **Network**: Devnet
- **RPC URL**: `https://api.devnet.solana.com`
- **Explorer**: `https://explorer.solana.com/?cluster=devnet`
- **Faucet**: `https://faucet.solana.com/`

**Getting Devnet SOL:**
```bash
solana airdrop 2 <YOUR_WALLET_ADDRESS> --url devnet
```

Or use the web faucet: https://faucet.solana.com/

### Ethereum - Sepolia Testnet
- **Network**: Sepolia
- **RPC URL**: `https://eth-sepolia.g.alchemy.com/v2/YOUR_API_KEY`
- **Chain ID**: 11155111
- **Explorer**: `https://sepolia.etherscan.io`
- **Faucet**: Multiple options available

**Getting Sepolia ETH:**
- Alchemy Faucet: https://sepoliafaucet.com/
- Infura Faucet: https://www.infura.io/faucet/sepolia
- Chainlink Faucet: https://faucets.chain.link/sepolia

### Bitcoin - Testnet
- **Network**: Testnet3
- **RPC URL**: `http://localhost:18332` (local node)
- **Explorer**: `https://blockstream.info/testnet`
- **Faucet**: Multiple options available

**Getting Testnet BTC:**
- Coinfaucet: https://coinfaucet.eu/en/btc-testnet/
- Testnet Faucet: https://testnet-faucet.mempool.co/
- Bitcoin Testnet Sandbox: https://testnet.help/en/btcfaucet/testnet

## Environment Configuration

### .env File Setup

Create a `.env` file in the project root with the following configuration:

```bash
# Server Configuration
SERVER_HOST=0.0.0.0
SERVER_PORT=8081

# Database Configuration
DATABASE_URL=postgres://postgres:postgres@localhost:5432/co_ownership_marketplace
DATABASE_MAX_CONNECTIONS=10

# RabbitMQ Configuration
RABBITMQ_URL=amqp://rabbitmq:rabbitmq@localhost:5672

# Blockchain RPC URLs - DEVNET/TESTNET ONLY
SOLANA_RPC_URL=https://api.devnet.solana.com
SOLANA_NETWORK=devnet
ETHEREUM_RPC_URL=https://eth-sepolia.g.alchemy.com/v2/YOUR_API_KEY
ETHEREUM_NETWORK=sepolia
BITCOIN_RPC_URL=http://localhost:18332
BITCOIN_NETWORK=testnet

# Bitcoin RPC Credentials (for testnet)
BITCOIN_RPC_USER=bitcoin
BITCOIN_RPC_PASSWORD=bitcoin

# Blockchain Explorer URLs (for devnet/testnet)
SOLANA_EXPLORER_URL=https://explorer.solana.com/?cluster=devnet
ETHEREUM_EXPLORER_URL=https://sepolia.etherscan.io
BITCOIN_EXPLORER_URL=https://blockstream.info/testnet

# Solana Program IDs (Deploy to devnet)
GOVERNANCE_PROGRAM_ID=YOUR_DEVNET_GOVERNANCE_PROGRAM_ID
OWNERSHIP_PROGRAM_ID=YOUR_DEVNET_OWNERSHIP_PROGRAM_ID
ESCROW_PROGRAM_ID=YOUR_DEVNET_ESCROW_PROGRAM_ID

# Payer Keypair (for Solana transactions)
PAYER_KEYPAIR_PATH=./devnet-keypair.json

# External Services (use test/sandbox accounts)
SUMSUB_API_KEY=your_test_sumsub_api_key
SUMSUB_SECRET_KEY=your_test_sumsub_secret_key
CHAINALYSIS_API_KEY=your_test_chainalysis_api_key

# JWT Configuration
JWT_SECRET=your_jwt_secret_key_for_testing
JWT_EXPIRATION_HOURS=24

# IPFS Configuration (local or test)
IPFS_API_URL=http://localhost:5001

# Oracle Configuration (testnet)
CHAINLINK_API_KEY=your_test_chainlink_api_key
PYTH_PROGRAM_ID=FsJ3A3u2vn5cTVofAjvy6y5kwABJAqYWpe4975bi2epH

# Environment
RUST_LOG=info
RUST_BACKTRACE=1
ENVIRONMENT=development
```

## Setting Up Devnet Wallets

### 1. Solana Devnet Wallet

**Option A: Using Solana CLI**
```bash
# Install Solana CLI
sh -c "$(curl -sSfL https://release.solana.com/stable/install)"

# Generate a new keypair
solana-keygen new --outfile ./devnet-keypair.json

# Set to devnet
solana config set --url devnet

# Get your address
solana address

# Request airdrop
solana airdrop 2
```

**Option B: Using Phantom Wallet**
1. Install Phantom browser extension
2. Create/import wallet
3. Switch to Devnet in settings
4. Use faucet to get devnet SOL

### 2. Ethereum Sepolia Wallet

**Using MetaMask:**
1. Install MetaMask browser extension
2. Create/import wallet
3. Add Sepolia network:
   - Network Name: Sepolia
   - RPC URL: https://eth-sepolia.g.alchemy.com/v2/YOUR_API_KEY
   - Chain ID: 11155111
   - Currency Symbol: ETH
   - Block Explorer: https://sepolia.etherscan.io
4. Get testnet ETH from faucet

### 3. Bitcoin Testnet Wallet

**Using Electrum:**
1. Download Electrum wallet
2. Create new wallet
3. Select "Testnet" in preferences
4. Get testnet BTC from faucet

## Deploying Solana Programs to Devnet

### Prerequisites
```bash
# Install Anchor
cargo install --git https://github.com/coral-xyz/anchor avm --locked --force
avm install latest
avm use latest

# Install Solana CLI (if not already installed)
sh -c "$(curl -sSfL https://release.solana.com/stable/install)"
```

### Deploy Programs
```bash
# Set to devnet
solana config set --url devnet

# Build programs
anchor build

# Deploy ownership token program
cd programs/ownership-token
anchor deploy --provider.cluster devnet

# Deploy governance program
cd ../governance
anchor deploy --provider.cluster devnet

# Deploy escrow program
cd ../escrow
anchor deploy --provider.cluster devnet

# Deploy multisig program
cd ../multisig
anchor deploy --provider.cluster devnet
```

### Update Program IDs
After deployment, update your `.env` file with the deployed program IDs:
```bash
GOVERNANCE_PROGRAM_ID=<deployed_program_id>
OWNERSHIP_PROGRAM_ID=<deployed_program_id>
ESCROW_PROGRAM_ID=<deployed_program_id>
MULTISIG_PROGRAM_ID=<deployed_program_id>
```

## Testing with Devnet

### 1. Start Backend
```bash
cd backend
cargo run --release
```

### 2. Verify Network Configuration
```bash
# Check health endpoint
curl http://localhost:8081/health

# The response should indicate devnet/testnet configuration
```

### 3. Test Transactions

**Register User (with devnet wallet):**
```bash
# You'll need to sign with your devnet wallet
# Use Phantom or Solana CLI to generate signature
```

**Make Test Purchase:**
- Use devnet SOL (free from faucet)
- Transaction will be on Solana devnet
- View on explorer: https://explorer.solana.com/?cluster=devnet

## Important Notes

### ⚠️ Devnet Limitations
1. **Devnet is reset periodically** - Data may be lost
2. **Rate limits apply** - Free RPC endpoints have limits
3. **Performance may vary** - Devnet can be slower than mainnet
4. **No real value** - All tokens are for testing only

### ✅ Benefits for Testing
1. **Free tokens** - Get test tokens from faucets
2. **Safe testing** - No risk of losing real funds
3. **Full functionality** - Test all features without cost
4. **Easy debugging** - View transactions on explorers

### 🔒 Security Reminders
1. **Never use mainnet keys on devnet**
2. **Never use devnet keys on mainnet**
3. **Keep separate wallets** for testing and production
4. **Don't share private keys** even for testnet

## Switching to Mainnet (Future)

When ready for production, update `.env`:

```bash
# Solana Mainnet
SOLANA_RPC_URL=https://api.mainnet-beta.solana.com
SOLANA_NETWORK=mainnet-beta

# Ethereum Mainnet
ETHEREUM_RPC_URL=https://eth-mainnet.g.alchemy.com/v2/YOUR_API_KEY
ETHEREUM_NETWORK=mainnet

# Bitcoin Mainnet
BITCOIN_RPC_URL=http://localhost:8332
BITCOIN_NETWORK=mainnet
```

**⚠️ WARNING:** Only switch to mainnet after:
1. Comprehensive testing on devnet/testnet
2. Security audit completed
3. Legal compliance verified
4. Insurance in place
5. Incident response plan ready

## Troubleshooting

### Solana Devnet Issues
```bash
# Check devnet status
solana cluster-version --url devnet

# Check your balance
solana balance --url devnet

# Request airdrop if needed
solana airdrop 2 --url devnet
```

### Ethereum Sepolia Issues
- Check Alchemy/Infura dashboard for API limits
- Verify network is added to MetaMask
- Ensure you have testnet ETH

### Bitcoin Testnet Issues
- Verify local Bitcoin node is running (if using local RPC)
- Check testnet faucet availability
- Confirm wallet is on testnet

## Resources

### Documentation
- Solana Devnet: https://docs.solana.com/clusters#devnet
- Ethereum Sepolia: https://sepolia.dev/
- Bitcoin Testnet: https://en.bitcoin.it/wiki/Testnet

### Faucets
- Solana: https://faucet.solana.com/
- Sepolia ETH: https://sepoliafaucet.com/
- Bitcoin Testnet: https://coinfaucet.eu/en/btc-testnet/

### Explorers
- Solana: https://explorer.solana.com/?cluster=devnet
- Sepolia: https://sepolia.etherscan.io
- Bitcoin: https://blockstream.info/testnet

---

**Status**: ✅ CONFIGURED FOR DEVNET/TESTNET ONLY
**Date**: 2026-02-14
**Purpose**: Testing and development only
