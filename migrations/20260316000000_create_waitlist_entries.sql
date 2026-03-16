-- Create waitlist_entries table for landing page waitlist functionality
-- Migration: 20260316000000_create_waitlist_entries.sql
-- Created: 2026-03-16

CREATE TABLE IF NOT EXISTS waitlist_entries (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email VARCHAR(254) NOT NULL,
    full_name VARCHAR(100) NOT NULL,
    investor_type VARCHAR(20) NOT NULL CHECK (investor_type IN ('individual', 'institutional', 'accredited')),
    interests TEXT[] NOT NULL DEFAULT '{}',
    referral_source VARCHAR(100),
    ip_address INET,
    user_agent TEXT,
    utm_params JSONB,
    status VARCHAR(20) NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'confirmed', 'invited', 'converted')),
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    confirmed_at TIMESTAMP WITH TIME ZONE,
    invited_at TIMESTAMP WITH TIME ZONE,
    converted_at TIMESTAMP WITH TIME ZONE
);

-- Create unique index on lowercase email
CREATE UNIQUE INDEX waitlist_entries_email_unique ON waitlist_entries (LOWER(email));

-- Create indexes for efficient queries
CREATE INDEX idx_waitlist_entries_email ON waitlist_entries (LOWER(email));
CREATE INDEX idx_waitlist_entries_status ON waitlist_entries (status);
CREATE INDEX idx_waitlist_entries_created_at ON waitlist_entries (created_at DESC);
CREATE INDEX idx_waitlist_entries_investor_type ON waitlist_entries (investor_type);

-- Add check constraint for timestamp ordering
ALTER TABLE waitlist_entries ADD CONSTRAINT waitlist_entries_timestamp_order CHECK (
    (confirmed_at IS NULL OR confirmed_at >= created_at) AND
    (invited_at IS NULL OR invited_at >= COALESCE(confirmed_at, created_at)) AND
    (converted_at IS NULL OR converted_at >= COALESCE(invited_at, confirmed_at, created_at))
);

-- Add comment to table
COMMENT ON TABLE waitlist_entries IS 'Stores waitlist signups from the landing page with investor segmentation and tracking';

-- Add comments to columns
COMMENT ON COLUMN waitlist_entries.id IS 'Unique identifier for the waitlist entry';
COMMENT ON COLUMN waitlist_entries.email IS 'User email address (case-insensitive unique)';
COMMENT ON COLUMN waitlist_entries.full_name IS 'User full name (2-100 characters)';
COMMENT ON COLUMN waitlist_entries.investor_type IS 'Type of investor: individual, institutional, or accredited';
COMMENT ON COLUMN waitlist_entries.interests IS 'Array of user interests for market intelligence';
COMMENT ON COLUMN waitlist_entries.referral_source IS 'How the user found the platform';
COMMENT ON COLUMN waitlist_entries.ip_address IS 'User IP address for analytics and fraud prevention';
COMMENT ON COLUMN waitlist_entries.user_agent IS 'User browser/device information';
COMMENT ON COLUMN waitlist_entries.utm_params IS 'UTM parameters for marketing attribution (JSON)';
COMMENT ON COLUMN waitlist_entries.status IS 'Current status: pending, confirmed, invited, or converted';
COMMENT ON COLUMN waitlist_entries.created_at IS 'Timestamp when entry was created';
COMMENT ON COLUMN waitlist_entries.confirmed_at IS 'Timestamp when email was confirmed';
COMMENT ON COLUMN waitlist_entries.invited_at IS 'Timestamp when user was invited to platform';
COMMENT ON COLUMN waitlist_entries.converted_at IS 'Timestamp when user converted to active user';
