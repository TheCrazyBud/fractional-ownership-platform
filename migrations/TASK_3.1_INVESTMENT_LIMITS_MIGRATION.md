# Task 3.1: Investment Limits Database Migration

## Overview

This document describes the database migration for investment limits enforcement, implementing SEC-mandated investment restrictions for non-accredited investors under Regulation A Tier 2 and Regulation Crowdfunding (Reg CF) exemptions.

## Migration File

**File**: `20260207000000_add_investment_limits.sql`

**Created**: February 7, 2026

**Phase**: Phase 1 - Critical Compliance (Investment Limits Enforcement)

## Requirements Addressed

This migration implements the database schema required for **Requirement 3: Investment Limits Enforcement**:

- **3.1**: Enforce 10% of annual income or net worth limit for non-accredited investors under Reg A Tier 2
- **3.2**: Enforce $2,500 or 5% limit for Reg CF investors with income/net worth below $124K
- **3.3**: Enforce 10% limit for Reg CF investors with income/net worth above $124K
- **3.4**: Track aggregate investments per investor per 12-month period
- **3.5**: Reject transactions that would exceed limits
- **3.6**: Provide pre-purchase eligibility checking showing remaining investment capacity

## Tables Created

### 1. `investment_limits`

Stores calculated investment limits for each user based on their financial information and the exemption type.

**Purpose**: 
- Calculate and store investment limits per SEC regulations
- Support different exemption types with different calculation rules
- Track 12-month rolling periods for limit enforcement

**Key Columns**:
- `user_id`: Reference to the investor
- `exemption_type`: Type of securities exemption (REG_A_TIER_2, REG_CF, etc.)
- `annual_income`: User's annual income (used in limit calculations)
- `net_worth`: User's net worth excluding primary residence (used in limit calculations)
- `calculated_limit`: The maximum amount the user can invest under this exemption
- `period_start` / `period_end`: 12-month rolling period for tracking

**Constraints**:
- Unique constraint on (user_id, exemption_type, period_start) - one limit per user per exemption per period
- Check constraints ensuring non-negative financial values
- Check constraint ensuring period_end > period_start

**Indexes**:
- `idx_investment_limits_user`: Fast user lookups
- `idx_investment_limits_exemption`: Exemption type queries
- `idx_investment_limits_period`: Period-based queries
- `idx_investment_limits_user_exemption`: Composite index for most common query pattern

### 2. `investment_limit_tracking`

Records every investment made by users to track aggregate amounts against their limits.

**Purpose**:
- Maintain audit trail of all investments
- Calculate cumulative investment amounts
- Support compliance reporting
- Enable limit enforcement checks

**Key Columns**:
- `user_id`: Reference to the investor
- `asset_id`: Reference to the asset being invested in
- `exemption_id`: Reference to the securities exemption being used
- `investment_amount`: Amount of this specific investment
- `cumulative_amount`: Running total of investments in the period
- `limit_at_time`: The limit that was in effect (for audit purposes)
- `within_limit`: Whether this investment was within the allowed limit
- `investment_date`: When the investment was made

**Constraints**:
- Check constraints ensuring positive investment amounts
- Check constraint ensuring cumulative_amount >= investment_amount
- Foreign key constraints to users, assets, and securities_exemptions tables

**Indexes**:
- `idx_investment_tracking_user`: Fast user lookups
- `idx_investment_tracking_asset`: Asset-based queries
- `idx_investment_tracking_exemption`: Exemption-based queries
- `idx_investment_tracking_date`: Date-based queries
- `idx_investment_tracking_user_date`: Composite index for aggregate calculations
- `idx_investment_tracking_user_exemption`: User + exemption queries
- `idx_investment_tracking_within_limit`: Partial index for compliance reporting (over-limit investments)

## Investment Limit Calculation Rules

### Reg A Tier 2 (Requirement 3.1)

**For Non-Accredited Investors**:
```
Limit = 10% × MAX(annual_income, net_worth)
```

**For Accredited Investors**:
```
Limit = UNLIMITED (no restriction)
```

