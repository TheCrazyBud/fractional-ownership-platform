-- Database Performance Optimization Script
-- Co-Ownership Marketplace Platform
--
-- This script identifies and creates missing indexes, optimizes queries,
-- and tunes database configuration for production performance.

-- ============================================================================
-- PART 1: ANALYZE CURRENT PERFORMANCE
-- ============================================================================

-- Enable pg_stat_statements for query analysis (if not already enabled)
CREATE EXTENSION IF NOT EXISTS pg_stat_statements;

-- View current slow queries
SELECT 
    query,
    calls,
    total_exec_time,
    mean_exec_time,
    max_exec_time,
    stddev_exec_time
FROM pg_stat_statements
WHERE mean_exec_time > 100  -- Queries taking more than 100ms on average
ORDER BY mean_exec_time DESC
LIMIT 20;

-- Check table sizes and bloat
SELECT 
    schemaname,
    tablename,
    pg_size_pretty(pg_total_relation_size(schemaname||'.'||tablename)) AS size,
    pg_size_pretty(pg_relation_size(schemaname||'.'||tablename)) AS table_size,
    pg_size_pretty(pg_total_relation_size(schemaname||'.'||tablename) - pg_relation_size(schemaname||'.'||tablename)) AS index_size
FROM pg_tables
WHERE schemaname = 'public'
ORDER BY pg_total_relation_size(schemaname||'.'||tablename) DESC
LIMIT 20;

-- Check for missing indexes
SELECT 
    schemaname,
    tablename,
    attname,
    n_distinct,
    correlation
FROM pg_stats
WHERE schemaname = 'public'
AND n_distinct > 100
AND correlation < 0.1
ORDER BY n_distinct DESC;

-- Check current connection usage
SELECT 
    count(*) as total_connections,
    count(*) FILTER (WHERE state = 'active') as active,
    count(*) FILTER (WHERE state = 'idle') as idle,
    count(*) FILTER (WHERE state = 'idle in transaction') as idle_in_transaction
FROM pg_stat_activity
WHERE datname = current_database();

-- ============================================================================
-- PART 2: CREATE MISSING INDEXES
-- ============================================================================

-- Investment Limits Tracking Indexes
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_investment_tracking_user_date 
ON investment_limit_tracking(user_id, investment_date DESC);

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_investment_tracking_period 
ON investment_limit_tracking(investment_date) 
WHERE investment_date >= CURRENT_DATE - INTERVAL '12 months';

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_investment_limits_user_exemption 
ON investment_limits(user_id, exemption_type, period_end DESC);

-- Asset Search and Discovery Indexes
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_assets_status_created 
ON assets(status, created_at DESC) 
WHERE status = 'ACTIVE';

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_assets_search 
ON assets USING gin(to_tsvector('english', name || ' ' || description))
WHERE status = 'ACTIVE';

-- Market Order Indexes
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_market_orders_asset_status 
ON market_orders(asset_id, status, created_at DESC)
WHERE status IN ('OPEN', 'PARTIALLY_FILLED');

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_market_orders_user_status 
ON market_orders(user_id, status, created_at DESC);

-- Payment Tracking Indexes
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_payments_user_status 
ON payments(user_id, status, created_at DESC);

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_payments_asset_status 
ON payments(asset_id, status, created_at DESC);

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_payments_blockchain_tx 
ON payments(blockchain_network, transaction_hash)
WHERE status IN ('PENDING', 'CONFIRMING');

-- Governance Proposal Indexes
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_proposals_asset_status 
ON proposals(asset_id, status, created_at DESC);

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_votes_proposal_user 
ON votes(proposal_id, user_id);

-- Compliance and Verification Indexes
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_accredited_verifications_user_status 
ON accredited_investor_verifications(user_id, status, verified_at DESC);

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_accredited_verifications_expiration 
ON accredited_investor_verifications(expiration_date)
WHERE status = 'VERIFIED' AND expiration_date > CURRENT_DATE;

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_kyc_verifications_user_status 
ON kyc_verifications(user_id, status, verified_at DESC);

-- SAR and Suspicious Activity Indexes
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_suspicious_activities_user_status 
ON suspicious_activities(user_id, status, detected_at DESC);

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_suspicious_activities_review 
ON suspicious_activities(status, detected_at DESC)
WHERE status = 'DETECTED';

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_sar_filings_activity 
ON sar_filings(suspicious_activity_id, status);

-- BOI Reporting Indexes
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_beneficial_owners_spv 
ON beneficial_owners(spv_id, ownership_percentage DESC);

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_boi_reports_spv_status 
ON boi_reports(spv_id, status, created_at DESC);

