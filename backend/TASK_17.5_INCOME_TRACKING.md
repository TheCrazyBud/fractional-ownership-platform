# Task 17.5: Income Tracking Implementation

## Overview

Implemented comprehensive income tracking functionality that automatically updates when revenue distributions are completed and tracks cumulative income per asset for each co-owner.

## Requirements

- **Requirement 16.5**: Automatically update on revenue distributions, track cumulative income per asset
- **Property 71**: Income Tracking Update - For any revenue distribution to a user, the user's income tracking SHALL be automatically updated to reflect the distribution amount and timestamp

## Implementation

### 1. Repository Layer (`backend/src/repositories/revenue.rs`)

Added the following methods to `RevenueRepository`:

#### `get_cumulative_income_all_assets(owner_address: &str) -> Decimal`
- Returns total income received from all completed distributions across all assets
- Only counts distributions with status = 'COMPLETED'
- Returns ZERO if no distributions found

#### `get_cumulative_income_by_asset(owner_address: &str, asset_id: Uuid) -> Decimal`
- Returns total income received from completed distributions for a specific asset
- Joins `co_owner_distributions` with `revenue_distributions` to filter by asset
- Only counts completed distributions

#### `get_income_by_assets(owner_address: &str) -> Vec<(Uuid, Decimal)>`
- Returns a list of (asset_id, cumulative_income) tuples
- Groups distributions by asset_id
- Ordered by total income descending
- Only includes assets with completed distributions

#### `get_income_history(owner_address: &str) -> Vec<CoOwnerDistribution>`
- Returns all completed distributions with full details
- Includes distribution amounts, timestamps, and transaction hashes
- Ordered by transferred_at descending (most recent first)

#### `get_income_history_by_asset(owner_address: &str, asset_id: Uuid) -> Vec<CoOwnerDistribution>`
- Returns completed distributions for a specific asset
- Includes full distribution details
- Ordered by transferred_at descending

### 2. Service Layer (`backend/src/services/revenue.rs`)

Added the following methods to `RevenueService`:

#### `get_cumulative_income(owner_address: &str) -> Decimal`
- Public API for getting total cumulative income across all assets
- Validates and returns total income received

#### `get_asset_income(owner_address: &str, asset_id: Uuid) -> Decimal`
- Public API for getting cumulative income for a specific asset
- Validates asset exists before querying
- Returns asset-specific income total

#### `get_income_by_assets(owner_address: &str) -> Vec<(Uuid, Decimal)>`
- Public API for getting income breakdown by asset
- Returns map of asset_id to cumulative income

#### `get_income_history(owner_address: &str) -> Vec<CoOwnerDistribution>`
- Public API for getting detailed income history
- Returns all completed distributions with timestamps

#### `get_asset_income_history(owner_address: &str, asset_id: Uuid) -> Vec<CoOwnerDistribution>`
- Public API for getting income history for a specific asset
- Validates asset exists
- Returns asset-specific distribution history

### 3. Automatic Income Tracking

Income tracking is automatically updated through the existing revenue distribution flow:

1. **Revenue Recording** (`record_revenue`): Creates a revenue distribution record
2. **Distribution Processing** (`process_distribution`): Calculates each co-owner's share
3. **Distribution Transfer** (`transfer_distributions`): Transfers funds and updates status to COMPLETED
4. **Income Tracking**: Automatically available through queries on completed distributions

The `co_owner_distributions` table serves as the source of truth for income tracking:
- Each completed distribution is a record of income received
- `transferred_at` timestamp records when income was received
- `tx_hash` provides blockchain proof of transfer
- `distribution_amount` is the exact amount received

## Database Schema

The implementation leverages the existing `co_owner_distributions` table:

```sql
CREATE TABLE co_owner_distributions (
    id UUID PRIMARY KEY,
    distribution_id UUID REFERENCES revenue_distributions(id),
    owner_address VARCHAR(255) NOT NULL,
    ownership_percentage DECIMAL(10, 6) NOT NULL,
    distribution_amount DECIMAL(20, 2) NOT NULL,
    status VARCHAR(50) NOT NULL DEFAULT 'PENDING',
    transferred_at TIMESTAMP,
    tx_hash VARCHAR(255),
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW()
);
```

Key indexes for performance:
- `idx_co_owner_distributions_owner_address` - Fast lookups by owner
- `idx_co_owner_distributions_distribution_id` - Fast joins with revenue_distributions
- `idx_co_owner_distributions_status` - Fast filtering by status

## Testing

Created comprehensive test suite in `backend/tests/income_tracking_test.rs`:

### Test Coverage

1. **test_income_tracking_single_distribution**
   - Tests basic income tracking with one distribution
   - Verifies correct amounts for multiple co-owners
   - Validates income history includes timestamps and tx_hash

2. **test_income_tracking_multiple_distributions**
   - Tests cumulative income across multiple distributions
   - Verifies income accumulates correctly over time
   - Validates history contains all distributions

3. **test_income_tracking_multiple_assets**
   - Tests income tracking across multiple assets
   - Verifies asset-specific income calculations
   - Validates income_by_assets breakdown

