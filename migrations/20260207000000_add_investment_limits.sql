-- Migration: Add Investment Limits Enforcement Tables
-- Task: 3.1 Create database migration for investment limits
-- Phase: 1 - Critical Compliance (Investment Limits Enforcement)
-- Requirements: 3.4 (Investment Limits Enforcement)
--
-- This migration creates tables to track and enforce investment limits
-- for non-accredited investors under Reg A Tier 2 and Reg CF exemptions.
-- The system enforces SEC-mandated investment restrictions based on
-- investor income, net worth, and exemption type.

-- ============================================================================
-- Investment Limits Table
-- ============================================================================
-- Stores calculated investment limits for each user per exemption type.
-- Limits are calculated based on annual income, net worth, and exemption rules.
-- Each limit is valid for a specific 12-month period.

CREATE TABLE IF NOT EXISTS investment_limits (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    exemption_type VARCHAR(50) NOT NULL, -- 'REG_A_TIER_2', 'REG_CF', 'REG_D_506B', 'REG_D_506C'
    created_at TIMESTAMP DEFAULT NOW(),
    updated_at TIMESTAMP DEFAULT NOW()
);

-- Add all columns if they don't exist (for existing tables from previous migrations)
DO $$ 
BEGIN
    -- Add annual_income if missing
    IF NOT EXISTS (SELECT 1 FROM information_schema.columns 
                   WHERE table_name='investment_limits' AND column_name='annual_income') THEN
        ALTER TABLE investment_limits ADD COLUMN annual_income DECIMAL(20, 2);
    END IF;
    
    -- Add net_worth if missing
    IF NOT EXISTS (SELECT 1 FROM information_schema.columns 
                   WHERE table_name='investment_limits' AND column_name='net_worth') THEN
        ALTER TABLE investment_limits ADD COLUMN net_worth DECIMAL(20, 2);
    END IF;
    
    -- Add calculated_limit if missing
    IF NOT EXISTS (SELECT 1 FROM information_schema.columns 
                   WHERE table_name='investment_limits' AND column_name='calculated_limit') THEN
        ALTER TABLE investment_limits ADD COLUMN calculated_limit DECIMAL(20, 2) NOT NULL DEFAULT 0;
    END IF;
    
    -- Add period_start if missing
    IF NOT EXISTS (SELECT 1 FROM information_schema.columns 
                   WHERE table_name='investment_limits' AND column_name='period_start') THEN
        ALTER TABLE investment_limits ADD COLUMN period_start DATE NOT NULL DEFAULT CURRENT_DATE;
    END IF;
    
    -- Add period_end if missing
    IF NOT EXISTS (SELECT 1 FROM information_schema.columns 
                   WHERE table_name='investment_limits' AND column_name='period_end') THEN
        ALTER TABLE investment_limits ADD COLUMN period_end DATE NOT NULL DEFAULT (CURRENT_DATE + INTERVAL '1 year');
    END IF;
END $$;

-- Add constraints after columns exist
DO $$
BEGIN
    -- Add period check constraint if it doesn't exist
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'valid_period') THEN
        ALTER TABLE investment_limits ADD CONSTRAINT valid_period CHECK (period_end > period_start);
    END IF;
    
    -- Add non-negative income constraint if it doesn't exist
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'non_negative_income') THEN
        ALTER TABLE investment_limits ADD CONSTRAINT non_negative_income CHECK (annual_income IS NULL OR annual_income >= 0);
    END IF;
    
    -- Add non-negative net worth constraint if it doesn't exist
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'non_negative_net_worth') THEN
        ALTER TABLE investment_limits ADD CONSTRAINT non_negative_net_worth CHECK (net_worth IS NULL OR net_worth >= 0);
    END IF;
    
    -- Add non-negative limit constraint if it doesn't exist
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'non_negative_limit') THEN
        ALTER TABLE investment_limits ADD CONSTRAINT non_negative_limit CHECK (calculated_limit >= 0);
    END IF;
    
    -- Add unique constraint if it doesn't exist
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'investment_limits_user_id_exemption_type_period_start_key') THEN
        ALTER TABLE investment_limits ADD CONSTRAINT investment_limits_user_id_exemption_type_period_start_key 
            UNIQUE(user_id, exemption_type, period_start);
    END IF;
END $$;

-- Index for fast user lookups
CREATE INDEX IF NOT EXISTS idx_investment_limits_user ON investment_limits(user_id);

-- Index for exemption type queries
CREATE INDEX IF NOT EXISTS idx_investment_limits_exemption ON investment_limits(exemption_type);

-- Index for period-based queries (finding active limits)
CREATE INDEX IF NOT EXISTS idx_investment_limits_period ON investment_limits(period_start, period_end);

-- Composite index for user + exemption type lookups (most common query pattern)
CREATE INDEX IF NOT EXISTS idx_investment_limits_user_exemption ON investment_limits(user_id, exemption_type);

-- Comment on table
COMMENT ON TABLE investment_limits IS 'Stores calculated investment limits for users based on SEC exemption rules. Limits are calculated from annual income and net worth according to Reg A Tier 2 and Reg CF requirements.';

