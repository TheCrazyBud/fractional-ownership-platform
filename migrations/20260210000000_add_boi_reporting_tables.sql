-- Migration: Add Beneficial Ownership Information (BOI) Reporting Tables
-- Corporate Transparency Act (CTA) Compliance
-- Created: 2026-02-10

-- Beneficial Owners Table
-- Tracks individuals who own 25%+ or have substantial control over SPVs
CREATE TABLE IF NOT EXISTS beneficial_owners (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    created_at TIMESTAMP NOT NULL DEFAULT NOW()
);

-- Add columns conditionally
DO $$ 
BEGIN
    IF NOT EXISTS (SELECT 1 FROM information_schema.columns WHERE table_name = 'beneficial_owners' AND column_name = 'spv_id') THEN
        ALTER TABLE beneficial_owners ADD COLUMN spv_id UUID NOT NULL REFERENCES spvs(id) ON DELETE CASCADE;
    END IF;
    IF NOT EXISTS (SELECT 1 FROM information_schema.columns WHERE table_name = 'beneficial_owners' AND column_name = 'user_id') THEN
        ALTER TABLE beneficial_owners ADD COLUMN user_id UUID REFERENCES users(id) ON DELETE SET NULL;
    END IF;
    IF NOT EXISTS (SELECT 1 FROM information_schema.columns WHERE table_name = 'beneficial_owners' AND column_name = 'ownership_percentage') THEN
        ALTER TABLE beneficial_owners ADD COLUMN ownership_percentage DECIMAL(5, 2) NOT NULL CHECK (ownership_percentage >= 0 AND ownership_percentage <= 100);
    END IF;
    IF NOT EXISTS (SELECT 1 FROM information_schema.columns WHERE table_name = 'beneficial_owners' AND column_name = 'has_substantial_control') THEN
        ALTER TABLE beneficial_owners ADD COLUMN has_substantial_control BOOLEAN NOT NULL DEFAULT FALSE;
    END IF;
    IF NOT EXISTS (SELECT 1 FROM information_schema.columns WHERE table_name = 'beneficial_owners' AND column_name = 'control_description') THEN
        ALTER TABLE beneficial_owners ADD COLUMN control_description TEXT;
    END IF;
    IF NOT EXISTS (SELECT 1 FROM information_schema.columns WHERE table_name = 'beneficial_owners' AND column_name = 'full_name') THEN
        ALTER TABLE beneficial_owners ADD COLUMN full_name VARCHAR(255) NOT NULL;
    END IF;
    IF NOT EXISTS (SELECT 1 FROM information_schema.columns WHERE table_name = 'beneficial_owners' AND column_name = 'date_of_birth') THEN
        ALTER TABLE beneficial_owners ADD COLUMN date_of_birth DATE NOT NULL;
    END IF;
    IF NOT EXISTS (SELECT 1 FROM information_schema.columns WHERE table_name = 'beneficial_owners' AND column_name = 'address_line1') THEN
        ALTER TABLE beneficial_owners ADD COLUMN address_line1 VARCHAR(255) NOT NULL;
    END IF;
    IF NOT EXISTS (SELECT 1 FROM information_schema.columns WHERE table_name = 'beneficial_owners' AND column_name = 'address_line2') THEN
        ALTER TABLE beneficial_owners ADD COLUMN address_line2 VARCHAR(255);
    END IF;
    IF NOT EXISTS (SELECT 1 FROM information_schema.columns WHERE table_name = 'beneficial_owners' AND column_name = 'city') THEN
        ALTER TABLE beneficial_owners ADD COLUMN city VARCHAR(100) NOT NULL;
    END IF;
    IF NOT EXISTS (SELECT 1 FROM information_schema.columns WHERE table_name = 'beneficial_owners' AND column_name = 'state') THEN
        ALTER TABLE beneficial_owners ADD COLUMN state VARCHAR(50) NOT NULL;
    END IF;
    IF NOT EXISTS (SELECT 1 FROM information_schema.columns WHERE table_name = 'beneficial_owners' AND column_name = 'postal_code') THEN
        ALTER TABLE beneficial_owners ADD COLUMN postal_code VARCHAR(20) NOT NULL;
    END IF;
    IF NOT EXISTS (SELECT 1 FROM information_schema.columns WHERE table_name = 'beneficial_owners' AND column_name = 'country') THEN
        ALTER TABLE beneficial_owners ADD COLUMN country VARCHAR(2) NOT NULL DEFAULT 'US';
    END IF;
    IF NOT EXISTS (SELECT 1 FROM information_schema.columns WHERE table_name = 'beneficial_owners' AND column_name = 'id_type') THEN
        ALTER TABLE beneficial_owners ADD COLUMN id_type VARCHAR(50) NOT NULL;
    END IF;
    IF NOT EXISTS (SELECT 1 FROM information_schema.columns WHERE table_name = 'beneficial_owners' AND column_name = 'id_number') THEN
        ALTER TABLE beneficial_owners ADD COLUMN id_number VARCHAR(100) NOT NULL;
    END IF;
    IF NOT EXISTS (SELECT 1 FROM information_schema.columns WHERE table_name = 'beneficial_owners' AND column_name = 'id_issuing_jurisdiction') THEN
        ALTER TABLE beneficial_owners ADD COLUMN id_issuing_jurisdiction VARCHAR(100) NOT NULL;
    END IF;
    IF NOT EXISTS (SELECT 1 FROM information_schema.columns WHERE table_name = 'beneficial_owners' AND column_name = 'id_document_url') THEN
        ALTER TABLE beneficial_owners ADD COLUMN id_document_url TEXT;
    END IF;
    IF NOT EXISTS (SELECT 1 FROM information_schema.columns WHERE table_name = 'beneficial_owners' AND column_name = 'updated_at') THEN
        ALTER TABLE beneficial_owners ADD COLUMN updated_at TIMESTAMP NOT NULL DEFAULT NOW();
    END IF;