4. **test_income_tracking_excludes_pending_distributions**
   - Ensures pending distributions don't count toward income
   - Validates only COMPLETED distributions are included
   - Tests income history excludes pending distributions

5. **test_income_tracking_with_zero_income**
   - Tests behavior with no distributions
   - Verifies zero income returns correctly
   - Validates empty history for new owners

6. **test_property_71_income_tracking_update**
   - **Property 71 Validation**: Income tracking automatically updates on distribution
   - Verifies timestamp is recorded
   - Validates cumulative income updates correctly
   - Tests multiple distributions accumulate properly

7. **test_income_tracking_with_fractional_ownership**
   - Tests income tracking with precise fractional percentages
   - Verifies correct distribution with 33.333333% ownership
   - Validates total distributions equal distributable amount

8. **test_income_tracking_asset_not_found**
   - Tests error handling for non-existent assets
   - Verifies NotFound error is returned

## Property 71 Validation

**Property 71: Income Tracking Update**
> For any revenue distribution to a user, the user's income tracking SHALL be automatically updated to reflect the distribution amount and timestamp.

The implementation satisfies Property 71 through:

1. **Automatic Update**: When a distribution is marked as COMPLETED, it immediately becomes available in income tracking queries
2. **Amount Tracking**: The `distribution_amount` field stores the exact amount received
3. **Timestamp Recording**: The `transferred_at` field records when the distribution was completed
4. **Transaction Proof**: The `tx_hash` field provides blockchain verification

The test `test_property_71_income_tracking_update` specifically validates:
- Initial income is zero
- After distribution completion, income is automatically updated
- Timestamp is recorded
- Distribution amount is correct
- Multiple distributions accumulate properly

## Usage Examples

### Get Total Cumulative Income
```rust
let total_income = revenue_service
    .get_cumulative_income("0xOwnerAddress")
    .await?;
```

### Get Income for Specific Asset
```rust
let asset_income = revenue_service
    .get_asset_income("0xOwnerAddress", asset_id)
    .await?;
```

### Get Income Breakdown by Asset
```rust
let income_by_assets = revenue_service
    .get_income_by_assets("0xOwnerAddress")
    .await?;

for (asset_id, income) in income_by_assets {
    println!("Asset {}: ${}", asset_id, income);
}
```

### Get Income History
```rust
let history = revenue_service
    .get_income_history("0xOwnerAddress")
    .await?;

for distribution in history {
    println!(
        "Received ${} on {} (tx: {})",
        distribution.distribution_amount,
        distribution.transferred_at.unwrap(),
        distribution.tx_hash.unwrap()
    );
}
```

### Get Asset-Specific Income History
```rust
let asset_history = revenue_service
    .get_asset_income_history("0xOwnerAddress", asset_id)
    .await?;
```

## Integration with Portfolio

The income tracking integrates seamlessly with the existing `PortfolioAsset` model:

```rust
// The revenue_received field can be populated from income tracking
let revenue_received = revenue_service
    .get_asset_income(owner_address, asset_id)
    .await?;

let portfolio_asset = PortfolioAsset {
    asset_id,
    asset_title: "Luxury Yacht".to_string(),
    fraction_count: 50,
    ownership_percentage: dec!(50.0),
    current_value_usd: dec!(500000.00),
    purchase_price_usd: dec!(450000.00),
    revenue_received, // From income tracking
    fees_paid: dec!(5000.00),
    roi_percentage: None,
    yield_percentage: None,
    appreciation_percentage: None,
    total_return_usd: None,
}.with_performance_metrics();
```

## Performance Considerations

1. **Indexed Queries**: All income tracking queries use indexed columns (owner_address, status)
2. **Aggregation**: SUM operations are performed at the database level for efficiency
3. **Filtering**: Only COMPLETED distributions are included, reducing result set size
4. **Ordering**: Results are ordered by relevant fields (transferred_at, distribution_amount)

## Future Enhancements

Potential improvements for future iterations:

1. **Caching**: Cache cumulative income values with TTL for frequently accessed data
2. **Pagination**: Add pagination support for income history queries
3. **Date Filtering**: Add date range filters for income history
4. **Tax Reporting**: Generate tax documents based on income history
5. **Income Notifications**: Send notifications when income is received
6. **Income Analytics**: Add charts and visualizations for income trends

## Compliance and Audit

The income tracking implementation supports compliance and audit requirements:

1. **Immutable Records**: Distribution records are never deleted, only status updated
2. **Blockchain Proof**: Each distribution includes tx_hash for verification
3. **Timestamp Tracking**: transferred_at provides exact timing of income receipt
4. **Ownership Percentage**: Records ownership percentage at time of distribution
5. **Audit Trail**: Complete history of all distributions is maintained

## Conclusion

The income tracking implementation provides a robust, automatic system for tracking cumulative income per asset. It integrates seamlessly with the existing revenue distribution system and provides comprehensive querying capabilities for users to view their income history and totals.

The implementation satisfies Requirement 16.5 and Property 71, ensuring that income tracking is automatically updated when revenue distributions are completed and that all distribution amounts and timestamps are accurately recorded.
