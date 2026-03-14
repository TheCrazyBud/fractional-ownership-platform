# Task 2.2: Rust Data Models and Repositories

## Overview

This document describes the implementation of Rust data models and repository pattern for the Co-Ownership Marketplace Platform.

## Implemented Components

### Data Models (`backend/src/models/`)

All models include:
- Serde serialization/deserialization
- SQLx FromRow derivation for database mapping
- Helper methods for business logic
- Request/Response DTOs

#### 1. User Model (`user.rs`)
- **User**: Core user entity with KYC status and jurisdiction
- **WalletAddress**: Blockchain wallet addresses linked to users
- **KycStatus**: Enum for verification states (Pending, Approved, Rejected, Expired)
- **CreateUserRequest**, **AddWalletRequest**, **UpdateUserRequest**: DTOs

#### 2. Asset Model (`asset.rs`)
- **Asset**: Real-world or digital asset listing
- **AssetType**: Enum (RealEstate, Vehicle, Machinery, Art, Business, Digital)
- **VerificationStatus**: Enum (Pending, InProgress, Verified, Rejected)
- **Location**: Geographic location structure
- **CreateAssetRequest**, **UpdateAssetRequest**, **AssetFilters**: DTOs
- Helper methods: `has_available_fractions()`, `is_verified()`, `calculate_ownership_percentage()`

#### 3. Payment Model (`payment.rs`)
- **Payment**: Multi-chain payment transaction tracking
- **PaymentChain**: Enum (Bitcoin, Ethereum, Solana) with `required_confirmations()` method
- **PaymentStatus**: Enum (Pending, Detected, Confirming, Confirmed, Completed, Insufficient, Expired, Refunded, Failed)
- **CryptoPrices**: Price snapshot at payment time
- **CreatePaymentRequest**, **PaymentAddressResponse**, **PaymentVerification**: DTOs
- Helper methods: `is_expired()`, `has_reached_finality()`, `is_amount_sufficient()`, `needs_more_confirmations()`

#### 4. Proposal Model (`proposal.rs`)
- **Proposal**: Governance proposal for asset decisions
- **ProposalType**: Enum (Maintenance, UsageScheduling, AssetSale, FeeAdjustment, GovernanceChange)
- **ProposalStatus**: Enum (Active, Passed, Rejected, Executed, Cancelled)
- **Vote**: Individual vote on a proposal
- **VoteTally**: Vote counting result
- **CreateProposalRequest**, **CastVoteRequest**: DTOs
- Helper methods: `is_active()`, `has_voting_ended()`, `calculate_tally()`, `can_be_executed()`, `requires_supermajority()`

#### 5. Ownership Model (`ownership.rs`)
- **OwnershipRecord**: Co-owner stakes in assets
- **UpdateOwnershipRequest**: DTO
- **PortfolioAsset**, **Portfolio**: Portfolio aggregation structures
- Helper methods: `is_valid()`, `voting_power()`

#### 6. Revenue Model (`revenue.rs`)
- **RevenueDistribution**: Revenue distribution events
- **DistributionStatus**: Enum (Pending, Processing, Completed, Failed)
- **CreateRevenueDistributionRequest**, **CoOwnerDistribution**: DTOs
- Helper methods: `calculate_distributable_amount()`, `is_completed()`, `is_revenue_sufficient()`

#### 7. Compliance Model (`compliance.rs`)
- **ComplianceRecord**: Regulatory tracking records
- **ComplianceRecordType**: Enum (KycVerification, AmlScreening, AccreditedInvestor, SanctionsCheck, TransactionReport, AuditTrail)
- **RiskLevel**: Enum (Low, Medium, High, Prohibited)
- **AmlResult**, **KycData**: Compliance data structures
- **CreateComplianceRecordRequest**: DTO
- Helper methods: `is_expired()`, `should_be_retained()` (implements 7-year KYC/AML, 10-year audit trail retention)

### Repository Pattern (`backend/src/repositories/`)

All repositories follow consistent patterns:
- Constructor: `new(pool: PgPool)`
- CRUD operations: `create()`, `find_by_id()`, `update()`, `delete()`
- Query methods with filters and pagination
- Transaction support where needed

#### 1. UserRepository (`user.rs`)
- `create()`: Create new user
- `find_by_id()`, `find_by_email()`: Lookup methods
- `update_kyc_status()`, `update_jurisdiction()`, `update_last_login()`: Update operations
- `add_wallet_address()`, `get_wallet_addresses()`, `find_wallet_address()`, `verify_wallet_address()`: Wallet management
- `list()`, `count()`: Pagination support

#### 2. AssetRepository (`asset.rs`)
- `create()`: Create new asset listing
- `find_by_id()`: Lookup by ID
- `update()`: Dynamic update with optional fields
- `update_available_fractions()`, `decrease_available_fractions()`: Fraction management
- `search()`: Complex filtering with AssetFilters
- `list()`, `count()`, `delete()`: Standard operations