**Example**:
- Annual Income: $100,000
- Net Worth: $150,000
- Limit: 10% × $150,000 = **$15,000**

### Reg CF - Low Income/Net Worth (Requirement 3.2)

**When BOTH annual_income < $124,000 AND net_worth < $124,000**:
```
Limit = MAX($2,500, 5% × MIN(annual_income, net_worth))
```

**Example 1** (Very Low Income):
- Annual Income: $30,000
- Net Worth: $20,000
- Calculation: MAX($2,500, 5% × $20,000) = MAX($2,500, $1,000) = **$2,500**

**Example 2** (Moderate Income):
- Annual Income: $80,000
- Net Worth: $60,000
- Calculation: MAX($2,500, 5% × $60,000) = MAX($2,500, $3,000) = **$3,000**

### Reg CF - High Income/Net Worth (Requirement 3.3)

**When BOTH annual_income ≥ $124,000 AND net_worth ≥ $124,000**:
```
Limit = 10% × MIN(annual_income, net_worth)
```

**Example**:
- Annual Income: $200,000
- Net Worth: $150,000
- Limit: 10% × $150,000 = **$15,000**

## Usage Examples

### Example 1: Calculate and Store Investment Limit

```sql
-- Calculate Reg A Tier 2 limit for non-accredited investor
INSERT INTO investment_limits (
    user_id,
    exemption_type,
    annual_income,
    net_worth,
    calculated_limit,
    period_start,
    period_end
) VALUES (
    '123e4567-e89b-12d3-a456-426614174000',
    'REG_A_TIER_2',
    100000.00,
    150000.00,
    15000.00, -- 10% of $150,000 (greater of income/net worth)
    '2026-01-01',
    '2026-12-31'
);
```

### Example 2: Record Investment and Track Cumulative Amount

```sql
-- Record a $5,000 investment
INSERT INTO investment_limit_tracking (
    user_id,
    asset_id,
    exemption_id,
    investment_amount,
    cumulative_amount,
    limit_at_time,
    within_limit,
    investment_date
) VALUES (
    '123e4567-e89b-12d3-a456-426614174000',
    '789e4567-e89b-12d3-a456-426614174000',
    '456e4567-e89b-12d3-a456-426614174000',
    5000.00,
    5000.00, -- First investment, so cumulative = investment amount
    15000.00,
    true, -- $5,000 < $15,000 limit
    NOW()
);
```

### Example 3: Check Remaining Investment Capacity

```sql
-- Get user's remaining capacity for Reg A Tier 2
SELECT 
    il.calculated_limit,
    COALESCE(SUM(ilt.investment_amount), 0) as total_invested,
    il.calculated_limit - COALESCE(SUM(ilt.investment_amount), 0) as remaining_capacity
FROM investment_limits il
LEFT JOIN investment_limit_tracking ilt 
    ON ilt.user_id = il.user_id 
    AND ilt.investment_date BETWEEN il.period_start AND il.period_end
WHERE il.user_id = '123e4567-e89b-12d3-a456-426614174000'
    AND il.exemption_type = 'REG_A_TIER_2'
    AND il.period_start <= CURRENT_DATE
    AND il.period_end >= CURRENT_DATE
GROUP BY il.id, il.calculated_limit;
```

### Example 4: Find All Over-Limit Investments (Compliance Audit)

```sql
-- Find any investments that exceeded limits (should be empty in production)
SELECT 
    ilt.id,
    ilt.user_id,
    ilt.asset_id,
    ilt.investment_amount,
    ilt.cumulative_amount,
    ilt.limit_at_time,
    ilt.investment_date
FROM investment_limit_tracking ilt
WHERE ilt.within_limit = false
ORDER BY ilt.investment_date DESC;
```

## Migration Verification

After running the migration, verify successful creation:

### 1. Verify Tables Exist

```sql
SELECT table_name 
FROM information_schema.tables 
WHERE table_schema = 'public'
    AND table_name IN ('investment_limits', 'investment_limit_tracking');
```

