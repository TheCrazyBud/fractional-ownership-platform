# Database Setup Guide

This guide explains how to set up and manage the PostgreSQL database for the Co-Ownership Marketplace platform.

## Prerequisites

### Required Software

1. **PostgreSQL 16+**
   - Download from: https://www.postgresql.org/download/
   - Or use Docker: `docker run -d -p 5432:5432 -e POSTGRES_PASSWORD=postgres postgres:16-alpine`

2. **sqlx-cli**
   ```bash
   cargo install sqlx-cli --no-default-features --features postgres
   ```

3. **Environment Configuration**
   - Copy `.env.example` to `.env`
   - Update `DATABASE_URL` with your PostgreSQL connection string

## Database URL Format

```
DATABASE_URL=postgres://username:password@host:port/database_name
```

Example:
```
DATABASE_URL=postgres://postgres:postgres@localhost:5432/co_ownership_marketplace
```

## Quick Start

### Option 1: Using Make (Recommended)

```bash
# Complete database setup (create + migrate + status)
make db-setup

# Run migrations only
make migrate

# Check migration status
make migrate-status

# Revert last migration
make migrate-revert

# Reset database (WARNING: destructive)
make db-reset
```

### Option 2: Using Scripts

**Linux/macOS:**
```bash
# Complete setup
./scripts/migrate.sh setup

# Run migrations
./scripts/migrate.sh run

# Check status
./scripts/migrate.sh status
```

**Windows (PowerShell):**
```powershell
# Complete setup
.\scripts\migrate.ps1 setup

# Run migrations
.\scripts\migrate.ps1 run

# Check status
.\scripts\migrate.ps1 status
```

### Option 3: Using sqlx-cli Directly

```bash
# Navigate to backend directory
cd backend

# Create database
sqlx database create

# Run migrations
sqlx migrate run

# Check status
sqlx migrate info

# Revert last migration
sqlx migrate revert
```

## Database Schema

The initial migration creates the following tables:

### Core Tables

#### users
Stores user account information with KYC status and jurisdiction data.

| Column | Type | Description |
|--------|------|-------------|
| id | UUID | Primary key |
| email | VARCHAR(255) | Unique email address |
| kyc_status | VARCHAR(50) | KYC verification status |
| jurisdiction_country | VARCHAR(2) | ISO country code |
| jurisdiction_state | VARCHAR(50) | State/province |
| created_at | TIMESTAMP | Account creation time |
| updated_at | TIMESTAMP | Last update time |
| last_login_at | TIMESTAMP | Last login time |

#### wallet_addresses
Links blockchain wallet addresses to user accounts.

| Column | Type | Description |
|--------|------|-------------|
| id | UUID | Primary key |
| user_id | UUID | Foreign key to users |
| address | VARCHAR(255) | Wallet address |
| chain | VARCHAR(50) | Blockchain (SOLANA, ETHEREUM, BITCOIN) |
| verified | BOOLEAN | Signature verification status |
| added_at | TIMESTAMP | When address was added |

#### assets
Asset listings available for fractional ownership.

| Column | Type | Description |
|--------|------|-------------|
| id | UUID | Primary key |
| asset_type | VARCHAR(50) | Type (REAL_ESTATE, VEHICLE, etc.) |
| title | VARCHAR(500) | Asset title |
| description | TEXT | Detailed description |
| valuation | DECIMAL(20,2) | Asset valuation in USD |
| location_country | VARCHAR(2) | ISO country code |
| location_state | VARCHAR(50) | State/province |
| location_city | VARCHAR(255) | City |
| fraction_count | INTEGER | Total ownership fractions |
| available_fractions | INTEGER | Fractions available for purchase |
| ownership_contract_address | VARCHAR(255) | Solana program address |
| ownership_chain | VARCHAR(50) | Blockchain for ownership tokens |
| spv_entity_id | VARCHAR(255) | Legal entity identifier |
| verification_status | VARCHAR(50) | Verification status |
| created_at | TIMESTAMP | Listing creation time |
| updated_at | TIMESTAMP | Last update time |