-- Disclosure Document Indexes
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_disclosure_docs_asset_type 
ON disclosure_documents(asset_id, document_type, created_at DESC);

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_disclosure_docs_due_date 
ON disclosure_documents(due_date, status)
WHERE status IN ('DRAFT', 'PENDING_REVIEW') AND due_date IS NOT NULL;

-- Tax Document Indexes
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_tax_documents_user_year 
ON tax_documents(user_id, tax_year, document_type);

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_tax_documents_status 
ON tax_documents(status, tax_year)
WHERE status IN ('DRAFT', 'GENERATED');

-- Revenue Distribution Indexes
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_revenue_records_asset_date 
ON revenue_records(asset_id, record_date DESC);

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_distributions_user_date 
ON distributions(user_id, distribution_date DESC);

-- Booking and Usage Indexes
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_bookings_asset_dates 
ON bookings(asset_id, start_date, end_date)
WHERE status IN ('CONFIRMED', 'PENDING');

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_bookings_user_status 
ON bookings(user_id, status, created_at DESC);

-- Notification Indexes
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_notifications_user_read 
ON notifications(user_id, is_read, created_at DESC);

-- ============================================================================
-- PART 3: OPTIMIZE EXISTING QUERIES
-- ============================================================================

-- Create materialized view for portfolio valuation (expensive calculation)
CREATE MATERIALIZED VIEW IF NOT EXISTS portfolio_valuations AS
SELECT 
    o.user_id,
    o.asset_id,
    o.ownership_percentage,
    a.current_valuation,
    (o.ownership_percentage / 100.0) * a.current_valuation AS user_asset_value,
    o.purchase_price,
    ((o.ownership_percentage / 100.0) * a.current_valuation) - o.purchase_price AS unrealized_gain
FROM ownerships o
JOIN assets a ON o.asset_id = a.id
WHERE o.status = 'ACTIVE'
AND a.status = 'ACTIVE';

CREATE UNIQUE INDEX ON portfolio_valuations(user_id, asset_id);
CREATE INDEX ON portfolio_valuations(user_id);

-- Refresh materialized view (run this periodically via cron job)
-- REFRESH MATERIALIZED VIEW CONCURRENTLY portfolio_valuations;

-- Create function to efficiently calculate investment limits
CREATE OR REPLACE FUNCTION calculate_investment_capacity(
    p_user_id UUID,
    p_exemption_type VARCHAR(50),
    p_period_start DATE DEFAULT CURRENT_DATE - INTERVAL '12 months'
)
RETURNS TABLE(
    calculated_limit DECIMAL(20, 2),
    invested_amount DECIMAL(20, 2),
    remaining_capacity DECIMAL(20, 2)
) AS $$
BEGIN
    RETURN QUERY
    WITH user_limit AS (
        SELECT il.calculated_limit
        FROM investment_limits il
        WHERE il.user_id = p_user_id
        AND il.exemption_type = p_exemption_type
        AND il.period_end >= CURRENT_DATE
        ORDER BY il.created_at DESC
        LIMIT 1
    ),
    invested AS (
        SELECT COALESCE(SUM(ilt.investment_amount), 0) as total_invested
        FROM investment_limit_tracking ilt
        WHERE ilt.user_id = p_user_id
        AND ilt.investment_date >= p_period_start
    )
    SELECT 
        ul.calculated_limit,
        i.total_invested,
        ul.calculated_limit - i.total_invested as remaining
    FROM user_limit ul
    CROSS JOIN invested i;
END;
$$ LANGUAGE plpgsql STABLE;

-- ============================================================================
-- PART 4: DATABASE CONFIGURATION TUNING
-- ============================================================================

-- Increase shared_buffers (25% of RAM for dedicated DB server)
-- ALTER SYSTEM SET shared_buffers = '2GB';

-- Increase effective_cache_size (50-75% of RAM)
-- ALTER SYSTEM SET effective_cache_size = '6GB';

-- Increase work_mem for complex queries
-- ALTER SYSTEM SET work_mem = '16MB';

-- Increase maintenance_work_mem for index creation
-- ALTER SYSTEM SET maintenance_work_mem = '256MB';

-- Enable parallel query execution
-- ALTER SYSTEM SET max_parallel_workers_per_gather = 4;
-- ALTER SYSTEM SET max_parallel_workers = 8;

-- Optimize checkpoint settings
-- ALTER SYSTEM SET checkpoint_completion_target = 0.9;
-- ALTER SYSTEM SET wal_buffers = '16MB';

