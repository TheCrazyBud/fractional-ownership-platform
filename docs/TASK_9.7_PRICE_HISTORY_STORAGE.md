# Task 9.7: Price History Storage Implementation

## Overview

This document describes the implementation of price history storage for the Co-Ownership Marketplace Platform's oracle service. The price history feature provides a complete audit trail of all oracle price queries, enabling dispute resolution, compliance auditing, and price analysis.

## Requirements

**Requirement 10.7**: THE Platform SHALL maintain price history for audit and dispute resolution

## Implementation Summary

### 1. Database Schema

Created migration `20260127004000_create_price_history.sql` with the following table:

```sql
CREATE TABLE price_history (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    currency_pair VARCHAR(20) NOT NULL,
    price DECIMAL(30, 18) NOT NULL,
    source VARCHAR(100) NOT NULL,
    queried_at TIMESTAMP NOT NULL DEFAULT NOW(),
    aggregation_id UUID,
    median_price DECIMAL(30, 18),
    divergence_percentage DECIMAL(10, 6),
    requires_manual_review BOOLEAN DEFAULT false,
    payment_id VARCHAR(255),
    metadata JSONB,
    created_at TIMESTAMP NOT NULL DEFAULT NOW()
);
```

**Key Features:**
- Stores individual price queries from each oracle source
- Groups related queries using `aggregation_id` for multi-oracle aggregations
- Tracks median price and divergence for aggregated queries
- Flags queries requiring manual review (divergence > 5%)
- Links price queries to specific payments via `payment_id`
- Supports flexible metadata storage via JSONB column

**Indexes:**
- `idx_price_history_currency_pair` - Fast filtering by currency pair
- `idx_price_history_source` - Fast filtering by oracle source
- `idx_price_history_queried_at` - Fast time-based queries (DESC order)
- `idx_price_history_aggregation_id` - Fast aggregation lookups
- `idx_price_history_payment_id` - Fast payment-related queries
- `idx_price_history_manual_review` - Fast filtering of flagged queries

### 2. Data Models

Created `backend/src/models/price_history.rs` with the following models:

#### PriceHistory
Main model representing a stored price query:
- `id` - Unique identifier
- `currency_pair` - e.g., "BTC/USD", "ETH/USD", "SOL/USD"
- `price` - Price value in USD with high precision (DECIMAL 30,18)
- `source` - Oracle source name (CoinGecko, Binance, Chainlink, etc.)
- `queried_at` - Timestamp when price was queried
- `aggregation_id` - Optional UUID grouping related queries
- `median_price` - Optional median from aggregation
- `divergence_percentage` - Optional divergence from aggregation
- `requires_manual_review` - Flag for >5% divergence
- `payment_id` - Optional link to payment transaction
- `metadata` - Optional JSON metadata
- `created_at` - Record creation timestamp

#### CreatePriceHistory
Request model for creating new price history records with all optional fields.

#### PriceHistoryQuery
Query parameters for filtering price history:
- Filter by currency pair, source, aggregation ID, payment ID
- Filter by manual review flag
- Time range filtering (start_date, end_date)
- Pagination support (limit, offset)

#### PriceStatistics
Aggregated statistics for a currency pair over a time period:
- Average, minimum, maximum prices
- Query count
- Period start and end dates

### 3. Repository Layer

Created `backend/src/repositories/price_history.rs` with comprehensive database operations:

#### Core Operations
- `create()` - Store a single price query
- `create_batch()` - Store multiple queries in a transaction (for aggregations)
- `find()` - Query with flexible filtering
- `find_by_id()` - Get specific record by ID

#### Specialized Queries
- `find_by_aggregation()` - Get all prices for an aggregation
- `find_by_payment()` - Get all prices for a payment
- `find_requiring_review()` - Get flagged queries needing manual review
- `get_latest_price()` - Get most recent price for a currency pair
- `get_statistics()` - Calculate price statistics over a time period

#### Maintenance
- `delete_old_records()` - Clean up old records per retention policy

### 4. Oracle Service Integration

Updated `backend/src/services/oracle.rs` to automatically store price history:

#### New Methods
- `new_with_history()` - Constructor accepting price history repository
- `store_price_history()` - Store individual price query
- `store_aggregated_price_history()` - Store batch of aggregated queries

#### Integration Points

**Individual Price Queries:**
- `get_current_prices()` - Stores prices from Chainlink, CoinGecko, etc.
- Stores asynchronously to avoid blocking oracle queries
- Failures in history storage don't fail the oracle query

**Aggregated Price Queries:**
- `aggregate_prices()` - Stores all oracle responses with aggregation metadata
- Generates unique `aggregation_id` to group related queries
- Stores median price, divergence percentage, and manual review flag
- Uses batch insert for efficiency

**Async Storage:**
All price history storage is done asynchronously using `tokio::spawn()` to ensure oracle queries remain fast and responsive. Storage failures are logged but don't impact the oracle service.

## Usage Examples

### Storing Price History

```rust
use backend::repositories::price_history::PriceHistoryRepository;
use backend::services::oracle::OracleService;

// Create oracle service with price history
let price_history_repo = PriceHistoryRepository::new(pool.clone());
let oracle = OracleService::new_with_history(
    "https://api.mainnet-beta.solana.com",
    price_history_repo
)?;

// Fetch prices - automatically stores in history
let prices = oracle.get_current_prices().await?;

// Fetch aggregated prices - stores all oracle responses
let btc_aggregated = oracle.get_aggregated_btc_price().await?;
```

