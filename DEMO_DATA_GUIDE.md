# Demo Data Seeding Guide

This guide explains how to populate the Co-Ownership Marketplace with demo data for testing on Solana Devnet.

---

## Overview

The demo data seeding creates:
- **20 Demo Users** with full compliance records (KYC, AML, Sanctions screening)
- **5 High-Value Assets** (Yacht, Commercial Building, Cargo Ship, Resort, Private Jet)
- **75+ Ownership Records** distributing fractions across users
- **60+ Compliance Records** (KYC, AML, Sanctions for each user)
- **Transaction Tracking** on Solana Devnet blockchain

---

## Quick Start

### Option 1: SQL Database Seeding (Recommended)

This method directly populates the PostgreSQL database:

```powershell
# Run the SQL seeder
.\scripts\run_sql_seeder.ps1
```

**What it does:**
1. Checks database connection
2. Creates 20 demo users with realistic data
3. Creates 5 high-value assets
4. Distributes ownership fractions to users
5. Creates compliance records for all users
6. Shows summary statistics

### Option 2: Rust Application Seeder

This method uses a Rust application to seed data via API calls:

```powershell
# Run the Rust seeder
.\scripts\run_demo_seeder.ps1
```

**What it does:**
1. Checks if backend is running
2. Creates users via API
3. Creates assets via API
4. Simulates transactions
5. Generates transaction log (demo_transactions.json)

---

## Demo Data Details

### 👥 Demo Users (20 Total)

Users are distributed across 10 countries with full compliance:

| Name | Email | Country | Compliance Status |
|------|-------|---------|-------------------|
| Alice Anderson | alice1@demo.marketplace.com | United States | ✅ Approved |
| Bob Brown | bob2@demo.marketplace.com | United Kingdom | ✅ Approved |
| Charlie Chen | charlie3@demo.marketplace.com | Germany | ✅ Approved |
| Diana Davis | diana4@demo.marketplace.com | France | ✅ Approved |
| Edward Evans | edward5@demo.marketplace.com | Japan | ✅ Approved |
| ... | ... | ... | ... |
| Teresa Johnson | teresa20@demo.marketplace.com | Netherlands | ✅ Approved |

**Each user has:**
- Unique Solana wallet address (Devnet)
- Full KYC verification (APPROVED)
- AML screening (LOW risk)
- Sanctions screening (CLEAR)
- Jurisdiction verification (APPROVED)

### 🏢 Demo Assets (5 Total)

#### 1. Luxury Yacht - Mediterranean Dream
- **Type**: Yacht
- **Location**: Monaco Marina, Monaco
- **Total Value**: $5,000,000
- **Total Fractions**: 10,000
- **Price per Fraction**: $500
- **Owners**: 10 users
- **Description**: 85-foot luxury yacht with 4 cabins, modern amenities

#### 2. Commercial Building - Downtown Manhattan
- **Type**: Commercial Real Estate
- **Location**: New York, NY, USA
- **Total Value**: $25,000,000
- **Total Fractions**: 50,000
- **Price per Fraction**: $500
- **Owners**: 15 users
- **Description**: 12-story office building with retail ground floor

#### 3. Cargo Ship - Pacific Trader
- **Type**: Cargo Vessel
- **Location**: Port of Singapore
- **Total Value**: $15,000,000
- **Total Fractions**: 30,000
- **Price per Fraction**: $500
- **Owners**: 12 users
- **Description**: Container ship with 2,500 TEU capacity

#### 4. Luxury Resort - Maldives Paradise
- **Type**: Hospitality
- **Location**: Maldives
- **Total Value**: $35,000,000
- **Total Fractions**: 70,000
- **Price per Fraction**: $500
- **Owners**: 18 users
- **Description**: 50-villa luxury resort with private beaches

#### 5. Private Jet - Gulfstream G650
- **Type**: Aircraft
- **Location**: London Luton Airport, UK
- **Total Value**: $65,000,000
- **Total Fractions**: 130,000
- **Price per Fraction**: $500
- **Owners**: 20 users (all users)
- **Description**: Long-range business jet with luxury interior

