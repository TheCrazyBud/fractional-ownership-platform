-- Create market orders table for secondary market trading
-- Requirements: 5.1, 5.2

CREATE TABLE IF NOT EXISTS market_orders (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    order_id BIGINT NOT NULL,
    seller_address VARCHAR(255) NOT NULL,
    asset_id UUID NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
    mint VARCHAR(255) NOT NULL,
    escrow_account VARCHAR(255) NOT NULL,
    amount BIGINT NOT NULL,
    price_per_token BIGINT NOT NULL,
    payment_token VARCHAR(255) NOT NULL,
    status VARCHAR(50) NOT NULL DEFAULT 'ACTIVE',
    on_chain_order_address VARCHAR(255) NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW(),
    filled_at TIMESTAMP,
    cancelled_at TIMESTAMP,
    UNIQUE(seller_address, order_id)
);

CREATE INDEX IF NOT EXISTS idx_market_orders_seller ON market_orders(seller_address);
CREATE INDEX IF NOT EXISTS idx_market_orders_asset ON market_orders(asset_id);
CREATE INDEX IF NOT EXISTS idx_market_orders_status ON market_orders(status);
CREATE INDEX IF NOT EXISTS idx_market_orders_on_chain ON market_orders(on_chain_order_address);

COMMENT ON TABLE market_orders IS 'Secondary market sell orders';
COMMENT ON COLUMN market_orders.order_id IS 'Sequential order ID per seller';
COMMENT ON COLUMN market_orders.seller_address IS 'Solana wallet address of the seller';
COMMENT ON COLUMN market_orders.asset_id IS 'Reference to the asset being sold';
COMMENT ON COLUMN market_orders.mint IS 'Ownership token mint address';
COMMENT ON COLUMN market_orders.escrow_account IS 'Escrow token account holding locked tokens';
COMMENT ON COLUMN market_orders.amount IS 'Number of tokens being sold';
COMMENT ON COLUMN market_orders.price_per_token IS 'Price per token in lamports or smallest unit';
COMMENT ON COLUMN market_orders.payment_token IS 'Payment token mint (System Program for SOL)';
COMMENT ON COLUMN market_orders.status IS 'Order status: ACTIVE, FILLED, CANCELLED';
COMMENT ON COLUMN market_orders.on_chain_order_address IS 'Solana PDA address of the sell order account';
