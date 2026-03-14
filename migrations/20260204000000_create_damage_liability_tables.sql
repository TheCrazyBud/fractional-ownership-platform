-- Phase 2.1: Damage Reporting & Classification
-- Create tables for damage tracking and liability management

-- Create damage_reports table
CREATE TABLE damage_reports (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    asset_id UUID NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
    booking_id UUID REFERENCES usage_bookings(id) ON DELETE SET NULL,
    reported_by UUID NOT NULL REFERENCES users(id),
    damage_type VARCHAR(50) NOT NULL, -- ATTRIBUTABLE, WEAR_AND_TEAR, FORCE_MAJEURE, UNATTRIBUTABLE
    severity VARCHAR(20) NOT NULL, -- MINOR, MODERATE, SEVERE, CATASTROPHIC
    description TEXT NOT NULL,
    estimated_cost DECIMAL(20, 2),
    photos JSONB DEFAULT '[]', -- Array of photo URLs
    discovery_timestamp TIMESTAMP NOT NULL,
    status VARCHAR(30) NOT NULL DEFAULT 'REPORTED', -- REPORTED, INVESTIGATING, ASSESSED, RESOLVED, DISPUTED
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW()
);

-- Create damage_investigations table
CREATE TABLE damage_investigations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    damage_report_id UUID NOT NULL REFERENCES damage_reports(id) ON DELETE CASCADE,
    investigator_id UUID REFERENCES users(id),
    investigation_notes TEXT,
    evidence_collected JSONB DEFAULT '[]',
    liability_score INTEGER, -- 0-100
    recommended_liability VARCHAR(50), -- FULL, SHARED, COLLECTIVE
    investigation_completed_at TIMESTAMP,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW()
);

-- Create damage_liability_allocations table
CREATE TABLE damage_liability_allocations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    damage_report_id UUID NOT NULL REFERENCES damage_reports(id) ON DELETE CASCADE,
    user_id UUID NOT NULL REFERENCES users(id),
    liability_percentage DECIMAL(5, 2) NOT NULL CHECK (liability_percentage >= 0 AND liability_percentage <= 100),
    amount_owed DECIMAL(20, 2) NOT NULL CHECK (amount_owed >= 0),
    amount_paid DECIMAL(20, 2) DEFAULT 0 CHECK (amount_paid >= 0),
    payment_status VARCHAR(20) NOT NULL DEFAULT 'PENDING', -- PENDING, PARTIAL, PAID, DISPUTED
    payment_plan_months INTEGER,
    due_date TIMESTAMP,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW()
);

-- Create security_deposits table
CREATE TABLE security_deposits (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    booking_id UUID NOT NULL REFERENCES usage_bookings(id) ON DELETE CASCADE,
    user_id UUID NOT NULL REFERENCES users(id),
    asset_id UUID NOT NULL REFERENCES assets(id),
    deposit_amount DECIMAL(20, 2) NOT NULL CHECK (deposit_amount >= 0),
    status VARCHAR(20) NOT NULL DEFAULT 'HELD', -- HELD, RELEASED, APPLIED, REFUNDED
    held_at TIMESTAMP NOT NULL DEFAULT NOW(),
    released_at TIMESTAMP,
    applied_to_damage_id UUID REFERENCES damage_reports(id),
    refund_transaction_hash VARCHAR(255),
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW()
);

-- Create indexes for damage_reports
CREATE INDEX idx_damage_reports_asset ON damage_reports(asset_id);
CREATE INDEX idx_damage_reports_booking ON damage_reports(booking_id);
CREATE INDEX idx_damage_reports_reported_by ON damage_reports(reported_by);
CREATE INDEX idx_damage_reports_status ON damage_reports(status);
CREATE INDEX idx_damage_reports_damage_type ON damage_reports(damage_type);
CREATE INDEX idx_damage_reports_severity ON damage_reports(severity);
CREATE INDEX idx_damage_reports_created_at ON damage_reports(created_at);

-- Create indexes for damage_investigations
CREATE INDEX idx_damage_investigations_report ON damage_investigations(damage_report_id);
CREATE INDEX idx_damage_investigations_investigator ON damage_investigations(investigator_id);
CREATE INDEX idx_damage_investigations_created_at ON damage_investigations(created_at);

-- Create indexes for damage_liability_allocations
CREATE INDEX idx_damage_allocations_report ON damage_liability_allocations(damage_report_id);
CREATE INDEX idx_damage_allocations_user ON damage_liability_allocations(user_id);
CREATE INDEX idx_damage_allocations_payment_status ON damage_liability_allocations(payment_status);
CREATE INDEX idx_damage_allocations_due_date ON damage_liability_allocations(due_date);

-- Create indexes for security_deposits
CREATE INDEX idx_security_deposits_booking ON security_deposits(booking_id);
CREATE INDEX idx_security_deposits_user ON security_deposits(user_id);
CREATE INDEX idx_security_deposits_asset ON security_deposits(asset_id);
CREATE INDEX idx_security_deposits_status ON security_deposits(status);
CREATE INDEX idx_security_deposits_applied_to_damage ON security_deposits(applied_to_damage_id);

-- Add comments for documentation
COMMENT ON TABLE damage_reports IS 'Tracks all reported damage to assets';
COMMENT ON TABLE damage_investigations IS 'Investigation records for damage reports';
COMMENT ON TABLE damage_liability_allocations IS 'Liability allocation and payment tracking';
COMMENT ON TABLE security_deposits IS 'Security deposit management for bookings';

COMMENT ON COLUMN damage_reports.damage_type IS 'ATTRIBUTABLE: Caused by specific user, WEAR_AND_TEAR: Normal usage, FORCE_MAJEURE: Natural disaster, UNATTRIBUTABLE: Unknown cause';
COMMENT ON COLUMN damage_reports.severity IS 'MINOR: < $500, MODERATE: $500-$5000, SEVERE: $5000-$50000, CATASTROPHIC: > $50000';
COMMENT ON COLUMN damage_investigations.liability_score IS 'Confidence score for liability determination (0-100)';
COMMENT ON COLUMN damage_investigations.recommended_liability IS 'FULL: Single user responsible, SHARED: Multiple users, COLLECTIVE: All co-owners';