**Total Portfolio Value**: $145,000,000

---

## Ownership Distribution

### Distribution Strategy

Ownership is distributed to simulate realistic market conditions:

1. **Yacht**: 10 owners with varying stakes (600-2,000 fractions each)
2. **Commercial Building**: 15 owners (2,000-5,000 fractions each)
3. **Cargo Ship**: 12 owners (2,000-4,000 fractions each)
4. **Resort**: 18 owners (2,000-6,000 fractions each)
5. **Private Jet**: All 20 users (4,000-10,000 fractions each)

### Sample Ownership Records

```
Alice Anderson:
  - Yacht: 2,000 fractions ($1,000,000)
  - Commercial Building: 5,000 fractions ($2,500,000)
  - Private Jet: 10,000 fractions ($5,000,000)
  Total Investment: $8,500,000

Bob Brown:
  - Yacht: 1,500 fractions ($750,000)
  - Cargo Ship: 4,000 fractions ($2,000,000)
  - Resort: 6,000 fractions ($3,000,000)
  Total Investment: $5,750,000
```

---

## Compliance & Regulations

### Compliance Checks Implemented

All demo users have passed the following compliance checks:

#### 1. KYC (Know Your Customer)
- **Status**: APPROVED
- **Verification Level**: Full
- **Documents**: Verified
- **Applicant ID**: Generated for each user
- **Verified Date**: 60 days ago

#### 2. AML (Anti-Money Laundering)
- **Status**: APPROVED
- **Risk Level**: LOW
- **Screening Date**: 55 days ago
- **Adverse Findings**: None

#### 3. Sanctions Screening
- **Status**: APPROVED
- **Lists Checked**: OFAC, UN, EU
- **Matches Found**: None
- **Screening Date**: 50 days ago

#### 4. Jurisdiction Verification
- **Status**: APPROVED
- **Allowed Countries**: All demo user countries are approved
- **Restricted Countries**: None in demo data

### Transfer Restrictions

The platform enforces:
- Minimum holding period (if configured)
- Accredited investor requirements for high-value assets
- Geographic restrictions based on jurisdiction
- Sanctions screening for all transactions

---

## Blockchain Tracking

### Solana Devnet Integration

All transactions are tracked on Solana Devnet:

#### Transaction Types Tracked:
1. **Initial Purchase**: Platform → User
2. **Secondary Market Sale**: User → User
3. **Ownership Transfer**: User → User
4. **Fraction Lock**: For governance voting
5. **Revenue Distribution**: Asset → Owners

#### Transaction Data Recorded:
- Transaction hash (Solana signature)
- From address (wallet)
- To address (wallet)
- Asset ID
- Number of fractions
- Price paid
- Timestamp
- Compliance status
- Gas fees

### Viewing Transactions

After seeding, you can view transactions:

1. **In the Frontend**:
   - Navigate to http://localhost:3000/portfolio
   - View your ownership history
   - See transaction details

2. **In the Database**:
   ```sql
   SELECT * FROM ownership_records ORDER BY created_at DESC;
   ```

3. **On Solana Explorer**:
   - Visit https://explorer.solana.com/?cluster=devnet
   - Search for transaction hashes
   - View on-chain data

---

## Testing Scenarios

### Scenario 1: View User Portfolio

1. Open frontend: http://localhost:3000
2. Connect wallet (use demo user wallet address)
3. Navigate to Portfolio page
4. View owned assets and fractions

### Scenario 2: Secondary Market Trading

1. Navigate to Market page
2. View available sell orders
3. Create a buy order
4. System checks compliance
5. Transaction recorded on blockchain

### Scenario 3: Governance Voting

1. Navigate to Governance page
2. View active proposals
3. Cast vote (voting power based on ownership)
4. Fractions locked during voting period

### Scenario 4: Revenue Distribution

1. Asset generates revenue
2. System calculates distribution per fraction
3. Revenue distributed to all owners
4. Transaction recorded on blockchain

