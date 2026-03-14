-- Add usage day allocation tracking for co-owners
-- Requirement 7.6: Allocate annual usage days proportional to ownership percentage

-- Create usage_day_allocations table to track annual usage day allocations per co-owner
CREATE TABLE usage_day_allocations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    asset_id UUID NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    owner_address VARCHAR(255) NOT NULL,
    allocation_year INTEGER NOT NULL,
    ownership_percentage DECIMAL(10, 6) NOT NULL,
    total_days_allocated DECIMAL(10, 2) NOT NULL,
    days_used DECIMAL(10, 2) NOT NULL DEFAULT 0,
    days_available DECIMAL(10, 2) NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW(),
    CONSTRAINT unique_allocation_per_year UNIQUE(asset_id, user_id, allocation_year),
    CONSTRAINT valid_ownership_percentage CHECK (ownership_percentage >= 0 AND ownership_percentage <= 100),
    CONSTRAINT valid_days_allocated CHECK (total_days_allocated >= 0),
    CONSTRAINT valid_days_used CHECK (days_used >= 0 AND days_used <= total_days_allocated),
    CONSTRAINT valid_days_available CHECK (days_available >= 0 AND days_available <= total_days_allocated)
);

-- Index for finding allocations by asset and year
CREATE INDEX idx_usage_day_allocations_asset_year ON usage_day_allocations(asset_id, allocation_year);

-- Index for finding allocations by user
CREATE INDEX idx_usage_day_allocations_user_id ON usage_day_allocations(user_id);

-- Index for finding allocations by owner address
CREATE INDEX idx_usage_day_allocations_owner_address ON usage_day_allocations(owner_address);

-- Add asset configuration for usage days
ALTER TABLE assets ADD COLUMN IF NOT EXISTS annual_usage_days INTEGER DEFAULT 365;
ALTER TABLE assets ADD COLUMN IF NOT EXISTS minimum_booking_ownership_percentage DECIMAL(10, 6) DEFAULT 5.0;

-- Comments
COMMENT ON TABLE usage_day_allocations IS 'Tracks annual usage day allocations for co-owners proportional to their ownership percentage';
COMMENT ON COLUMN usage_day_allocations.allocation_year IS 'Calendar year for this allocation (e.g., 2024)';
COMMENT ON COLUMN usage_day_allocations.total_days_allocated IS 'Total days allocated for the year (ownership% × annual_usage_days)';
COMMENT ON COLUMN usage_day_allocations.days_used IS 'Number of days already used/booked';
COMMENT ON COLUMN usage_day_allocations.days_available IS 'Remaining days available for booking (total - used)';
COMMENT ON COLUMN assets.annual_usage_days IS 'Total usage days available per year for the asset';
COMMENT ON COLUMN assets.minimum_booking_ownership_percentage IS 'Minimum ownership percentage required to book usage time';

