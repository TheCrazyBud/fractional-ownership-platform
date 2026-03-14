-- Migration: Add Ongoing Disclosure System Tables
-- Description: Creates tables for tracking disclosure documents and material events
-- Requirements: 10.8, 10.9

-- Disclosure documents table
CREATE TABLE IF NOT EXISTS disclosure_documents (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    asset_id UUID NOT NULL REFERENCES assets(id),
    exemption_id UUID NOT NULL REFERENCES securities_exemptions(id),
    document_type VARCHAR(100) NOT NULL, -- 'FORM_C', 'OFFERING_CIRCULAR', 'ANNUAL_REPORT', 'SEMI_ANNUAL_REPORT', 'MATERIAL_EVENT'
    filing_period VARCHAR(50), -- 'Q1_2026', 'ANNUAL_2026', etc.
    document_data JSONB NOT NULL,
    ipfs_hash VARCHAR(255),
    edgar_filing_id VARCHAR(255),
    status VARCHAR(50) NOT NULL DEFAULT 'DRAFT', -- 'DRAFT', 'PENDING_REVIEW', 'FILED', 'REJECTED'
    filing_date TIMESTAMP,
    due_date TIMESTAMP,
    created_at TIMESTAMP DEFAULT NOW(),
    updated_at TIMESTAMP DEFAULT NOW(),
    CONSTRAINT valid_document_type CHECK (document_type IN ('FORM_C', 'OFFERING_CIRCULAR', 'ANNUAL_REPORT', 'SEMI_ANNUAL_REPORT', 'MATERIAL_EVENT')),
    CONSTRAINT valid_status CHECK (status IN ('DRAFT', 'PENDING_REVIEW', 'FILED', 'REJECTED'))
);

-- Material events table
CREATE TABLE IF NOT EXISTS material_events (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    asset_id UUID NOT NULL REFERENCES assets(id),
    event_type VARCHAR(100) NOT NULL,
    event_description TEXT NOT NULL,
    event_date TIMESTAMP NOT NULL,
    disclosure_required BOOLEAN NOT NULL DEFAULT TRUE,
    disclosure_document_id UUID REFERENCES disclosure_documents(id),
    created_at TIMESTAMP DEFAULT NOW(),
    CONSTRAINT valid_event_type CHECK (event_type IN (
        'MANAGEMENT_CHANGE',
        'FINANCIAL_CONDITION_CHANGE',
        'BANKRUPTCY',
        'ASSET_SALE',
        'MERGER_ACQUISITION',
        'REGULATORY_ACTION',
        'LITIGATION',
        'DEFAULT',
        'OTHER'
    ))
);

-- Indexes for performance
CREATE INDEX IF NOT EXISTS idx_disclosure_documents_asset ON disclosure_documents(asset_id);
CREATE INDEX IF NOT EXISTS idx_disclosure_documents_exemption ON disclosure_documents(exemption_id);
CREATE INDEX IF NOT EXISTS idx_disclosure_documents_status ON disclosure_documents(status);
CREATE INDEX IF NOT EXISTS idx_disclosure_documents_due_date ON disclosure_documents(due_date) WHERE due_date IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_disclosure_documents_type ON disclosure_documents(document_type);
CREATE INDEX IF NOT EXISTS idx_material_events_asset ON material_events(asset_id);
CREATE INDEX IF NOT EXISTS idx_material_events_date ON material_events(event_date);
CREATE INDEX IF NOT EXISTS idx_material_events_disclosure_required ON material_events(disclosure_required) WHERE disclosure_required = TRUE;

-- Comments for documentation
COMMENT ON TABLE disclosure_documents IS 'Stores ongoing disclosure documents required by securities regulations';
COMMENT ON TABLE material_events IS 'Tracks material events that may require disclosure to investors';
COMMENT ON COLUMN disclosure_documents.document_type IS 'Type of disclosure document: Form C (Reg CF), Offering Circular (Reg A), Annual/Semi-Annual Reports, Material Event disclosures';
COMMENT ON COLUMN disclosure_documents.filing_period IS 'Reporting period for periodic disclosures (e.g., Q1_2026, ANNUAL_2026)';
COMMENT ON COLUMN disclosure_documents.document_data IS 'JSON structure containing the complete disclosure document data';
COMMENT ON COLUMN disclosure_documents.ipfs_hash IS 'IPFS hash for immutable document storage';
COMMENT ON COLUMN disclosure_documents.edgar_filing_id IS 'SEC EDGAR filing confirmation ID';
COMMENT ON COLUMN material_events.event_type IS 'Category of material event requiring disclosure';
COMMENT ON COLUMN material_events.disclosure_required IS 'Whether this event requires a disclosure filing';
