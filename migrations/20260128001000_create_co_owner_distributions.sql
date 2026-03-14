-- Create co_owner_distributions table for tracking individual distribution amounts
-- Requirements 8.2, 8.3: Calculate each co-owner's share proportionally

CREATE TABLE IF NOT EXISTS co_owner_distributions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    distribution_id UUID NOT NULL REFERENCES revenue_distributions(id) ON DELETE CASCADE,
    owner_address VARCHAR(255) NOT NULL,
    ownership_percentage DECIMAL(10, 6) NOT NULL,
    distribution_amount DECIMAL(20, 2) NOT NULL,
    status VARCHAR(50) NOT NULL DEFAULT 'PENDING',
    transferred_at TIMESTAMP,
    tx_hash VARCHAR(255),
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW(),
    
    CONSTRAINT co_owner_distributions_distribution_owner_unique UNIQUE (distribution_id, owner_address)
);

-- Indexes for performance
CREATE INDEX idx_co_owner_distributions_distribution_id ON co_owner_distributions(distribution_id);
CREATE INDEX idx_co_owner_distributions_owner_address ON co_owner_distributions(owner_address);
CREATE INDEX idx_co_owner_distributions_status ON co_owner_distributions(status);

-- Comments
COMMENT ON TABLE co_owner_distributions IS 'Individual co-owner distribution amounts for revenue sharing';
COMMENT ON COLUMN co_owner_distributions.distribution_id IS 'Reference to the parent revenue distribution';
COMMENT ON COLUMN co_owner_distributions.owner_address IS 'Wallet address of the co-owner';
COMMENT ON COLUMN co_owner_distributions.ownership_percentage IS 'Co-owner ownership percentage at time of distribution';
COMMENT ON COLUMN co_owner_distributions.distribution_amount IS 'Amount to be distributed to this co-owner';
COMMENT ON COLUMN co_owner_distributions.status IS 'Status: PENDING, PROCESSING, COMPLETED, FAILED';
COMMENT ON COLUMN co_owner_distributions.transferred_at IS 'Timestamp when funds were transferred';
COMMENT ON COLUMN co_owner_distributions.tx_hash IS 'Blockchain transaction hash for the transfer';
