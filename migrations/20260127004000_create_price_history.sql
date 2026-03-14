-- Create price_history table for storing all oracle price queries
-- This table provides an audit trail for all price queries made by the oracle service
-- Requirements: 10.7 - Maintain price history for audit and dispute resolution

CREATE TABLE price_history (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    
    -- Currency pair (e.g., "BTC/USD", "ETH/USD", "SOL/USD")
    currency_pair VARCHAR(20) NOT NULL,
    
    -- Price value in USD
    price DECIMAL(30, 18) NOT NULL,
    
    -- Oracle source that provided this price
    source VARCHAR(100) NOT NULL,
    
    -- Timestamp when the price was queried
    queried_at TIMESTAMP NOT NULL DEFAULT NOW(),
    
    -- Optional: If this price was part of an aggregation
    aggregation_id UUID,
    
    -- Optional: Median price if this was part of an aggregation
    median_price DECIMAL(30, 18),
    
    -- Optional: Divergence percentage if part of aggregation
    divergence_percentage DECIMAL(10, 6),
    
    -- Optional: Whether manual review was required
    requires_manual_review BOOLEAN DEFAULT false,
    
    -- Optional: Associated payment ID if this price was used for a payment
    payment_id VARCHAR(255),
    
    -- Metadata for additional context (JSON)
    metadata JSONB,
    
    -- Index for efficient queries
    created_at TIMESTAMP NOT NULL DEFAULT NOW()
);

-- Indexes for efficient querying
CREATE INDEX idx_price_history_currency_pair ON price_history(currency_pair);
CREATE INDEX idx_price_history_source ON price_history(source);
CREATE INDEX idx_price_history_queried_at ON price_history(queried_at DESC);
CREATE INDEX idx_price_history_aggregation_id ON price_history(aggregation_id) WHERE aggregation_id IS NOT NULL;
CREATE INDEX idx_price_history_payment_id ON price_history(payment_id) WHERE payment_id IS NOT NULL;
CREATE INDEX idx_price_history_manual_review ON price_history(requires_manual_review) WHERE requires_manual_review = true;

-- Comment on table
COMMENT ON TABLE price_history IS 'Audit trail of all oracle price queries for compliance and dispute resolution';
COMMENT ON COLUMN price_history.currency_pair IS 'Currency pair identifier (e.g., BTC/USD, ETH/USD, SOL/USD)';
COMMENT ON COLUMN price_history.price IS 'Price value in USD with high precision';
COMMENT ON COLUMN price_history.source IS 'Oracle source name (e.g., CoinGecko, Binance, Chainlink, Pyth)';
COMMENT ON COLUMN price_history.aggregation_id IS 'Groups multiple oracle queries that were aggregated together';
COMMENT ON COLUMN price_history.median_price IS 'Calculated median price when multiple oracles were queried';
COMMENT ON COLUMN price_history.divergence_percentage IS 'Price divergence percentage when multiple oracles were queried';
COMMENT ON COLUMN price_history.requires_manual_review IS 'Flag indicating if divergence exceeded 5% threshold';
COMMENT ON COLUMN price_history.payment_id IS 'Links price query to a specific payment transaction';
