-- Exemption Tracking Enhancements Migration
-- Adds offering_amounts table and enhances securities_exemptions table
-- for comprehensive exemption tracking and SEC EDGAR integration
-- Date: February 5, 2026
-- Task: 1.1 Create database migration for exemption tracking tables
-- Requirements: 1.9, 1.10

-- Add new columns to securities_exemptions table for enhanced tracking
ALTER TABLE securities_exemptions 
    ADD COLUMN IF NOT EXISTS exemption_rules JSONB,
    ADD COLUMN IF NOT EXISTS state_filing_status JSONB,
    ADD COLUMN IF NOT EXISTS edgar_filing_id VARCHAR(255),
    ADD COLUMN IF NOT EXISTS filing_confirmation JSONB;

-- Create offering_amounts table to track individual investments per exemption
CREATE TABLE IF NOT EXISTS offering_amounts (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    exemption_id UUID NOT NULL REFERENCES securities_exemptions(id) ON DELETE CASCADE,
    investor_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    amount DECIMAL(20, 2) NOT NULL CHECK (amount > 0),
    transaction_date TIMESTAMP NOT NULL DEFAULT NOW(),
    transaction_id UUID, -- Reference to payment/transaction if applicable
    notes TEXT,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW()
);

-- Create indexes for performance on offering_amounts table
CREATE INDEX IF NOT EXISTS idx_offering_amounts_exemption ON offering_amounts(exemption_id);
CREATE INDEX IF NOT EXISTS idx_offering_amounts_investor ON offering_amounts(investor_id);
CREATE INDEX IF NOT EXISTS idx_offering_amounts_transaction_date ON offering_amounts(transaction_date);
CREATE INDEX IF NOT EXISTS idx_offering_amounts_exemption_investor ON offering_amounts(exemption_id, investor_id);

-- Create index on new securities_exemptions columns for query performance
CREATE INDEX IF NOT EXISTS idx_securities_exemptions_edgar_filing ON securities_exemptions(edgar_filing_id) WHERE edgar_filing_id IS NOT NULL;

-- Add comments for documentation
COMMENT ON TABLE offering_amounts IS 'Tracks individual investment amounts per securities exemption for aggregate offering limit enforcement';
COMMENT ON COLUMN offering_amounts.exemption_id IS 'Reference to the securities exemption under which the investment was made';
COMMENT ON COLUMN offering_amounts.investor_id IS 'Reference to the investor making the investment';
COMMENT ON COLUMN offering_amounts.amount IS 'Investment amount in USD';
COMMENT ON COLUMN offering_amounts.transaction_date IS 'Date and time when the investment transaction occurred';

COMMENT ON COLUMN securities_exemptions.exemption_rules IS 'JSON object containing exemption-specific rules and requirements (e.g., investor limits, disclosure requirements)';
COMMENT ON COLUMN securities_exemptions.state_filing_status IS 'JSON object tracking state-by-state filing status and requirements';
COMMENT ON COLUMN securities_exemptions.edgar_filing_id IS 'SEC EDGAR filing identifier for Form D or other regulatory filings';
COMMENT ON COLUMN securities_exemptions.filing_confirmation IS 'JSON object containing filing confirmation details from SEC EDGAR';
