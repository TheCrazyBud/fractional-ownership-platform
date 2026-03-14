-- Add listing fee fields to assets table
-- Requirements 1.6, 1.7: Track listing fee payment status

ALTER TABLE assets
ADD COLUMN listing_fee_amount DECIMAL(20, 2),
ADD COLUMN listing_fee_paid BOOLEAN NOT NULL DEFAULT false,
ADD COLUMN listing_fee_paid_at TIMESTAMP,
ADD COLUMN published BOOLEAN NOT NULL DEFAULT false,
ADD COLUMN published_at TIMESTAMP;

-- Add index for querying published assets
CREATE INDEX idx_assets_published ON assets(published);

-- Add index for querying unpaid listing fees
CREATE INDEX idx_assets_listing_fee_paid ON assets(listing_fee_paid);

-- Add comment
COMMENT ON COLUMN assets.listing_fee_amount IS 'Calculated listing fee based on asset valuation';
COMMENT ON COLUMN assets.listing_fee_paid IS 'Whether the listing fee has been paid';
COMMENT ON COLUMN assets.listing_fee_paid_at IS 'Timestamp when listing fee was paid';
COMMENT ON COLUMN assets.published IS 'Whether the asset listing is published to marketplace';
COMMENT ON COLUMN assets.published_at IS 'Timestamp when asset was published';
