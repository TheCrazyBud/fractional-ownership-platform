# Database Migrations

This directory contains SQL migration files for the Co-Ownership Marketplace platform.

## Migration Files

### 20240101000000_initial_schema.sql

Creates the initial database schema with all required tables:

#### Core Tables
- **users**: User accounts with KYC status and jurisdiction information
- **wallet_addresses**: Blockchain wallet addresses linked to users
- **assets**: Asset listings with valuation and verification status
- **ownership_records**: Tracks fractional ownership of assets

#### Transaction Tables
- **payments**: Multi-chain payment records with finality tracking
- **proposals**: Governance proposals for asset management
- **votes**: Voting records for governance proposals

#### Financial Tables
- **revenue_distributions**: Revenue distribution events for assets
- **compliance_records**: KYC/AML and regulatory compliance data

## Running Migrations

### Prerequisites

1. PostgreSQL 16+ installed and running
2. sqlx-cli installed: `cargo install sqlx-cli --no-default-features --features postgres`
3. Database URL configured in `.env` file

### Commands

```bash
# Create the database (first time only)
cd backend
sqlx database create

# Run all pending migrations
sqlx migrate run

# Revert the last migration
sqlx migrate revert

# Check migration status
sqlx migrate info
```

### Using Make

```bash
# Run migrations
make migrate

# Reset database (drops and recreates)
make db-reset
```

## Migration Naming Convention

Migrations follow the format: `YYYYMMDDHHMMSS_description.sql`

Example: `20240101000000_initial_schema.sql`

## Indexes

The initial schema includes performance-optimized indexes:

- **users**: email, kyc_status
- **wallet_addresses**: user_id, address
- **assets**: asset_type, verification_status, contract_address
- **ownership_records**: asset_id, owner_address, composite (asset_id, owner_address)
- **payments**: user_id, asset_id, status, tx_hash
- **proposals**: asset_id, status, voting_end_time
- **votes**: proposal_id, voter_address
- **revenue_distributions**: asset_id, status
- **compliance_records**: user_id, record_type, expires_at

## Foreign Key Relationships

- wallet_addresses → users (ON DELETE CASCADE)
- ownership_records → assets (ON DELETE CASCADE)
- payments → users, assets
- proposals → assets (ON DELETE CASCADE)
- votes → proposals (ON DELETE CASCADE)
- revenue_distributions → assets (ON DELETE CASCADE)
- compliance_records → users (ON DELETE CASCADE)

## Data Types

- **UUID**: Primary keys using `gen_random_uuid()`
- **DECIMAL**: Financial amounts with appropriate precision
- **JSONB**: Flexible data storage for price snapshots and compliance data
- **TIMESTAMP**: All timestamps with timezone support
- **VARCHAR**: String fields with appropriate length limits

## Notes

- The `uuid-ossp` extension is required for UUID generation
- All tables use `IF NOT EXISTS` for idempotent migrations
- Timestamps use `NOW()` for default values
- Foreign keys include appropriate CASCADE rules for data integrity