### Scenario 5: Compliance Verification

1. User attempts transaction
2. System checks KYC status
3. System checks AML screening
4. System checks sanctions list
5. System verifies jurisdiction
6. Transaction approved/rejected

---

## Verification Queries

### Check Seeded Data

```sql
-- Count demo users
SELECT COUNT(*) as total_users 
FROM users 
WHERE email LIKE '%@demo.marketplace.com';

-- Count assets
SELECT COUNT(*) as total_assets 
FROM assets 
WHERE status = 'active';

-- View ownership distribution
SELECT 
    a.name,
    COUNT(o.id) as num_owners,
    SUM(o.fractions_owned) as total_fractions,
    SUM(o.purchase_price) as total_value
FROM assets a
LEFT JOIN ownership_records o ON a.id = o.asset_id
GROUP BY a.id, a.name
ORDER BY total_value DESC;

-- View top investors
SELECT 
    u.full_name,
    u.country,
    COUNT(o.id) as num_assets,
    SUM(o.purchase_price) as total_invested
FROM users u
JOIN ownership_records o ON u.id = o.user_id
WHERE u.email LIKE '%@demo.marketplace.com'
GROUP BY u.id, u.full_name, u.country
ORDER BY total_invested DESC
LIMIT 10;

-- Check compliance status
SELECT 
    record_type,
    COUNT(*) as total,
    COUNT(CASE WHEN data->>'status' = 'APPROVED' THEN 1 END) as approved
FROM compliance_records
WHERE user_id IN (
    SELECT id FROM users WHERE email LIKE '%@demo.marketplace.com'
)
GROUP BY record_type;
```

---

## Cleanup

### Remove Demo Data

To remove all demo data from the database:

```sql
BEGIN;

-- Delete ownership records
DELETE FROM ownership_records 
WHERE user_id IN (
    SELECT id FROM users WHERE email LIKE '%@demo.marketplace.com'
);

-- Delete compliance records
DELETE FROM compliance_records 
WHERE user_id IN (
    SELECT id FROM users WHERE email LIKE '%@demo.marketplace.com'
);

-- Delete assets
DELETE FROM assets 
WHERE name IN (
    'Luxury Yacht - Mediterranean Dream',
    'Commercial Building - Downtown Manhattan',
    'Cargo Ship - Pacific Trader',
    'Luxury Resort - Maldives Paradise',
    'Private Jet - Gulfstream G650'
);

-- Delete users
DELETE FROM users 
WHERE email LIKE '%@demo.marketplace.com';

COMMIT;
```

---

## Troubleshooting

### Issue: Database Connection Failed

**Solution**:
1. Check if PostgreSQL is running
2. Verify connection parameters in script
3. Ensure database exists: `co_ownership_marketplace`
4. Check credentials (default: postgres/postgres)

### Issue: Backend Not Running

**Solution**:
```powershell
cd backend
cargo run --release
```

### Issue: Seeding Script Fails

**Solution**:
1. Check database schema is up to date
2. Run migrations: `sqlx migrate run`
3. Verify no conflicting data exists
4. Check script permissions

### Issue: Transactions Not Showing

**Solution**:
1. Refresh frontend page
2. Check backend logs for errors
3. Verify database records were created
4. Check Solana RPC connection

---

## Next Steps

After seeding demo data:

1. ✅ **Test the Frontend**: Browse assets, view portfolios
2. ✅ **Test Transactions**: Create buy/sell orders
3. ✅ **Test Governance**: Create proposals, vote
4. ✅ **Test Compliance**: Verify all checks pass
5. ✅ **Test Blockchain**: View transactions on Solana Explorer
6. ✅ **Generate Reports**: Export transaction history

---

## Support

For issues or questions:
- Check `PLATFORM_RUNNING_STATUS.md` for service status
- Review `COMPREHENSIVE_SYSTEM_TEST_REPORT.md` for system details
- Check backend logs for errors
- Verify database connectivity

---

**Demo data is ready for comprehensive testing on Solana Devnet!** 🚀
