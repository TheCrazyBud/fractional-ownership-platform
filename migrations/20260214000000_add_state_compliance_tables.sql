-- Migration: Add State Blue Sky Compliance Tables
-- Description: Creates tables for state-level securities compliance tracking
-- Requirements: 12.3, 12.9

-- State registrations table
CREATE TABLE IF NOT EXISTS state_registrations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    asset_id UUID NOT NULL REFERENCES assets(id),
    exemption_id UUID NOT NULL REFERENCES securities_exemptions(id),
    state_code VARCHAR(2) NOT NULL,
    registration_type VARCHAR(100) NOT NULL, -- 'NOTICE_FILING', 'REGISTRATION', 'EXEMPTION'
    filing_date TIMESTAMP,
    expiration_date TIMESTAMP,
    filing_fee DECIMAL(10, 2),
    confirmation_number VARCHAR(255),
    status VARCHAR(50) NOT NULL DEFAULT 'REQUIRED', -- 'REQUIRED', 'FILED', 'APPROVED', 'EXPIRED'
    filing_data JSONB,
    created_at TIMESTAMP DEFAULT NOW(),
    updated_at TIMESTAMP DEFAULT NOW()
);

-- State exemption rules table
CREATE TABLE IF NOT EXISTS state_exemption_rules (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    state_code VARCHAR(2) NOT NULL,
    exemption_type VARCHAR(50) NOT NULL,
    requires_filing BOOLEAN NOT NULL DEFAULT FALSE,
    filing_fee DECIMAL(10, 2),
    filing_requirements JSONB,
    investor_limits JSONB,
    created_at TIMESTAMP DEFAULT NOW(),
    updated_at TIMESTAMP DEFAULT NOW(),
    UNIQUE(state_code, exemption_type)
);

-- Indexes for performance
CREATE INDEX IF NOT EXISTS idx_state_registrations_asset ON state_registrations(asset_id);
CREATE INDEX IF NOT EXISTS idx_state_registrations_exemption ON state_registrations(exemption_id);
CREATE INDEX IF NOT EXISTS idx_state_registrations_state ON state_registrations(state_code);
CREATE INDEX IF NOT EXISTS idx_state_registrations_status ON state_registrations(status);
CREATE INDEX IF NOT EXISTS idx_state_exemption_rules_state ON state_exemption_rules(state_code);
CREATE INDEX IF NOT EXISTS idx_state_exemption_rules_type ON state_exemption_rules(exemption_type);

-- Comments
COMMENT ON TABLE state_registrations IS 'Tracks state-level securities registrations and filings';
COMMENT ON TABLE state_exemption_rules IS 'Stores state-specific exemption rules and requirements';

-- Seed initial state exemption rules (sample data for common states)
INSERT INTO state_exemption_rules (state_code, exemption_type, requires_filing, filing_fee, filing_requirements, investor_limits)
VALUES 
    -- California
    ('CA', 'REG_A_TIER_1', true, 300.00, '{"notice_filing": true, "consent_to_service": true}'::jsonb, '{}'::jsonb),
    ('CA', 'REG_A_TIER_2', true, 300.00, '{"notice_filing": true, "consent_to_service": true}'::jsonb, '{}'::jsonb),
    ('CA', 'REG_D_506B', false, 0.00, '{"notice_filing": false}'::jsonb, '{}'::jsonb),
    ('CA', 'REG_D_506C', false, 0.00, '{"notice_filing": false}'::jsonb, '{}'::jsonb),
    ('CA', 'REG_CF', true, 300.00, '{"notice_filing": true}'::jsonb, '{}'::jsonb),
    
    -- New York
    ('NY', 'REG_A_TIER_1', true, 300.00, '{"notice_filing": true, "consent_to_service": true}'::jsonb, '{}'::jsonb),
    ('NY', 'REG_A_TIER_2', true, 300.00, '{"notice_filing": true, "consent_to_service": true}'::jsonb, '{}'::jsonb),
    ('NY', 'REG_D_506B', false, 0.00, '{"notice_filing": false}'::jsonb, '{}'::jsonb),
    ('NY', 'REG_D_506C', false, 0.00, '{"notice_filing": false}'::jsonb, '{}'::jsonb),
    ('NY', 'REG_CF', true, 300.00, '{"notice_filing": true}'::jsonb, '{}'::jsonb),
    
    -- Texas
    ('TX', 'REG_A_TIER_1', true, 300.00, '{"notice_filing": true}'::jsonb, '{}'::jsonb),
    ('TX', 'REG_A_TIER_2', true, 300.00, '{"notice_filing": true}'::jsonb, '{}'::jsonb),
    ('TX', 'REG_D_506B', false, 0.00, '{"notice_filing": false}'::jsonb, '{}'::jsonb),
    ('TX', 'REG_D_506C', false, 0.00, '{"notice_filing": false}'::jsonb, '{}'::jsonb),
    ('TX', 'REG_CF', true, 300.00, '{"notice_filing": true}'::jsonb, '{}'::jsonb),
    
    -- Florida
    ('FL', 'REG_A_TIER_1', true, 500.00, '{"notice_filing": true, "consent_to_service": true}'::jsonb, '{}'::jsonb),
    ('FL', 'REG_A_TIER_2', true, 500.00, '{"notice_filing": true, "consent_to_service": true}'::jsonb, '{}'::jsonb),
    ('FL', 'REG_D_506B', false, 0.00, '{"notice_filing": false}'::jsonb, '{}'::jsonb),
    ('FL', 'REG_D_506C', false, 0.00, '{"notice_filing": false}'::jsonb, '{}'::jsonb),
    ('FL', 'REG_CF', true, 500.00, '{"notice_filing": true}'::jsonb, '{}'::jsonb)
ON CONFLICT (state_code, exemption_type) DO NOTHING;
