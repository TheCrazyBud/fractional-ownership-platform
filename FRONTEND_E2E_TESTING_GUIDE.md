# Frontend End-to-End Testing Guide

## Overview

This guide walks through testing the complete user journey from asset listing to purchase with blockchain verification through the frontend interface.

---

## Prerequisites

### 1. Backend Running
```bash
# Backend should be running on port 8083
# Check status:
curl http://localhost:8083/health
```

### 2. Database Seeded
```bash
# Verify test data exists:
.\verify-test-data.ps1
```

### 3. Test Wallets Ready
- 6 Solana devnet wallets with SOL balance
- Located in `test-wallets/` directory
- Wallet info in `test-wallets/wallet-info.json`

### 4. Frontend Configuration
Update `frontend/.env.local`:
```env
NEXT_PUBLIC_API_URL=http://localhost:8083
NEXT_PUBLIC_WS_URL=ws://localhost:8083/ws
NEXT_PUBLIC_SOLANA_NETWORK=devnet
NEXT_PUBLIC_SOLANA_RPC_URL=https://api.devnet.solana.com
```

---

## Step 1: Start Frontend

```bash
cd frontend
npm install  # If not already done
npm run dev
```

Frontend will be available at: http://localhost:3000

---

## Step 2: Asset Owner - List an Asset

### 2.1 Connect Wallet
1. Go to http://localhost:3000
2. Click "Connect Wallet" button
3. Select wallet provider (Phantom/Solflare)
4. Import Asset Owner wallet:
   - Use keypair from `test-wallets/owner.json`
   - Or use public key: `9fLgcFH9LNzCyDcr7bL6edPqQ5VxV8TNSi7yjpV8m2Dn`

### 2.2 Register as Asset Owner
1. Navigate to Profile/Registration
2. Fill in registration form:
   - Email: `owner@example.com`
   - Full Name: `Asset Owner`
   - Wallet Address: (auto-filled from connected wallet)
3. Submit registration
4. **Expected**: User created in database

### 2.3 Complete KYC
1. KYC modal should appear automatically
2. Fill in KYC information:
   - Document Type: Passport
   - Document Number: `P123456789`
   - Date of Birth: `1980-01-01`
   - Country: `United States`
   - Address: `123 Main St, New York, NY 10001`
3. Upload document (or skip for testing)
4. Submit KYC
5. **Expected**: KYC status = APPROVED (in test mode)

### 2.4 List Asset
1. Navigate to "List Asset" or Admin page
2. Fill in asset details:
   ```
   Title: Luxury Yacht - Mediterranean Dream
   Description: 150-foot luxury yacht with 5 cabins
   Asset Type: Real Estate / Yacht
   Total Value: $5,000,000
   Total Fractions: 10,000
   Price Per Fraction: $500
   Location: Monaco
   Blockchain: Solana
   ```
3. Upload asset images/documents
4. Submit listing
5. **Expected**: 
   - Asset created in database
   - Blockchain transaction initiated
   - Asset appears in marketplace

### 2.5 Verify Blockchain Transaction
1. Check transaction signature in response
2. Verify on Solana Explorer:
   ```
   https://explorer.solana.com/tx/<SIGNATURE>?cluster=devnet
   ```
3. **Expected**: Transaction confirmed on blockchain

---

## Step 3: Buyer 1 - Register and Purchase

### 3.1 Disconnect Asset Owner Wallet
1. Click wallet button
2. Select "Disconnect"

### 3.2 Connect Buyer 1 Wallet
1. Click "Connect Wallet"
2. Import Buyer 1 wallet:
   - Use keypair from `test-wallets/buyer-1.json`
   - Or use public key: `wqGfRbrTv7dv2nLdZDf7hcy74sjwm3PycXsJVBkKuvT`

### 3.3 Register Buyer 1
1. Navigate to Registration
2. Fill in form:
   - Email: `buyer1@example.com`
   - Full Name: `John Buyer`
   - Wallet Address: (auto-filled)
3. Submit registration

### 3.4 Complete KYC for Buyer 1
1. KYC modal appears
2. Fill in KYC information:
   - Document Type: Driver's License
   - Document Number: `DL987654321`
   - Date of Birth: `1990-05-15`
   - Country: `United States`
   - Address: `456 Oak Ave, Los Angeles, CA 90001`
   - **Accredited Investor**: YES
   - Annual Income: `$250,000+`
   - Net Worth: `$1,000,000+`
3. Submit KYC
4. **Expected**: 
   - KYC status = APPROVED
   - Accredited investor status = VERIFIED
   - Can now purchase assets