#### ownership_records
Tracks fractional ownership of assets.

| Column | Type | Description |
|--------|------|-------------|
| id | UUID | Primary key |
| asset_id | UUID | Foreign key to assets |
| owner_address | VARCHAR(255) | Wallet address of owner |
| fraction_count | INTEGER | Number of fractions owned |
| ownership_percentage | DECIMAL(10,6) | Percentage of total ownership |
| acquired_at | TIMESTAMP | When ownership was acquired |
| updated_at | TIMESTAMP | Last update time |

### Transaction Tables

#### payments
Multi-chain payment records with finality tracking.

| Column | Type | Description |
|--------|------|-------------|
| id | UUID | Primary key |
| payment_id | VARCHAR(255) | Unique payment identifier |
| user_id | UUID | Foreign key to users |
| asset_id | UUID | Foreign key to assets |
| payment_chain | VARCHAR(50) | Payment blockchain |
| payment_address | VARCHAR(255) | Payment destination address |
| amount_required | DECIMAL(30,18) | Required payment amount |
| amount_paid | DECIMAL(30,18) | Actual amount paid |
| usd_value | DECIMAL(20,2) | USD value of payment |
| tx_hash | VARCHAR(255) | Transaction hash |
| confirmations | INTEGER | Number of confirmations |
| finality_reached | BOOLEAN | Whether finality is reached |
| status | VARCHAR(50) | Payment status |
| price_snapshot | JSONB | Oracle prices at payment time |
| created_at | TIMESTAMP | Payment creation time |
| updated_at | TIMESTAMP | Last update time |
| expires_at | TIMESTAMP | Payment expiration time |

#### proposals
Governance proposals for asset management.

| Column | Type | Description |
|--------|------|-------------|
| id | UUID | Primary key |
| asset_id | UUID | Foreign key to assets |
| proposal_type | VARCHAR(50) | Type of proposal |
| title | VARCHAR(500) | Proposal title |
| description | TEXT | Detailed description |
| proposer_address | VARCHAR(255) | Wallet address of proposer |
| voting_start_time | TIMESTAMP | When voting starts |
| voting_end_time | TIMESTAMP | When voting ends |
| status | VARCHAR(50) | Proposal status |
| votes_for | DECIMAL(20,6) | Total votes in favor |
| votes_against | DECIMAL(20,6) | Total votes against |
| total_voting_power | DECIMAL(20,6) | Total voting power |
| quorum_required | DECIMAL(10,6) | Required quorum percentage |
| execution_data | TEXT | Data for proposal execution |
| executed_at | TIMESTAMP | When proposal was executed |
| created_at | TIMESTAMP | Proposal creation time |

#### votes
Individual votes on governance proposals.

| Column | Type | Description |
|--------|------|-------------|
| id | UUID | Primary key |
| proposal_id | UUID | Foreign key to proposals |
| voter_address | VARCHAR(255) | Wallet address of voter |
| support | BOOLEAN | Vote direction (true=for, false=against) |
| voting_power | DECIMAL(20,6) | Voting power used |
| tx_hash | VARCHAR(255) | On-chain transaction hash |
| voted_at | TIMESTAMP | When vote was cast |

### Financial Tables

#### revenue_distributions
Revenue distribution events for assets.

| Column | Type | Description |
|--------|------|-------------|
| id | UUID | Primary key |
| asset_id | UUID | Foreign key to assets |
| distribution_period | VARCHAR(50) | Period (monthly, quarterly) |
| total_revenue | DECIMAL(20,2) | Total revenue collected |
| total_fees | DECIMAL(20,2) | Total fees deducted |
| distributable_amount | DECIMAL(20,2) | Amount to distribute |
| distribution_token | VARCHAR(50) | Token used for distribution |
| status | VARCHAR(50) | Distribution status |
| distributed_at | TIMESTAMP | When distribution occurred |
| created_at | TIMESTAMP | Record creation time |

