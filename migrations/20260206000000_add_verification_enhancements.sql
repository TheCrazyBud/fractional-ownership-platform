-- Accredited Investor Verification Enhancements Migration
-- Adds third-party verification tracking and expiration checking capabilities
-- Date: February 6, 2026
-- Task: 2.1 Create database migration for verification enhancements
-- Requirements: 2.5, 2.9, 2.10

-- Add columns to accredited_investor_verifications table for third-party verification
ALTER TABLE accredited_investor_verifications 
    ADD COLUMN IF NOT EXISTS third_party_verification_id TEXT,
    ADD COLUMN IF NOT EXISTS third_party_response JSONB,
    ADD COLUMN IF NOT EXISTS rejection_reason TEXT,
    ADD COLUMN IF NOT EXISTS reviewer_id UUID REFERENCES users(id),
    ADD COLUMN IF NOT EXISTS reviewed_at TIMESTAMP;

-- Create index on third_party_verification_id for lookups
CREATE INDEX IF NOT EXISTS idx_accredited_third_party_id 
    ON accredited_investor_verifications(third_party_verification_id);

-- Create index on reviewer_id for audit queries
CREATE INDEX IF NOT EXISTS idx_accredited_reviewer_id 
    ON accredited_investor_verifications(reviewer_id);

-- Create verification_expiration_checks table for tracking expiration monitoring
CREATE TABLE IF NOT EXISTS verification_expiration_checks (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    verification_id UUID NOT NULL REFERENCES accredited_investor_verifications(id) ON DELETE CASCADE,
    check_date TIMESTAMP NOT NULL DEFAULT NOW(),
    was_expired BOOLEAN NOT NULL,
    action_taken VARCHAR(50), -- 'EXPIRED', 'WARNING_SENT', 'NO_ACTION'
    notification_sent BOOLEAN NOT NULL DEFAULT false,
    created_at TIMESTAMP NOT NULL DEFAULT NOW()
);

-- Create indexes for verification_expiration_checks
CREATE INDEX IF NOT EXISTS idx_expiration_checks_verification_id 
    ON verification_expiration_checks(verification_id);

CREATE INDEX IF NOT EXISTS idx_expiration_checks_check_date 
    ON verification_expiration_checks(check_date);

CREATE INDEX IF NOT EXISTS idx_expiration_checks_was_expired 
    ON verification_expiration_checks(was_expired);

-- Add comment to document the purpose of new columns
COMMENT ON COLUMN accredited_investor_verifications.third_party_verification_id IS 
    'External verification ID from third-party service (e.g., VerifyInvestor)';

COMMENT ON COLUMN accredited_investor_verifications.third_party_response IS 
    'Complete response data from third-party verification service';

COMMENT ON COLUMN accredited_investor_verifications.rejection_reason IS 
    'Human-readable explanation for why verification was rejected';

COMMENT ON COLUMN accredited_investor_verifications.reviewer_id IS 
    'User ID of compliance officer who manually reviewed this verification';

COMMENT ON COLUMN accredited_investor_verifications.reviewed_at IS 
    'Timestamp when manual review was completed';

COMMENT ON TABLE verification_expiration_checks IS 
    'Tracks automated expiration checks for accredited investor verifications (90-day expiration)';

-- Rollback/Down Migration (commented out, uncomment to rollback)
-- DROP TABLE IF EXISTS verification_expiration_checks;
-- DROP INDEX IF EXISTS idx_accredited_third_party_id;
-- DROP INDEX IF EXISTS idx_accredited_reviewer_id;
-- ALTER TABLE accredited_investor_verifications 
--     DROP COLUMN IF EXISTS third_party_verification_id,
--     DROP COLUMN IF EXISTS third_party_response,
--     DROP COLUMN IF EXISTS rejection_reason,
--     DROP COLUMN IF EXISTS reviewer_id,
--     DROP COLUMN IF EXISTS reviewed_at;