**Expected Output**: 2 rows (both tables)

### 2. Verify Indexes Exist

```sql
SELECT 
    tablename,
    indexname,
    indexdef
FROM pg_indexes 
WHERE tablename IN ('investment_limits', 'investment_limit_tracking')
ORDER BY tablename, indexname;
```

**Expected Output**: 13 indexes total
- 5 indexes on `investment_limits`
- 8 indexes on `investment_limit_tracking`

### 3. Verify Constraints

```sql
SELECT 
    tc.table_name,
    tc.constraint_name,
    tc.constraint_type,
    cc.check_clause
FROM information_schema.table_constraints tc
LEFT JOIN information_schema.check_constraints cc 
    ON tc.constraint_name = cc.constraint_name
WHERE tc.table_name IN ('investment_limits', 'investment_limit_tracking')
ORDER BY tc.table_name, tc.constraint_type, tc.constraint_name;
```

**Expected Constraints**:

**investment_limits**:
- PRIMARY KEY: `investment_limits_pkey`
- FOREIGN KEY: `investment_limits_user_id_fkey`
- UNIQUE: `investment_limits_user_id_exemption_type_period_start_key`
- CHECK: `valid_period` (period_end > period_start)
- CHECK: `non_negative_income` (annual_income >= 0)
- CHECK: `non_negative_net_worth` (net_worth >= 0)
- CHECK: `non_negative_limit` (calculated_limit >= 0)

**investment_limit_tracking**:
- PRIMARY KEY: `investment_limit_tracking_pkey`
- FOREIGN KEY: `investment_limit_tracking_user_id_fkey`
- FOREIGN KEY: `investment_limit_tracking_asset_id_fkey`
- FOREIGN KEY: `investment_limit_tracking_exemption_id_fkey`
- CHECK: `positive_investment_amount` (investment_amount > 0)
- CHECK: `non_negative_cumulative` (cumulative_amount >= 0)
- CHECK: `non_negative_limit_at_time` (limit_at_time >= 0)
- CHECK: `valid_cumulative` (cumulative_amount >= investment_amount)

### 4. Verify Table Comments

```sql
SELECT 
    c.table_name,
    c.column_name,
    pgd.description
FROM pg_catalog.pg_statio_all_tables st
INNER JOIN pg_catalog.pg_description pgd ON pgd.objoid = st.relid
INNER JOIN information_schema.columns c ON (
    pgd.objsubid = c.ordinal_position
    AND c.table_schema = st.schemaname
    AND c.table_name = st.relname
)
WHERE c.table_name IN ('investment_limits', 'investment_limit_tracking')
ORDER BY c.table_name, c.ordinal_position;
```

## Rollback Instructions

If you need to rollback this migration:

```sql
-- WARNING: This will permanently delete all investment limit data
-- Ensure you have a backup before proceeding

DROP TABLE IF EXISTS investment_limit_tracking CASCADE;
DROP TABLE IF EXISTS investment_limits CASCADE;
```

**Note**: The `CASCADE` option will also drop any dependent objects (views, foreign keys, etc.).

## Performance Considerations

### Index Strategy

The migration creates strategic indexes to optimize common query patterns:

1. **User Lookups**: Most queries filter by `user_id`, so single-column indexes on `user_id` are created for both tables.

2. **Date Range Queries**: Calculating aggregate investments requires filtering by date ranges, so indexes on `investment_date` and `period_start`/`period_end` are created.

3. **Composite Indexes**: The most common query pattern (user + exemption type) gets a composite index for optimal performance.

4. **Partial Index**: A partial index on `within_limit = false` optimizes compliance audits looking for over-limit investments.

### Query Optimization Tips

1. **Always filter by user_id first**: This uses the most selective index.

2. **Use date ranges efficiently**: Filter by `investment_date BETWEEN period_start AND period_end` to use the date indexes.

3. **Avoid SELECT ***: Only select the columns you need to reduce I/O.

4. **Use EXPLAIN ANALYZE**: Before deploying queries to production, use `EXPLAIN ANALYZE` to verify index usage.