END $$;

-- Add constraint if it doesn't exist
DO $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'valid_ownership_or_control') THEN
        ALTER TABLE beneficial_owners ADD CONSTRAINT valid_ownership_or_control CHECK (
            ownership_percentage >= 25.0 OR has_substantial_control = TRUE
        );
    END IF;
END $$;

-- BOI Reports Table
-- Tracks FinCEN BOI report submissions
CREATE TABLE IF NOT EXISTS boi_reports (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    created_at TIMESTAMP NOT NULL DEFAULT NOW()
);

-- Add columns conditionally
DO $$ 
BEGIN
    IF NOT EXISTS (SELECT 1 FROM information_schema.columns WHERE table_name = 'boi_reports' AND column_name = 'spv_id') THEN
        ALTER TABLE boi_reports ADD COLUMN spv_id UUID NOT NULL REFERENCES spvs(id) ON DELETE CASCADE;
    END IF;
    IF NOT EXISTS (SELECT 1 FROM information_schema.columns WHERE table_name = 'boi_reports' AND column_name = 'report_type') THEN
        ALTER TABLE boi_reports ADD COLUMN report_type VARCHAR(50) NOT NULL CHECK (report_type IN ('INITIAL', 'UPDATE', 'CORRECTION'));
    END IF;
    IF NOT EXISTS (SELECT 1 FROM information_schema.columns WHERE table_name = 'boi_reports' AND column_name = 'filing_date') THEN
        ALTER TABLE boi_reports ADD COLUMN filing_date TIMESTAMP;
    END IF;
    IF NOT EXISTS (SELECT 1 FROM information_schema.columns WHERE table_name = 'boi_reports' AND column_name = 'fincen_id') THEN
        ALTER TABLE boi_reports ADD COLUMN fincen_id VARCHAR(255);
    END IF;
    IF NOT EXISTS (SELECT 1 FROM information_schema.columns WHERE table_name = 'boi_reports' AND column_name = 'confirmation_number') THEN
        ALTER TABLE boi_reports ADD COLUMN confirmation_number VARCHAR(255);
    END IF;
    IF NOT EXISTS (SELECT 1 FROM information_schema.columns WHERE table_name = 'boi_reports' AND column_name = 'report_data') THEN
        ALTER TABLE boi_reports ADD COLUMN report_data JSONB NOT NULL;
    END IF;
    IF NOT EXISTS (SELECT 1 FROM information_schema.columns WHERE table_name = 'boi_reports' AND column_name = 'status') THEN
        ALTER TABLE boi_reports ADD COLUMN status VARCHAR(50) NOT NULL DEFAULT 'DRAFT' CHECK (status IN ('DRAFT', 'SUBMITTED', 'ACCEPTED', 'REJECTED'));
    END IF;
    IF NOT EXISTS (SELECT 1 FROM information_schema.columns WHERE table_name = 'boi_reports' AND column_name = 'submission_response') THEN
        ALTER TABLE boi_reports ADD COLUMN submission_response JSONB;
    END IF;
    IF NOT EXISTS (SELECT 1 FROM information_schema.columns WHERE table_name = 'boi_reports' AND column_name = 'updated_at') THEN
        ALTER TABLE boi_reports ADD COLUMN updated_at TIMESTAMP NOT NULL DEFAULT NOW();
    END IF;
END $$;

-- Indexes for Performance
CREATE INDEX IF NOT EXISTS idx_beneficial_owners_spv ON beneficial_owners(spv_id);
CREATE INDEX IF NOT EXISTS idx_beneficial_owners_user ON beneficial_owners(user_id);
CREATE INDEX IF NOT EXISTS idx_beneficial_owners_ownership ON beneficial_owners(ownership_percentage);
CREATE INDEX IF NOT EXISTS idx_beneficial_owners_control ON beneficial_owners(has_substantial_control);

CREATE INDEX IF NOT EXISTS idx_boi_reports_spv ON boi_reports(spv_id);
CREATE INDEX IF NOT EXISTS idx_boi_reports_status ON boi_reports(status);
CREATE INDEX IF NOT EXISTS idx_boi_reports_type ON boi_reports(report_type);
CREATE INDEX IF NOT EXISTS idx_boi_reports_filing_date ON boi_reports(filing_date);

-- Comments for Documentation
COMMENT ON TABLE beneficial_owners IS 'Tracks beneficial owners of SPVs for Corporate Transparency Act compliance';
COMMENT ON TABLE boi_reports IS 'Tracks FinCEN Beneficial Ownership Information report submissions';

COMMENT ON COLUMN beneficial_owners.ownership_percentage IS 'Percentage ownership in SPV (must be >= 25% or have substantial control)';
COMMENT ON COLUMN beneficial_owners.has_substantial_control IS 'Whether individual has substantial control regardless of ownership percentage';
COMMENT ON COLUMN beneficial_owners.control_description IS 'Description of substantial control (e.g., CEO, board member, decision-making authority)';

COMMENT ON COLUMN boi_reports.report_type IS 'Type of BOI report: INITIAL (first filing), UPDATE (ownership change), CORRECTION (fix errors)';
COMMENT ON COLUMN boi_reports.fincen_id IS 'FinCEN-assigned identifier for the reporting company';
COMMENT ON COLUMN boi_reports.confirmation_number IS 'FinCEN confirmation number after successful submission';
COMMENT ON COLUMN boi_reports.report_data IS 'Complete BOI report data in FinCEN-required JSON format';
