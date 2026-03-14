-- Create SPVs table for Special Purpose Vehicle entities
-- Requirements 1.5: Platform SHALL create an SPV legal structure mapped to the Asset

CREATE TABLE IF NOT EXISTS spvs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    asset_id UUID NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
    entity_name VARCHAR(500) NOT NULL,
    entity_type VARCHAR(50) NOT NULL,
    jurisdiction VARCHAR(255) NOT NULL,
    registration_number VARCHAR(255),
    legal_address TEXT,
    formation_date TIMESTAMP,
    status VARCHAR(50) NOT NULL DEFAULT 'PENDING',
    provider_id VARCHAR(255),
    provider_reference VARCHAR(255),
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW()
);

-- Create indexes for performance
CREATE INDEX idx_spvs_asset_id ON spvs(asset_id);
CREATE INDEX idx_spvs_status ON spvs(status);
CREATE INDEX idx_spvs_provider_reference ON spvs(provider_reference);

-- Add comment to table
COMMENT ON TABLE spvs IS 'Special Purpose Vehicle entities for holding real-world asset ownership';
COMMENT ON COLUMN spvs.asset_id IS 'Reference to the asset this SPV holds';
COMMENT ON COLUMN spvs.entity_name IS 'Legal name of the SPV entity';
COMMENT ON COLUMN spvs.entity_type IS 'Type of entity (LLC, CORPORATION, TRUST, PARTNERSHIP, OTHER)';
COMMENT ON COLUMN spvs.jurisdiction IS 'Legal jurisdiction where SPV is formed';
COMMENT ON COLUMN spvs.registration_number IS 'Official registration/EIN number';
COMMENT ON COLUMN spvs.legal_address IS 'Registered legal address of the SPV';
COMMENT ON COLUMN spvs.formation_date IS 'Date when SPV was officially formed';
COMMENT ON COLUMN spvs.status IS 'Current status (PENDING, IN_FORMATION, ACTIVE, SUSPENDED, DISSOLVED)';
COMMENT ON COLUMN spvs.provider_id IS 'ID from legal service provider';
COMMENT ON COLUMN spvs.provider_reference IS 'Reference number from legal service provider';
