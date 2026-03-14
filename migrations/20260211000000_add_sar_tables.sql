-- Migration: Add Suspicious Activity Report (SAR) tables
-- Created: 2026-02-11
-- Purpose: Support SAR detection and filing for AML compliance

-- Table: suspicious_activities
-- Stores detected suspicious activities that may require SAR filing
CREATE TABLE IF NOT EXISTS suspicious_activities (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID REFERENCES users(id),
    activity_type VARCHAR(100) NOT NULL,
    detection_rule VARCHAR(255) NOT NULL,
    transaction_ids JSONB, -- Array of related transaction IDs
    amount DECIMAL(20, 2),
    description TEXT NOT NULL,
    risk_score INTEGER NOT NULL,
    status VARCHAR(50) NOT NULL, -- 'DETECTED', 'UNDER_REVIEW', 'FILED', 'DISMISSED'
    reviewer_id UUID REFERENCES users(id),
    review_notes TEXT,
    detected_at TIMESTAMP NOT NULL,
    reviewed_at TIMESTAMP,
    created_at TIMESTAMP DEFAULT NOW(),
    
    CONSTRAINT chk_suspicious_activities_status CHECK (
        status IN ('DETECTED', 'UNDER_REVIEW', 'FILED', 'DISMISSED')
    ),
    CONSTRAINT chk_suspicious_activities_risk_score CHECK (
        risk_score >= 0 AND risk_score <= 100
    )
);

-- Table: sar_filings
-- Stores SAR filing records submitted to FinCEN
CREATE TABLE IF NOT EXISTS sar_filings (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    suspicious_activity_id UUID NOT NULL REFERENCES suspicious_activities(id),
    sar_number VARCHAR(255),
    filing_date TIMESTAMP,
    fincen_confirmation VARCHAR(255),
    sar_data JSONB NOT NULL,
    status VARCHAR(50) NOT NULL, -- 'DRAFT', 'SUBMITTED', 'ACCEPTED', 'REJECTED'
    submission_response JSONB,
    created_at TIMESTAMP DEFAULT NOW(),
    updated_at TIMESTAMP DEFAULT NOW(),
    
    CONSTRAINT chk_sar_filings_status CHECK (
        status IN ('DRAFT', 'SUBMITTED', 'ACCEPTED', 'REJECTED')
    )
);

-- Indexes for suspicious_activities
CREATE INDEX IF NOT EXISTS idx_suspicious_activities_user ON suspicious_activities(user_id);
CREATE INDEX IF NOT EXISTS idx_suspicious_activities_status ON suspicious_activities(status);
CREATE INDEX IF NOT EXISTS idx_suspicious_activities_detected ON suspicious_activities(detected_at);
CREATE INDEX IF NOT EXISTS idx_suspicious_activities_reviewer ON suspicious_activities(reviewer_id);

-- Indexes for sar_filings
CREATE INDEX IF NOT EXISTS idx_sar_filings_activity ON sar_filings(suspicious_activity_id);
CREATE INDEX IF NOT EXISTS idx_sar_filings_status ON sar_filings(status);
CREATE INDEX IF NOT EXISTS idx_sar_filings_filing_date ON sar_filings(filing_date);

-- Comments
COMMENT ON TABLE suspicious_activities IS 'Stores detected suspicious activities requiring compliance review';
COMMENT ON TABLE sar_filings IS 'Stores Suspicious Activity Reports filed with FinCEN';

COMMENT ON COLUMN suspicious_activities.activity_type IS 'Type of suspicious activity (e.g., LARGE_TRANSACTION, RAPID_MOVEMENT, STRUCTURING)';
COMMENT ON COLUMN suspicious_activities.detection_rule IS 'Rule that triggered the detection';
COMMENT ON COLUMN suspicious_activities.transaction_ids IS 'JSON array of related transaction UUIDs';
COMMENT ON COLUMN suspicious_activities.risk_score IS 'Risk score from 0-100';
COMMENT ON COLUMN suspicious_activities.status IS 'Current status of the suspicious activity';

COMMENT ON COLUMN sar_filings.sar_number IS 'SAR number assigned by FinCEN';
COMMENT ON COLUMN sar_filings.fincen_confirmation IS 'FinCEN confirmation number for the filing';
COMMENT ON COLUMN sar_filings.sar_data IS 'Complete SAR form data in JSON format';
COMMENT ON COLUMN sar_filings.submission_response IS 'Response from FinCEN BSA E-Filing system';