### Querying Price History

```rust
use backend::models::price_history::PriceHistoryQuery;
use chrono::{Duration, Utc};

let repo = PriceHistoryRepository::new(pool);

// Get all BTC prices from last 24 hours
let query = PriceHistoryQuery {
    currency_pair: Some("BTC/USD".to_string()),
    start_date: Some(Utc::now() - Duration::hours(24)),
    end_date: Some(Utc::now()),
    ..Default::default()
};
let prices = repo.find(query).await?;

// Get prices requiring manual review
let flagged = repo.find_requiring_review(Some(50)).await?;

// Get prices for a specific payment
let payment_prices = repo.find_by_payment("payment_123").await?;

// Get price statistics
let stats = repo.get_statistics(
    "ETH/USD",
    Utc::now() - Duration::days(7),
    Utc::now()
).await?;
```

### Audit Trail Example

```rust
// For dispute resolution: Get all prices used for a payment
let payment_id = "payment_abc123";
let prices = repo.find_by_payment(payment_id).await?;

for price in prices {
    println!(
        "Source: {}, Price: ${}, Time: {}",
        price.source, price.price, price.queried_at
    );
}

// For compliance: Get all flagged prices
let flagged = repo.find_requiring_review(None).await?;
for price in flagged {
    println!(
        "REVIEW NEEDED: {} from {} - Divergence: {}%",
        price.currency_pair,
        price.source,
        price.divergence_percentage.unwrap_or_default()
    );
}
```

## Benefits

### 1. Audit Trail
- Complete history of all oracle queries
- Timestamps for every price query
- Source attribution for each price
- Enables dispute resolution with verifiable data

### 2. Compliance
- Demonstrates due diligence in price discovery
- Provides evidence for regulatory audits
- Tracks manual review requirements
- Links prices to specific transactions

### 3. Analysis
- Historical price data for trend analysis
- Statistics calculation (avg, min, max)
- Divergence tracking across oracles
- Performance monitoring of oracle sources

### 4. Debugging
- Troubleshoot payment verification issues
- Identify oracle reliability problems
- Track price volatility events
- Analyze aggregation behavior

## Performance Considerations

### Async Storage
- Price history storage is non-blocking
- Uses `tokio::spawn()` for background execution
- Oracle queries remain fast regardless of storage performance
- Storage failures don't impact oracle service availability

### Batch Operations
- Aggregated queries use batch insert
- Single transaction for related prices
- Reduces database round trips
- Maintains data consistency

### Indexing
- Strategic indexes for common query patterns
- Partial indexes for conditional queries
- Descending time index for recent queries
- Optimized for both writes and reads

### Data Retention
- `delete_old_records()` method for cleanup
- Configurable retention policies
- Prevents unbounded table growth
- Maintains compliance requirements (typically 7-10 years)

## Testing

### Unit Tests
The repository includes test stubs for:
- Creating single price records
- Batch insertion
- Querying with filters
- Aggregation queries
- Statistics calculation

Tests are marked with `#[ignore]` and require a test database.

### Integration Testing
To test with a real database:
```bash
# Set up test database
createdb co_ownership_marketplace_test

# Run migrations
sqlx migrate run --database-url postgres://localhost/co_ownership_marketplace_test

# Run tests
cargo test --features test-db -- --ignored
```

## Future Enhancements

### 1. Analytics Dashboard
- Visualize price trends over time
- Compare oracle source reliability
- Track divergence patterns
- Monitor manual review queue

### 2. Alerting
- Real-time alerts for high divergence
- Oracle source failure notifications
- Unusual price movement detection
- Automated escalation for manual review

### 3. Data Export
- CSV/JSON export for external analysis
- Regulatory reporting formats
- Integration with BI tools
- Historical data archival

### 4. Advanced Queries
- Time-series analysis
- Moving averages
- Volatility calculations
- Correlation analysis between sources

## Migration Instructions

### Running the Migration

```bash
# Development
sqlx migrate run --database-url postgres://localhost/co_ownership_marketplace

# Production
sqlx migrate run --database-url $DATABASE_URL
```

### Rollback (if needed)

```bash
sqlx migrate revert --database-url $DATABASE_URL
```

### Verification

```sql
-- Check table exists
\dt price_history

-- Check indexes
\di price_history*

-- Verify structure
\d price_history

-- Test insert
INSERT INTO price_history (currency_pair, price, source)
VALUES ('BTC/USD', 50000.00, 'Test');

-- Test query
SELECT * FROM price_history ORDER BY queried_at DESC LIMIT 10;
```

## Conclusion

The price history storage implementation provides a robust audit trail for all oracle price queries, meeting compliance requirements while enabling powerful analysis and debugging capabilities. The async storage design ensures the oracle service remains performant, while comprehensive indexing supports efficient querying for various use cases.

**Status**: ✅ Implementation Complete
- Database migration created
- Models implemented
- Repository with full CRUD operations
- Oracle service integration
- Documentation complete

**Next Steps**:
- Run database migration in development environment
- Test with real oracle queries
- Implement analytics dashboard (future enhancement)
- Set up data retention policies