### 3.5 Browse Assets
1. Navigate to "Explore Assets" (http://localhost:3000/assets)
2. **Expected**: See "Luxury Yacht - Mediterranean Dream"
3. Click on asset to view details

### 3.6 Purchase Fractions
1. On asset detail page, click "Buy Fractions"
2. Purchase modal appears
3. Fill in purchase details:
   ```
   Number of Fractions: 500
   Total Cost: $250,000 (500 × $500)
   Payment Method: Solana (SOL)
   ```
4. Review purchase summary:
   - Ownership: 5% (500/10,000)
   - Voting Power: 500 votes
   - Revenue Share: 5%
5. Click "Confirm Purchase"

### 3.7 Payment Process
1. **Payment Address Generated**:
   - System generates unique payment address
   - QR code displayed
   - Amount: 0.5 SOL (representing $250,000)

2. **Make Payment**:
   - Use Solana wallet to send 0.5 SOL
   - Or use CLI:
     ```bash
     solana transfer <PAYMENT_ADDRESS> 0.5 --keypair test-wallets/buyer-1.json --url devnet
     ```

3. **Payment Monitoring**:
   - Frontend polls for payment confirmation
   - Shows "Waiting for payment..." status
   - Updates when payment detected

4. **Payment Confirmed**:
   - Blockchain transaction verified
   - Ownership tokens minted
   - Database updated

### 3.8 Verify Purchase
1. **Check Portfolio**:
   - Navigate to Portfolio page
   - **Expected**: See Luxury Yacht with 500 fractions (5%)

2. **Check Blockchain**:
   - Transaction signature displayed
   - Verify on Solana Explorer
   - **Expected**: Ownership transfer confirmed

3. **Check DAO Membership**:
   - Navigate to Governance page
   - **Expected**: Can vote on yacht proposals with 500 voting power

---

## Step 4: Buyer 2 - Register and Purchase

### 4.1 Disconnect Buyer 1
1. Disconnect current wallet

### 4.2 Connect Buyer 2 Wallet
1. Connect wallet
2. Import Buyer 2:
   - Keypair: `test-wallets/buyer-2.json`
   - Public key: `8WXVZE7m39vDXdb84CkG6ofScLC798ZJrcnmCpsaJDve`

### 4.3 Register and KYC
1. Register with:
   - Email: `buyer2@example.com`
   - Full Name: `Jane Investor`
2. Complete KYC:
   - Document: Passport `P555666777`
   - DOB: `1985-08-20`
   - Country: `United Kingdom`
   - Address: `789 High Street, London, UK`
   - Accredited: YES

### 4.4 Purchase Fractions
1. Browse to Luxury Yacht
2. Purchase 300 fractions (3%)
3. Pay 0.3 SOL
4. **Expected**: Ownership recorded, 300 voting power

---

## Step 5: Buyer 3 - Register and Purchase

### 5.1 Connect Buyer 3
- Keypair: `test-wallets/buyer-3.json`
- Public key: `Dd4UPE9shrqW8BCpjQ7S1ivKKEcGSsbkiHTa3nyP3pP4`

### 5.2 Register and KYC
- Email: `buyer3@example.com`
- Full Name: `Bob Trader`
- Complete KYC verification

### 5.3 Purchase from Secondary Market
1. Navigate to Secondary Market
2. Find sell order from Buyer 1 (100 fractions)
3. Purchase 100 fractions
4. Pay 0.11 SOL
5. **Expected**: 
   - Buyer 1: 500 → 400 fractions
   - Buyer 3: 0 → 100 fractions
   - DAO voting rights updated

---

## Step 6: Verify Complete Flow

### 6.1 Check Asset Ownership
Navigate to asset detail page:
```
Total Fractions: 10,000
Sold: 900 (9%)
Available: 9,100 (91%)

Co-Owners:
- Buyer 1: 400 fractions (4%)
- Buyer 2: 300 fractions (3%)
- Buyer 3: 100 fractions (1%)
- Asset Owner: 9,200 fractions (92%)
```

### 6.2 Check Governance
Navigate to Governance page:
```
Active Proposals:
1. Annual Yacht Maintenance
   - Total Voting Power: 10,000
   - Votes Cast: 0
   - Your Voting Power: (depends on logged-in user)
```

### 6.3 Check Blockchain Transactions
All transactions should be verifiable on Solana Explorer:
1. Asset listing transaction
2. Buyer 1 purchase (500 fractions)
3. Buyer 2 purchase (300 fractions)
4. Secondary market trade (100 fractions)

### 6.4 Check Database
Run verification script:
```bash
.\verify-test-data.ps1
```

Expected:
- 4 users (owner + 3 buyers)
- 1 asset (Luxury Yacht)
- 4 ownership records
- 4 KYC records (all APPROVED)
- 3 payment transactions

---

## Step 7: Test Additional Features

### 7.1 Revenue Distribution
1. Asset Owner distributes revenue
2. Navigate to Revenue page
3. Enter revenue amount: 1 SOL
4. Click "Distribute to Co-Owners"
5. **Expected**:
   - Buyer 1 receives: 0.04 SOL (4%)
   - Buyer 2 receives: 0.03 SOL (3%)
   - Buyer 3 receives: 0.01 SOL (1%)
   - Transactions on blockchain

### 7.2 Governance Voting
1. Buyer 1 logs in
2. Navigate to Governance
3. Click on "Annual Yacht Maintenance" proposal
4. Cast vote: YES
5. **Expected**:
   - Vote recorded with 400 voting power
   - Blockchain transaction
   - Vote tally updated

### 7.3 Usage Booking
1. Buyer 2 logs in
2. Navigate to Bookings
3. Book yacht usage:
   - Dates: Next week
   - Duration: 3 days
4. Pay security deposit: 0.2 SOL
5. **Expected**:
   - Booking confirmed
   - Security deposit held in escrow
   - Blockchain transaction

### 7.4 Damage Reporting
1. After usage, report minor damage
2. Fill in damage report:
   - Description: "Scratch on hull"
   - Estimated cost: $5,000
   - Upload photos
3. Submit report
4. **Expected**:
   - Damage investigation initiated
   - Liability calculated
   - Security deposit deducted
   - Co-owners notified

---

## Expected Blockchain Transactions

After completing all steps, you should have these transactions on Solana devnet:

1. **Asset Listing**: Asset Owner lists yacht
2. **Purchase 1**: Buyer 1 buys 500 fractions (0.5 SOL)
3. **Purchase 2**: Buyer 2 buys 300 fractions (0.3 SOL)
4. **Secondary Trade**: Buyer 3 buys 100 fractions from Buyer 1 (0.11 SOL)
5. **Revenue Distribution**: Owner distributes 1 SOL to co-owners
6. **Governance Vote**: Buyer 1 votes on proposal
7. **Security Deposit**: Buyer 2 pays deposit (0.2 SOL)
8. **Damage Deduction**: System deducts from deposit

**Total**: 8 blockchain transactions, all verifiable on Solana Explorer

---

## Troubleshooting

### Frontend Not Connecting to Backend
```bash
# Check backend is running:
curl http://localhost:8083/health

# Update frontend/.env.local:
NEXT_PUBLIC_API_URL=http://localhost:8083
```

### Wallet Connection Issues
- Ensure Phantom/Solflare extension installed
- Check wallet is on Solana devnet
- Try refreshing page and reconnecting

### KYC Not Approving
- Check backend logs for errors
- Verify compliance service is running
- In test mode, KYC should auto-approve

### Payment Not Detected
- Check Solana devnet connection
- Verify payment address is correct
- Check transaction on Solana Explorer
- Backend payment monitor should detect within 30 seconds

### Blockchain Transaction Fails
- Check wallet has sufficient SOL for fees
- Verify Solana devnet is operational
- Check RPC URL is correct

---

## API Endpoints Used

### User Registration
```
POST /api/users/register
Body: { email, full_name, wallet_address }
```

### KYC Submission
```
POST /api/compliance/kyc
Body: { user_id, document_type, document_number, ... }
```

### Asset Listing
```
POST /api/assets
Body: { title, description, total_value, total_fractions, ... }
```

### Purchase Fractions
```
POST /api/payments/initiate
Body: { asset_id, fraction_count, payment_chain }
```

### Check Payment Status
```
GET /api/payments/{payment_id}/status
```

### Get Portfolio
```
GET /api/users/{user_id}/portfolio
```

### Get Governance Proposals
```
GET /api/governance/proposals
```

### Cast Vote
```
POST /api/governance/proposals/{proposal_id}/vote
Body: { support: true/false }
```

---

## Success Criteria

✅ **Asset Listing**:
- Asset appears in marketplace
- Blockchain transaction confirmed
- Asset details correct

✅ **User Registration**:
- 3 buyers registered
- All KYC approved
- Wallet addresses linked

✅ **Purchases**:
- 3 successful purchases
- Ownership recorded in database
- Blockchain transactions confirmed
- DAO voting rights allocated

✅ **Secondary Market**:
- Trade executed successfully
- Ownership transferred
- Blockchain verified

✅ **Governance**:
- Proposals visible
- Voting works
- Vote tallying correct

✅ **Revenue Distribution**:
- Proportional payments
- Blockchain transactions
- Portfolio updated

✅ **Damage Control**:
- Security deposit collected
- Damage report submitted
- Liability calculated
- Deposit deducted

---

## Next Steps

After successful frontend testing:

1. **Run Automated E2E Tests**:
   ```bash
   cd frontend
   npm run test:e2e
   ```

2. **Test on Mobile**:
   - Use mobile wallet apps
   - Test responsive design
   - Verify touch interactions

3. **Performance Testing**:
   - Load test with multiple users
   - Check page load times
   - Monitor API response times

4. **Security Testing**:
   - Test wallet signature verification
   - Check XSS protection
   - Verify CSRF tokens

5. **Accessibility Testing**:
   - Screen reader compatibility
   - Keyboard navigation
   - Color contrast

---

## Documentation

All blockchain transactions are documented in:
- `BLOCKCHAIN_TRANSACTIONS_COMPLETE.md`
- `LIVE_BLOCKCHAIN_TESTING_SUMMARY.md`
- `blockchain-transactions-log.json`

---

**Last Updated**: February 21, 2026  
**Platform Version**: 0.1.0  
**Frontend**: Next.js 15 on http://localhost:3000  
**Backend**: Rust/Actix on http://localhost:8083  
**Blockchain**: Solana Devnet  
