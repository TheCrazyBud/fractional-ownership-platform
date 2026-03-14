-- Migration: Add Tax Reporting Tables
-- Description: Creates tables for tax document generation and filing
-- Requirements: 11.8

-- Tax documents table
CREATE TABLE IF NOT EXISTS tax_documents (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id),
    tax_year INTEGER NOT NULL,
    document_type VARCHAR(50) NOT NULL, -- '1099_DIV', 'K1', '1099_B'
    document_data JSONB NOT NULL,
    pdf_url TEXT,
    irs_filing_id VARCHAR(255),
    status VARCHAR(50) NOT NULL DEFAULT 'DRAFT', -- 'DRAFT', 'GENERATED', 'FILED', 'DELIVERED'
    generated_at TIMESTAMP,
    filed_at TIMESTAMP,
    delivered_at TIMESTAMP,
    created_at TIMESTAMP DEFAULT NOW(),
    updated_at TIMESTAMP DEFAULT NOW()
);

-- Dividend distributions table
CREATE TABLE IF NOT EXISTS dividend_distributions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id),
    asset_id UUID NOT NULL REFERENCES assets(id),
    distribution_date DATE NOT NULL,
    amount DECIMAL(20, 2) NOT NULL,
    distribution_type VARCHAR(50) NOT NULL, -- 'ORDINARY', 'QUALIFIED', 'CAPITAL_GAIN'
    tax_year INTEGER NOT NULL,
    created_at TIMESTAMP DEFAULT NOW()
);

-- Securities sales table
CREATE TABLE IF NOT EXISTS securities_sales (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id),
    asset_id UUID NOT NULL REFERENCES assets(id),
    sale_date DATE NOT NULL,
    quantity DECIMAL(20, 8) NOT NULL,
    sale_price DECIMAL(20, 2) NOT NULL,
    cost_basis DECIMAL(20, 2) NOT NULL,
    gain_loss DECIMAL(20, 2) NOT NULL,
    holding_period VARCHAR(50) NOT NULL, -- 'SHORT_TERM', 'LONG_TERM'
    tax_year INTEGER NOT NULL,
    created_at TIMESTAMP DEFAULT NOW()
);

-- Indexes for performance
CREATE INDEX IF NOT EXISTS idx_tax_documents_user ON tax_documents(user_id);
CREATE INDEX IF NOT EXISTS idx_tax_documents_year ON tax_documents(tax_year);
CREATE INDEX IF NOT EXISTS idx_tax_documents_status ON tax_documents(status);
CREATE INDEX IF NOT EXISTS idx_dividend_distributions_user ON dividend_distributions(user_id);
CREATE INDEX IF NOT EXISTS idx_dividend_distributions_year ON dividend_distributions(tax_year);
CREATE INDEX IF NOT EXISTS idx_securities_sales_user ON securities_sales(user_id);
CREATE INDEX IF NOT EXISTS idx_securities_sales_year ON securities_sales(tax_year);

-- Comments
COMMENT ON TABLE tax_documents IS 'Stores generated tax documents for investors';
COMMENT ON TABLE dividend_distributions IS 'Tracks dividend distributions for 1099-DIV generation';
COMMENT ON TABLE securities_sales IS 'Tracks securities sales for 1099-B generation';