### Expected Query Performance

With proper indexing:
- User limit lookup: < 1ms
- Aggregate calculation: < 5ms (for typical user with < 100 investments)
- Compliance audit queries: < 100ms (for full table scan with partial index)

## Integration with Application Code

This migration supports the following service methods (to be implemented in Task 3.2):

### InvestmentLimitsService Methods

```rust
// Calculate investment limit based on exemption type and financial info
pub async fn calculate_investment_limit(
    &self,
    user_id: Uuid,
    exemption_type: ExemptionType,
    annual_income: Option<Decimal>,
    net_worth: Option<Decimal>,
) -> Result<Decimal, AppError>;

// Check if investment is within limits
pub async fn check_investment_eligibility(
    &self,
    user_id: Uuid,
    asset_id: Uuid,
    amount: Decimal,
) -> Result<EligibilityResult, AppError>;

// Get remaining investment capacity
pub async fn get_remaining_capacity(
    &self,
    user_id: Uuid,
    exemption_type: ExemptionType,
) -> Result<Decimal, AppError>;

// Record investment for limit tracking
pub async fn record_investment(
    &self,
    user_id: Uuid,
    asset_id: Uuid,
    exemption_id: Uuid,
    amount: Decimal,
) -> Result<(), AppError>;

// Get investment history for period
pub async fn get_investment_history(
    &self,
    user_id: Uuid,
    period_start: DateTime<Utc>,
    period_end: DateTime<Utc>,
) -> Result<Vec<InvestmentRecord>, AppError>;
```

## Compliance Notes

### SEC Regulatory Requirements

This migration implements database support for:

1. **Regulation A Tier 2** (17 CFR § 230.251):
   - Non-accredited investors limited to 10% of greater of annual income or net worth
   - Accredited investors have no limit

2. **Regulation Crowdfunding** (17 CFR § 227.100):
   - Complex tiered limits based on $124,000 threshold
   - Minimum $2,500 limit for low-income investors
   - 12-month aggregate tracking required

### Audit Trail Requirements

The `investment_limit_tracking` table provides a complete audit trail:
- Every investment is recorded with timestamp
- Cumulative amounts are tracked
- Limit at time of investment is preserved
- Over-limit investments are flagged (should never occur in production)

### Data Retention

Investment limit data should be retained for:
- **Active periods**: Indefinitely (required for ongoing compliance)
- **Historical periods**: Minimum 5 years (SEC record-keeping requirements)
- **Audit trail**: Minimum 7 years (IRS requirements)

## Next Steps

After this migration is applied:

1. **Task 3.2**: Implement `InvestmentLimitsService` with limit calculation logic
2. **Task 3.3**: Integrate limits checking into payment flow
3. **Task 3.4-3.6**: Write comprehensive unit tests for limit calculations and tracking

## References

- **Requirements Document**: `.kiro/specs/production-readiness/requirements.md` (Requirement 3)
- **Design Document**: `.kiro/specs/production-readiness/design.md` (Section 3: Investment Limits Enforcement)
- **Tasks Document**: `.kiro/specs/production-readiness/tasks.md` (Task 3.1)
- **SEC Regulation A**: [17 CFR § 230.251](https://www.ecfr.gov/current/title-17/chapter-II/part-230/subject-group-ECFR6e12a41c13dbac5/section-230.251)
- **SEC Regulation Crowdfunding**: [17 CFR § 227.100](https://www.ecfr.gov/current/title-17/chapter-II/part-227)

## Migration Status

- [x] Migration file created: `20260207000000_add_investment_limits.sql`
- [x] Documentation created: `TASK_3.1_INVESTMENT_LIMITS_MIGRATION.md`
- [ ] Migration applied to development database
- [ ] Migration verified with test queries
- [ ] Migration applied to staging database
- [ ] Migration applied to production database

---

**Created**: February 7, 2026  
**Author**: AI Assistant  
**Task**: 3.1 Create database migration for investment limits  
**Phase**: Phase 1 - Critical Compliance
