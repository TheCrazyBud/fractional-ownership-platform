-- Add fraction locking support for double-spend prevention
-- This migration adds fields to track locked fractions during payment processing

-- Add locked_fractions column to payments table to track how many fractions are locked
ALTER TABLE payments ADD COLUMN IF NOT EXISTS fraction_count INTEGER NOT NULL DEFAULT 0;
ALTER TABLE payments ADD COLUMN IF NOT EXISTS fractions_locked BOOLEAN NOT NULL DEFAULT false;
ALTER TABLE payments ADD COLUMN IF NOT EXISTS lock_released_at TIMESTAMP;

-- Add index for querying locked payments
CREATE INDEX IF NOT EXISTS idx_payments_fractions_locked ON payments(asset_id, fractions_locked) WHERE fractions_locked = true;

-- Add comment explaining the locking mechanism
COMMENT ON COLUMN payments.fraction_count IS 'Number of fractions being purchased in this payment';
COMMENT ON COLUMN payments.fractions_locked IS 'Whether fractions are currently locked for this payment';
COMMENT ON COLUMN payments.lock_released_at IS 'Timestamp when the lock was released (payment completed or expired)';