#### compliance_records
KYC/AML and regulatory compliance data.

| Column | Type | Description |
|--------|------|-------------|
| id | UUID | Primary key |
| user_id | UUID | Foreign key to users |
| record_type | VARCHAR(50) | Type of compliance record |
| data | JSONB | Compliance data (flexible) |
| created_at | TIMESTAMP | Record creation time |
| expires_at | TIMESTAMP | When record expires |

## Performance Optimization

### Indexes

The schema includes the following indexes for optimal query performance:

- **users**: email, kyc_status
- **wallet_addresses**: user_id, address
- **assets**: asset_type, verification_status, contract_address
- **ownership_records**: asset_id, owner_address, composite (asset_id, owner_address)
- **payments**: user_id, asset_id, status, tx_hash
- **proposals**: asset_id, status, voting_end_time
- **votes**: proposal_id, voter_address
- **revenue_distributions**: asset_id, status
- **compliance_records**: user_id, record_type, expires_at

### Query Optimization Tips

1. **Use indexes**: Queries filtering on indexed columns will be faster
2. **Limit results**: Use `LIMIT` and `OFFSET` for pagination
3. **Avoid SELECT ***: Select only needed columns
4. **Use EXPLAIN**: Analyze query plans with `EXPLAIN ANALYZE`

## Troubleshooting

### Connection Issues

**Error: "connection refused"**
- Ensure PostgreSQL is running: `pg_isready`
- Check DATABASE_URL in .env file
- Verify PostgreSQL is listening on the correct port

**Error: "database does not exist"**
- Run: `cd backend && sqlx database create`

### Migration Issues

**Error: "migration already applied"**
- Check status: `cd backend && sqlx migrate info`
- If needed, revert: `cd backend && sqlx migrate revert`

**Error: "permission denied"**
- Ensure database user has CREATE privileges
- Check PostgreSQL user permissions

### Docker Issues

**PostgreSQL container not starting**
```bash
# Check container logs
docker-compose logs postgres

# Restart container
docker-compose restart postgres

# Reset volume
docker-compose down -v
docker-compose up -d postgres
```

## Backup and Restore

### Backup Database

```bash
# Using pg_dump
pg_dump $DATABASE_URL > backup.sql

# Or with Docker
docker exec co-ownership-postgres pg_dump -U postgres co_ownership_marketplace > backup.sql
```

### Restore Database

```bash
# Using psql
psql $DATABASE_URL < backup.sql

# Or with Docker
docker exec -i co-ownership-postgres psql -U postgres co_ownership_marketplace < backup.sql
```

## Security Best Practices

1. **Use strong passwords**: Never use default passwords in production
2. **Limit access**: Configure PostgreSQL to only accept connections from trusted hosts
3. **Use SSL**: Enable SSL for database connections in production
4. **Regular backups**: Automate database backups
5. **Monitor logs**: Review PostgreSQL logs for suspicious activity
6. **Update regularly**: Keep PostgreSQL updated with security patches

## Production Considerations

### Connection Pooling

The application uses sqlx's built-in connection pooling. Configure in .env:

```
DATABASE_MAX_CONNECTIONS=10
```

### High Availability

For production, consider:
- PostgreSQL replication (primary-replica setup)
- Connection pooling with PgBouncer
- Regular automated backups
- Monitoring with tools like pgAdmin or Datadog

### Scaling

- Use read replicas for read-heavy workloads
- Partition large tables (payments, compliance_records)
- Consider TimescaleDB for time-series data
- Implement caching with Redis for frequently accessed data

## Additional Resources

- [PostgreSQL Documentation](https://www.postgresql.org/docs/)
- [sqlx Documentation](https://docs.rs/sqlx/)
- [Database Design Best Practices](https://www.postgresql.org/docs/current/ddl.html)
