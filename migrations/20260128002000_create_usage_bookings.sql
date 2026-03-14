-- Create usage_bookings table for managing physical asset usage scheduling
-- Requirements: 7.1, 7.2, 7.3

CREATE TABLE usage_bookings (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    asset_id UUID NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    owner_address VARCHAR(255) NOT NULL,
    start_time TIMESTAMP NOT NULL,
    end_time TIMESTAMP NOT NULL,
    status VARCHAR(50) NOT NULL DEFAULT 'PENDING',
    ownership_percentage DECIMAL(10, 6) NOT NULL,
    minimum_threshold DECIMAL(10, 6) NOT NULL,
    access_instructions TEXT,
    cancellation_deadline TIMESTAMP,
    cancelled_at TIMESTAMP,
    cancellation_reason TEXT,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW(),
    CONSTRAINT valid_time_range CHECK (end_time > start_time),
    CONSTRAINT valid_ownership_percentage CHECK (ownership_percentage >= 0 AND ownership_percentage <= 100),
    CONSTRAINT valid_minimum_threshold CHECK (minimum_threshold >= 0 AND minimum_threshold <= 100)
);

-- Index for finding bookings by asset
CREATE INDEX idx_usage_bookings_asset_id ON usage_bookings(asset_id);

-- Index for finding bookings by user
CREATE INDEX idx_usage_bookings_user_id ON usage_bookings(user_id);

-- Index for finding bookings by owner address
CREATE INDEX idx_usage_bookings_owner_address ON usage_bookings(owner_address);

-- Index for finding bookings by status
CREATE INDEX idx_usage_bookings_status ON usage_bookings(status);

-- Index for finding bookings by time range (for conflict detection)
CREATE INDEX idx_usage_bookings_time_range ON usage_bookings(asset_id, start_time, end_time) WHERE status IN ('CONFIRMED', 'PENDING');

-- Index for finding upcoming bookings
CREATE INDEX idx_usage_bookings_start_time ON usage_bookings(start_time) WHERE status = 'CONFIRMED';

-- Comments
COMMENT ON TABLE usage_bookings IS 'Stores usage bookings for physical assets with scheduling and conflict detection';
COMMENT ON COLUMN usage_bookings.status IS 'Booking status: PENDING, CONFIRMED, CANCELLED, COMPLETED';
COMMENT ON COLUMN usage_bookings.ownership_percentage IS 'Co-owner ownership percentage at time of booking';
COMMENT ON COLUMN usage_bookings.minimum_threshold IS 'Minimum ownership percentage required for booking';
COMMENT ON COLUMN usage_bookings.access_instructions IS 'Instructions for accessing the asset during the booking period';
COMMENT ON COLUMN usage_bookings.cancellation_deadline IS 'Deadline for cancelling the booking without penalty';
