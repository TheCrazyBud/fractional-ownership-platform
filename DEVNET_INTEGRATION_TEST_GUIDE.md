# Devnet Integration Test Guide

Complete guide for testing real Solana devnet transactions with asset creation, 20 buyers, and full legal compliance.

## Overview

This test suite simulates a complete real-world scenario:
- Creates a fractional ownership asset on Solana devnet
- Registers 20 buyers with KYC verification
- Performs compliance checks (KYC, AML, accredited investor status)
- Executes real purchase transactions on devnet
- Verifies on-chain state
- Generates compliance reports

## Prerequisites

### 1. Solana CLI Installed
```powershell
# Check if installed
solana --version

# If not installed, download from:
# https://docs.solana.com/cli/install-solana-cli-tools
```

### 2. Backend Running
```powershell
cd backend
cargo run --release
```

### 3. Database Setup
```powershell
# Run migrations
cd backend
sqlx database create
sqlx migrate run
```

### 4. Devnet SOL (Automatic)
The test script automatically requests airdrops from the devnet faucet.

## Running the Tests

### Option 1: PowerShell Script (Recommended)

```powershell
# Run the complete integration test
.\scripts\devnet-integration-test.ps1
```

This will:
1. Create 21 wallets (1 owner + 20 buyers)
2. Request SOL airdrops for all wallets
3. Register all users with KYC
4. Create an asset on devnet
5. Run compliance checks
6. Execute 20 purchase transactions
7. Verify on-chain state
8. Generate compliance reports

### Option 2: Rust Integration Test

```powershell
cd backend
cargo test --test devnet_integration_test -- --ignored --nocapture
```

## Test Phases

### Phase 1: Setup Test Wallets
- Creates asset owner wallet
- Creates 20 buyer wallets
- Requests SOL airdrops from devnet faucet
- Verifies wallet balances

**Expected Output:**
```
✓ Asset Owner: <pubkey>
✓ Owner Balance: 2.0 SOL
✓ Created 20 buyer wallets
```

### Phase 2: Register Users & KYC
- Registers asset owner with accredited investor status
- Registers 20 buyers (every 3rd is accredited)
- Simulates KYC verification
- Assigns user IDs

**Expected Output:**
```
✓ Owner registered: User ID 1
✓ Registered 20 buyers
```

### Phase 3: Create Asset on Devnet
- Creates fractional ownership asset
- Deploys SPL token mint on devnet
- Records asset in database
- Links to securities exemption (Reg D 506(c))

**Asset Details:**
- Name: Luxury Beachfront Villa
- Type: Real Estate
- Total Value: $5,000,000
- Total Fractions: 1,000
- Price per Fraction: $5,000
- Jurisdiction: US-FL
- Exemption: RegD506c

**Expected Output:**
```
✓ Asset created: ID 1
  Token Mint: <mint_pubkey>
```

### Phase 4: Compliance Checks
Tests all regulatory requirements:

#### KYC Verification
- Verifies identity documents
- Checks sanctions lists
- Validates jurisdiction

#### Accredited Investor Verification
- Checks income/net worth requirements
- Validates accreditation status
- Enforces investment limits

#### AML Screening
- Screens against OFAC lists
- Checks transaction patterns
- Validates source of funds

#### Securities Law Compliance
- Verifies Reg D 506(c) requirements
- Checks investment limits
- Validates exemption eligibility

**Expected Output:**
```
✓ Compliance checks complete:
  Passed: 18-20
  Failed: 0-2
  Warnings: 0
```

### Phase 5: Execute Purchases on Devnet
- Processes 20 real purchase transactions
- Each buyer purchases 1-10 fractions randomly
- Executes SPL token transfers on devnet
- Records transactions in database

**Transaction Flow:**
1. Validate compliance
2. Calculate purchase amount
3. Create SPL token transfer instruction
4. Sign and send transaction to devnet
5. Wait for confirmation
6. Update database records

**Expected Output:**
```
✓ Buyer 1: 5 fractions ($25,000 USD)
  TX: <transaction_signature>
✓ Buyer 2: 3 fractions ($15,000 USD)
  TX: <transaction_signature>
...
```

### Phase 6: Verify On-Chain State
- Verifies token mint exists on devnet
- Checks token account balances
- Validates transaction signatures
- Confirms on-chain data matches database

**Expected Output:**
```
✓ Token mint verified on devnet
✓ Verified 20 token accounts
```

### Phase 7: Legal & Compliance Reporting
Generates required regulatory reports:

