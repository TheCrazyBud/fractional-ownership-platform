-- Compliance Enhancement Migration
-- Adds tables for accredited investor verification, securities exemptions, and investment limits
-- Date: February 2, 2026

-- Accredited Investor Verifications Table
CREATE TABLE IF NOT EXISTS accredited_investor_verifications (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    verification_method VARCHAR(50) NOT NULL, -- 'INCOME', 'NET_WORTH', 'PROFESSIONAL', 'ENTITY'
    verification_provider VARCHAR(100), -- 'VERIFY_INVESTOR', 'NORTH_CAPITAL', 'MANUAL'
    verification_data JSONB NOT NULL,
    status VARCHAR(50) NOT NULL DEFAULT 'PENDING', -- 'PENDING', 'APPROVED', 'REJECTED', 'EXPIRED'
    verified_at TIMESTAMP,
    expires_at TIMESTAMP,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_accredited_user_id ON accredited_investor_verifications(user_id);
CREATE INDEX IF NOT EXISTS idx_accredited_status ON accredited_investor_verifications(status);
CREATE INDEX IF NOT EXISTS idx_accredited_expires_at ON accredited_investor_verifications(expires_at);

-- Securities Exemptions Table
CREATE TABLE IF NOT EXISTS securities_exemptions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    asset_id UUID NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
    exemption_type VARCHAR(50) NOT NULL, -- 'REG_A_TIER_1', 'REG_A_TIER_2', 'REG_D_506B', 'REG_D_506C', 'REG_CF'
    filing_date TIMESTAMP,
    form_d_number VARCHAR(100),
    max_offering_amount DECIMAL(20, 2) NOT NULL,
    current_offering_amount DECIMAL(20, 2) NOT NULL DEFAULT 0,
    state_registrations JSONB, -- Array of state codes where registered
    accredited_only BOOLEAN NOT NULL DEFAULT false,
    status VARCHAR(50) NOT NULL DEFAULT 'DRAFT', -- 'DRAFT', 'FILED', 'ACTIVE', 'CLOSED', 'SUSPENDED'
    filing_data JSONB,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_exemptions_asset_id ON securities_exemptions(asset_id);
CREATE INDEX IF NOT EXISTS idx_exemptions_type ON securities_exemptions(exemption_type);
CREATE INDEX IF NOT EXISTS idx_exemptions_status ON securities_exemptions(status);
CREATE UNIQUE INDEX IF NOT EXISTS idx_exemptions_asset_active ON securities_exemptions(asset_id) WHERE status = 'ACTIVE';

-- Investment Limits Table
CREATE TABLE IF NOT EXISTS investment_limits (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    asset_id UUID NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
    exemption_type VARCHAR(50) NOT NULL,
    max_investment_amount DECIMAL(20, 2) NOT NULL,
    current_investment_amount DECIMAL(20, 2) NOT NULL DEFAULT 0,
    limit_basis JSONB NOT NULL, -- Income/net worth calculation details
    is_accredited BOOLEAN NOT NULL DEFAULT false,
    calculated_at TIMESTAMP NOT NULL DEFAULT NOW(),
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_investment_limits_user_id ON investment_limits(user_id);
CREATE INDEX IF NOT EXISTS idx_investment_limits_asset_id ON investment_limits(asset_id);
CREATE UNIQUE INDEX IF NOT EXISTS idx_investment_limits_user_asset ON investment_limits(user_id, asset_id);

-- Beneficial Owners Table (CTA Compliance)
CREATE TABLE IF NOT EXISTS beneficial_owners (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    asset_id UUID NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    ownership_percentage DECIMAL(10, 6) NOT NULL,
    substantial_control BOOLEAN NOT NULL DEFAULT false,
    fincen_reported BOOLEAN NOT NULL DEFAULT false,
    fincen_report_date TIMESTAMP,
    fincen_report_id VARCHAR(100),
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_beneficial_owners_asset_id ON beneficial_owners(asset_id);
CREATE INDEX IF NOT EXISTS idx_beneficial_owners_user_id ON beneficial_owners(user_id);
CREATE INDEX IF NOT EXISTS idx_beneficial_owners_percentage ON beneficial_owners(ownership_percentage);
CREATE UNIQUE INDEX IF NOT EXISTS idx_beneficial_owners_asset_user ON beneficial_owners(asset_id, user_id);

-- Suspicious Activity Reports Table
CREATE TABLE IF NOT EXISTS suspicious_activity_reports (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    transaction_id UUID,
    report_type VARCHAR(50) NOT NULL, -- 'TRANSACTION', 'PATTERN', 'BEHAVIOR'
    suspicious_activity_type VARCHAR(100) NOT NULL,
    amount DECIMAL(20, 2),
    description TEXT NOT NULL,
    status VARCHAR(50) NOT NULL DEFAULT 'DRAFT', -- 'DRAFT', 'FILED', 'REJECTED'
    filed_at TIMESTAMP,
    fincen_bsa_id VARCHAR(100),
    filing_data JSONB,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_sar_user_id ON suspicious_activity_reports(user_id);
CREATE INDEX IF NOT EXISTS idx_sar_status ON suspicious_activity_reports(status);
CREATE INDEX IF NOT EXISTS idx_sar_filed_at ON suspicious_activity_reports(filed_at);

-- Disclosure Documents Table
CREATE TABLE IF NOT EXISTS disclosure_documents (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    asset_id UUID NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
    document_type VARCHAR(50) NOT NULL, -- 'OFFERING_CIRCULAR', 'FORM_C', 'FORM_D', 'ANNUAL_REPORT', 'SEMI_ANNUAL_REPORT', 'MATERIAL_EVENT'
    document_url VARCHAR(500),
    ipfs_hash VARCHAR(100),
    version INTEGER NOT NULL DEFAULT 1,
    filing_date TIMESTAMP,
    edgar_accession_number VARCHAR(100),
    published_at TIMESTAMP,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_disclosure_asset_id ON disclosure_documents(asset_id);
CREATE INDEX IF NOT EXISTS idx_disclosure_type ON disclosure_documents(document_type);
CREATE INDEX IF NOT EXISTS idx_disclosure_published_at ON disclosure_documents(published_at);

-- Tax Documents Table
CREATE TABLE IF NOT EXISTS tax_documents (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    asset_id UUID REFERENCES assets(id) ON DELETE CASCADE,
    tax_year INTEGER NOT NULL,
    document_type VARCHAR(50) NOT NULL, -- '1099_DIV', 'K1', '1099_B'
    document_url VARCHAR(500),
    amount DECIMAL(20, 2),
    generated_at TIMESTAMP NOT NULL DEFAULT NOW(),
    sent_to_irs BOOLEAN NOT NULL DEFAULT false,
    irs_filing_date TIMESTAMP,
    created_at TIMESTAMP NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_tax_docs_user_id ON tax_documents(user_id);
CREATE INDEX IF NOT EXISTS idx_tax_docs_asset_id ON tax_documents(asset_id);
CREATE INDEX IF NOT EXISTS idx_tax_docs_year ON tax_documents(tax_year);
CREATE INDEX IF NOT EXISTS idx_tax_docs_type ON tax_documents(document_type);

-- Add columns to users table
ALTER TABLE users ADD COLUMN IF NOT EXISTS is_accredited_investor BOOLEAN DEFAULT false;
ALTER TABLE users ADD COLUMN IF NOT EXISTS accredited_verified_at TIMESTAMP;
ALTER TABLE users ADD COLUMN IF NOT EXISTS accredited_expires_at TIMESTAMP;
ALTER TABLE users ADD COLUMN IF NOT EXISTS annual_income DECIMAL(20, 2);
ALTER TABLE users ADD COLUMN IF NOT EXISTS net_worth DECIMAL(20, 2);
ALTER TABLE users ADD COLUMN IF NOT EXISTS investor_type VARCHAR(50) DEFAULT 'RETAIL'; -- 'RETAIL', 'ACCREDITED', 'QUALIFIED_PURCHASER'

-- Add columns to assets table
ALTER TABLE assets ADD COLUMN IF NOT EXISTS exemption_type VARCHAR(50);
ALTER TABLE assets ADD COLUMN IF NOT EXISTS form_d_number VARCHAR(100);
ALTER TABLE assets ADD COLUMN IF NOT EXISTS max_offering_amount DECIMAL(20, 2);
ALTER TABLE assets ADD COLUMN IF NOT EXISTS current_offering_amount DECIMAL(20, 2) DEFAULT 0;
ALTER TABLE assets ADD COLUMN IF NOT EXISTS accredited_only BOOLEAN DEFAULT false;
ALTER TABLE assets ADD COLUMN IF NOT EXISTS state_registrations JSONB;

-- Create indexes on new asset columns
CREATE INDEX IF NOT EXISTS idx_assets_exemption_type ON assets(exemption_type);
CREATE INDEX IF NOT EXISTS idx_assets_accredited_only ON assets(accredited_only);

-- Create indexes on new user columns
CREATE INDEX IF NOT EXISTS idx_users_is_accredited ON users(is_accredited_investor);
CREATE INDEX IF NOT EXISTS idx_users_investor_type ON users(investor_type);