-- Comments on key columns
COMMENT ON COLUMN investment_limits.exemption_type IS 'Type of securities exemption: REG_A_TIER_2 (10% of greater of income/net worth), REG_CF (complex calculation based on $124K threshold)';
COMMENT ON COLUMN investment_limits.calculated_limit IS 'Maximum amount user can invest under this exemption during the period. Calculated per SEC rules.';
COMMENT ON COLUMN investment_limits.period_start IS 'Start of 12-month rolling period for aggregate investment tracking';
COMMENT ON COLUMN investment_limits.period_end IS 'End of 12-month rolling period for aggregate investment tracking';

-- ============================================================================
-- Investment Limit Tracking Table
-- ============================================================================
-- Records every investment made by users to track aggregate amounts against limits.
-- This table provides the audit trail for limit enforcement and compliance reporting.

CREATE TABLE IF NOT EXISTS investment_limit_tracking (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    asset_id UUID NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
    exemption_id UUID NOT NULL REFERENCES securities_exemptions(id) ON DELETE CASCADE,
    investment_amount DECIMAL(20, 2) NOT NULL, -- Amount of this specific investment
    cumulative_amount DECIMAL(20, 2) NOT NULL, -- Running total of investments in period
    limit_at_time DECIMAL(20, 2) NOT NULL, -- Investment limit that was in effect
    within_limit BOOLEAN NOT NULL, -- Whether this investment was within the limit
    investment_date TIMESTAMP NOT NULL, -- When the investment was made
    created_at TIMESTAMP DEFAULT NOW(),
    
    -- Ensure amounts are positive
    CONSTRAINT positive_investment_amount CHECK (investment_amount > 0),
    CONSTRAINT non_negative_cumulative CHECK (cumulative_amount >= 0),
    CONSTRAINT non_negative_limit_at_time CHECK (limit_at_time >= 0),
    
    -- Ensure cumulative amount is at least the investment amount
    CONSTRAINT valid_cumulative CHECK (cumulative_amount >= investment_amount)
);

-- Index for fast user lookups (most common query)
CREATE INDEX IF NOT EXISTS idx_investment_tracking_user ON investment_limit_tracking(user_id);

-- Index for asset-based queries
CREATE INDEX IF NOT EXISTS idx_investment_tracking_asset ON investment_limit_tracking(asset_id);

-- Index for exemption-based queries
CREATE INDEX IF NOT EXISTS idx_investment_tracking_exemption ON investment_limit_tracking(exemption_id);

-- Index for date-based queries (finding investments in a period)
CREATE INDEX IF NOT EXISTS idx_investment_tracking_date ON investment_limit_tracking(investment_date);

-- Composite index for user + date range queries (calculating aggregate amounts)
CREATE INDEX IF NOT EXISTS idx_investment_tracking_user_date ON investment_limit_tracking(user_id, investment_date);

-- Composite index for user + exemption queries
CREATE INDEX IF NOT EXISTS idx_investment_tracking_user_exemption ON investment_limit_tracking(user_id, exemption_id);

-- Index for compliance reporting (finding over-limit investments)
CREATE INDEX IF NOT EXISTS idx_investment_tracking_within_limit ON investment_limit_tracking(within_limit) WHERE within_limit = false;

-- Comment on table
COMMENT ON TABLE investment_limit_tracking IS 'Audit trail of all investments made by users, tracking cumulative amounts against investment limits for SEC compliance.';

-- Comments on key columns
COMMENT ON COLUMN investment_limit_tracking.investment_amount IS 'Amount of this specific investment transaction';
COMMENT ON COLUMN investment_limit_tracking.cumulative_amount IS 'Running total of all investments by this user under this exemption in the 12-month period';
COMMENT ON COLUMN investment_limit_tracking.limit_at_time IS 'The investment limit that was in effect when this investment was made (for audit purposes)';
COMMENT ON COLUMN investment_limit_tracking.within_limit IS 'Whether this investment was within the allowed limit. Should always be true in production (false indicates a compliance issue).';
COMMENT ON COLUMN investment_limit_tracking.investment_date IS 'Timestamp when the investment was made (used for 12-month rolling period calculations)';

-- ============================================================================
-- Migration Verification Queries
-- ============================================================================
-- Run these queries after migration to verify successful creation:
--
-- 1. Verify tables exist:
--    SELECT table_name FROM information_schema.tables 
--    WHERE table_name IN ('investment_limits', 'investment_limit_tracking');
--
-- 2. Verify indexes exist:
--    SELECT indexname FROM pg_indexes 
--    WHERE tablename IN ('investment_limits', 'investment_limit_tracking');
--
-- 3. Verify constraints:
--    SELECT constraint_name, constraint_type FROM information_schema.table_constraints
--    WHERE table_name IN ('investment_limits', 'investment_limit_tracking');
--
-- ============================================================================
-- Rollback Instructions
-- ============================================================================
-- To rollback this migration, execute:
--
-- DROP TABLE IF EXISTS investment_limit_tracking CASCADE;
-- DROP TABLE IF EXISTS investment_limits CASCADE;
--
-- Note: This will permanently delete all investment limit data.
-- Ensure you have a backup before rolling back.
-- ============================================================================