-- Optimize connection settings
-- ALTER SYSTEM SET max_connections = 200;
-- ALTER SYSTEM SET idle_in_transaction_session_timeout = '5min';

-- Enable query plan caching
-- ALTER SYSTEM SET plan_cache_mode = 'auto';

-- Reload configuration (requires superuser)
-- SELECT pg_reload_conf();

-- ============================================================================
-- PART 5: MAINTENANCE TASKS
-- ============================================================================

-- Analyze all tables to update statistics
ANALYZE;

-- Vacuum to reclaim space and update statistics
VACUUM ANALYZE;

-- Reindex tables with high update frequency (run during maintenance window)
-- REINDEX TABLE CONCURRENTLY investment_limit_tracking;
-- REINDEX TABLE CONCURRENTLY market_orders;
-- REINDEX TABLE CONCURRENTLY payments;

-- ============================================================================
-- PART 6: MONITORING QUERIES
-- ============================================================================

-- Create view for monitoring slow queries
CREATE OR REPLACE VIEW slow_queries AS
SELECT 
    query,
    calls,
    total_exec_time,
    mean_exec_time,
    max_exec_time,
    stddev_exec_time,
    rows
FROM pg_stat_statements
WHERE mean_exec_time > 100
ORDER BY mean_exec_time DESC;

-- Create view for monitoring connection pool
CREATE OR REPLACE VIEW connection_pool_status AS
SELECT 
    count(*) as total_connections,
    count(*) FILTER (WHERE state = 'active') as active,
    count(*) FILTER (WHERE state = 'idle') as idle,
    count(*) FILTER (WHERE state = 'idle in transaction') as idle_in_transaction,
    count(*) FILTER (WHERE wait_event IS NOT NULL) as waiting,
    max(now() - state_change) FILTER (WHERE state = 'idle in transaction') as max_idle_in_transaction_duration
FROM pg_stat_activity
WHERE datname = current_database();

-- Create view for monitoring table bloat
CREATE OR REPLACE VIEW table_bloat AS
SELECT 
    schemaname,
    tablename,
    pg_size_pretty(pg_total_relation_size(schemaname||'.'||tablename)) AS total_size,
    pg_size_pretty(pg_relation_size(schemaname||'.'||tablename)) AS table_size,
    pg_size_pretty(pg_total_relation_size(schemaname||'.'||tablename) - pg_relation_size(schemaname||'.'||tablename)) AS index_size,
    round(100.0 * (pg_total_relation_size(schemaname||'.'||tablename) - pg_relation_size(schemaname||'.'||tablename)) / 
          NULLIF(pg_total_relation_size(schemaname||'.'||tablename), 0), 2) AS index_ratio
FROM pg_tables
WHERE schemaname = 'public'
ORDER BY pg_total_relation_size(schemaname||'.'||tablename) DESC;

-- ============================================================================
-- PART 7: PERFORMANCE VERIFICATION
-- ============================================================================

-- Test query performance after optimization
EXPLAIN (ANALYZE, BUFFERS) 
SELECT * FROM investment_limit_tracking 
WHERE user_id = '00000000-0000-0000-0000-000000000001'
AND investment_date >= CURRENT_DATE - INTERVAL '12 months'
ORDER BY investment_date DESC;

EXPLAIN (ANALYZE, BUFFERS)
SELECT * FROM assets 
WHERE status = 'ACTIVE'
ORDER BY created_at DESC
LIMIT 20;

EXPLAIN (ANALYZE, BUFFERS)
SELECT * FROM market_orders 
WHERE asset_id = '00000000-0000-0000-0000-000000000001'
AND status IN ('OPEN', 'PARTIALLY_FILLED')
ORDER BY created_at DESC;

-- ============================================================================
-- OPTIMIZATION COMPLETE
-- ============================================================================

-- Summary of optimizations applied:
-- 1. Created 30+ indexes for frequently queried fields
-- 2. Created materialized view for expensive portfolio calculations
-- 3. Created helper function for investment capacity calculation
-- 4. Created monitoring views for ongoing performance tracking
-- 5. Provided configuration recommendations (commented out - apply manually)
-- 6. Ran ANALYZE to update query planner statistics

-- Next steps:
-- 1. Review slow_queries view regularly
-- 2. Monitor connection_pool_status view
-- 3. Schedule VACUUM ANALYZE to run nightly
-- 4. Refresh portfolio_valuations materialized view hourly
-- 5. Apply database configuration changes during maintenance window
-- 6. Re-run load tests to validate improvements

SELECT 'Database optimization complete!' AS status;