#### 3. PaymentRepository (`payment.rs`)
- `create()`: Create payment record
- `find_by_id()`, `find_by_payment_id()`, `find_by_tx_hash()`: Multiple lookup methods
- `update_status()`, `update_transaction()`, `update_confirmations()`: Payment lifecycle updates
- `get_by_user()`, `get_by_asset()`: Relationship queries
- `get_pending()`, `get_expired()`: Status-based queries for monitoring
- `list()`: Pagination support

#### 4. ProposalRepository (`proposal.rs`)
- `create()`: Create governance proposal
- `find_by_id()`: Lookup by ID
- `get_by_asset()`, `get_active()`, `get_needs_tallying()`: Filtered queries
- `update_status()`, `update_vote_tallies()`, `mark_executed()`: Proposal lifecycle
- `create_vote()`, `get_votes()`, `has_voted()`: Vote management
- `list()`: Pagination support

#### 5. OwnershipRepository (`ownership.rs`)
- `upsert()`: Create or update ownership record (handles accumulation)
- `find()`: Find specific ownership record
- `get_by_asset()`, `get_by_owner()`: Relationship queries
- `update()`: Update ownership amounts
- `transfer()`: Atomic transfer between owners (uses transaction)
- `delete()`: Remove ownership record
- `count_owners()`: Count co-owners for an asset

#### 6. RevenueRepository (`revenue.rs`)
- `create()`: Create revenue distribution
- `find_by_id()`: Lookup by ID
- `get_by_asset()`, `get_pending()`: Filtered queries
- `update_status()`, `mark_completed()`: Distribution lifecycle
- `get_total_revenue()`, `get_total_distributed()`: Aggregation queries
- `list()`: Pagination support

#### 7. ComplianceRepository (`compliance.rs`)
- `create()`: Create compliance record
- `find_by_id()`: Lookup by ID
- `get_by_user()`, `get_by_user_and_type()`, `get_latest_by_user_and_type()`: User-specific queries
- `get_expired()`, `get_retainable()`: Retention policy queries
- `delete_old_records()`: Automated cleanup (respects 7/10 year retention)
- `list()`, `count_by_type()`: Pagination and statistics

### Database Module (`repositories/mod.rs`)

- **Database**: Connection pool wrapper
- **Repositories**: Aggregated repository collection
- Provides convenient access to all repositories through a single interface

## Error Handling

All repository methods return `Result<T, AppError>` where:
- `AppError::DatabaseError`: Database operation failures
- `AppError::NotFound`: Entity not found
- `AppError::ValidationError`: Data validation failures

Error types defined in `backend/src/error.rs` with:
- HTTP status code mapping
- JSON error response formatting
- Retry guidance
- Support ID generation

## Key Features

### 1. Type Safety
- Strong typing with Rust enums for all status fields
- SQLx compile-time query verification (when enabled)
- Decimal type for financial calculations (no floating point errors)

### 2. Database Mapping
- Automatic serialization/deserialization with serde
- SQLx FromRow derivation for zero-copy deserialization
- JSON support for complex fields (price_snapshot, compliance data)

### 3. Business Logic
- Helper methods on models for common operations
- Validation logic encapsulated in models
- Percentage calculations using Decimal for precision

### 4. Query Builders
- Dynamic query building in AssetRepository.search()
- Parameterized queries to prevent SQL injection
- Support for complex filters and pagination

### 5. Transaction Support
- Atomic operations in OwnershipRepository.transfer()
- Ensures data consistency for multi-step operations

### 6. Compliance
- Automatic retention policy enforcement
- 7-year retention for KYC/AML records
- 10-year retention for audit trails
- Automated cleanup with `delete_old_records()`

## Dependencies Added

```toml
sqlx = { version = "0.6", features = ["runtime-tokio-rustls", "postgres", "uuid", "chrono", "json"] }
rust_decimal = { version = "1.33", features = ["serde-with-str", "db-postgres"] }
```

## Usage Example

```rust
use backend::repositories::{Database, UserRepository};
use backend::models::user::KycStatus;
use sqlx::PgPool;

// Create database connection
let pool = PgPool::connect(&database_url).await?;
let db = Database::new(pool);

// Get repositories
let repos = db.repositories();

// Create a user
let user = repos.users.create(
    "user@example.com",
    KycStatus::Pending
).await?;

// Find user by email
let found_user = repos.users.find_by_email("user@example.com").await?;

// Update KYC status
let updated_user = repos.users.update_kyc_status(
    user.id,
    KycStatus::Approved
).await?;
```

## Testing

Unit tests should be added in `backend/tests/` to verify:
- Model validation logic
- Repository CRUD operations
- Query builders with various filters
- Transaction atomicity
- Error handling

## Next Steps

1. **Task 2.3**: Write unit tests for data models and repositories
2. **Resolve dependency conflicts**: The sqlx version may need adjustment based on other workspace dependencies
3. **Add database migrations**: Ensure schema matches model definitions
4. **Configure SQLx offline mode**: For compile-time query verification without database connection

## Notes

- All timestamps use `chrono::DateTime<Utc>` for consistency
- UUIDs are used for all primary keys
- Decimal type is used for all financial amounts to avoid floating-point errors
- Enums are stored as VARCHAR in database with SCREAMING_SNAKE_CASE format
- JSON fields use `sqlx(json)` attribute for automatic serialization
- Repository methods are async and use tokio runtime