#### Securities Exemption Report
- Exemption type (Reg D 506(c))
- Investor qualifications
- Investment amounts
- Filing requirements

#### Investor Verification Report
- Accredited investor status
- Verification methods
- Documentation records

#### AML Screening Report
- Screening results
- Risk assessments
- Flagged transactions

**Expected Output:**
```
✓ Securities exemption report generated
✓ Investor verification report generated
✓ AML screening report generated
```

## Test Results

### Success Criteria
- ✅ Asset created on devnet
- ✅ 20 buyers registered
- ✅ 80%+ compliance checks passed
- ✅ 80%+ purchases successful
- ✅ On-chain state verified
- ✅ Compliance reports generated

### Sample Output
```
========================================
Test Results Summary
========================================

Asset Details:
  Asset ID: 1
  Token Mint: 7xKXtg2CW87d97TXJSDpbD5jBkheTqA83TZRuJosgAsU
  Total Value: $5,000,000 USD
  Total Fractions: 1,000

User Registration:
  Total Buyers: 20
  Registered: 20
  Accredited Investors: 7

Compliance:
  Checks Passed: 19
  Checks Failed: 1
  Warnings: 0

Purchases:
  Successful: 18
  Failed: 2
  Total Fractions Sold: 87
  Total Value: $435,000 USD
  Remaining Fractions: 913

On-Chain Verification:
  Token Mint: Verified
  Token Accounts: 18 verified

Overall Success Rate: 90.00%
```

## Viewing Results

### 1. Solana Explorer
View transactions on Solana Explorer:
```
https://explorer.solana.com/address/<token_mint>?cluster=devnet
```

### 2. Test Results File
Results are saved to:
```
devnet-test-results.json
```

### 3. Backend Logs
Check backend logs for detailed compliance records:
```powershell
# View logs in the backend terminal
```

### 4. Database Records
Query the database to see all records:
```sql
-- View asset
SELECT * FROM assets WHERE id = 1;

-- View buyers
SELECT * FROM users WHERE id > 1;

-- View purchases
SELECT * FROM ownership WHERE asset_id = 1;

-- View compliance checks
SELECT * FROM compliance_checks WHERE asset_id = 1;
```

## Troubleshooting

### Issue: Airdrop Failed
**Solution:** Devnet faucet has rate limits. Wait 30 seconds and retry.

### Issue: Backend Not Running
**Solution:**
```powershell
cd backend
cargo run --release
```

### Issue: Database Not Setup
**Solution:**
```powershell
cd backend
sqlx database create
sqlx migrate run
```

### Issue: Transaction Failed
**Possible Causes:**
- Insufficient SOL balance (request more airdrops)
- Network congestion (retry)
- Invalid wallet address (check keypair)

### Issue: Compliance Check Failed
**Possible Causes:**
- KYC not verified
- Not accredited investor (for Reg D 506(c))
- Investment amount exceeds limits
- Jurisdiction restrictions

## Legal Compliance Notes

### Securities Law
This test simulates Regulation D 506(c) compliance:
- Only accredited investors can participate
- General solicitation allowed
- Verification of accredited status required
- Form D filing required within 15 days

### KYC/AML
The test includes:
- Identity verification
- Sanctions screening (OFAC)
- Source of funds validation
- Ongoing monitoring

### Jurisdiction
The test enforces:
- US securities laws
- State blue sky laws (Florida)
- International restrictions
- Accredited investor requirements

## Next Steps

After successful testing:

1. **Review Compliance Reports**
   - Check all regulatory requirements are met
   - Verify investor qualifications
   - Ensure proper documentation

2. **Audit On-Chain Transactions**
   - Verify all transactions on Solana Explorer
   - Check token balances
   - Validate transaction signatures

3. **Prepare for Mainnet**
   - Review security measures
   - Conduct security audit
   - Obtain legal counsel approval
   - File required regulatory forms

4. **Production Deployment**
   - Deploy to mainnet
   - Enable real payment processing
   - Activate monitoring and alerts
   - Implement incident response

## Additional Resources

- [Solana Devnet Documentation](https://docs.solana.com/clusters#devnet)
- [SPL Token Documentation](https://spl.solana.com/token)
- [SEC Regulation D](https://www.sec.gov/education/smallbusiness/exemptofferings/rule506c)
- [FINRA Investor Protection](https://www.finra.org/investors)
- [FinCEN AML Requirements](https://www.fincen.gov/)

## Support

For issues or questions:
1. Check the troubleshooting section above
2. Review backend logs for errors
3. Verify Solana devnet status
4. Check database connectivity
