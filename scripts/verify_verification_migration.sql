-- Verification script for Task 2.1: Verification Enhancements Migration
-- This script verifies that all required columns and tables were created

-- Check that new columns exist in accredited_investor_verifications table
SELECT 
    column_name, 
    data_type, 
    is_nullable,
    column_default
FROM information_schema.columns
WHERE table_name = 'accredited_investor_verifications'
    AND column_name IN (
        'third_party_verification_id',
        'third_party_response',
        'rejection_reason',
        'reviewer_id',
        'reviewed_at'
    )
ORDER BY column_name;

-- Check that verification_expiration_checks table exists
SELECT 
    column_name, 
    data_type, 
    is_nullable
FROM information_schema.columns
WHERE table_name = 'verification_expiration_checks'
ORDER BY ordinal_position;

-- Check that indexes were created
SELECT 
    indexname,
    indexdef
FROM pg_indexes
WHERE tablename IN ('accredited_investor_verifications', 'verification_expiration_checks')
    AND indexname IN (
        'idx_accredited_third_party_id',
        'idx_accredited_reviewer_id',
        'idx_expiration_checks_verification_id',
        'idx_expiration_checks_check_date',
        'idx_expiration_checks_was_expired'
    )
ORDER BY indexname;

-- Check table comments
SELECT 
    obj_description('verification_expiration_checks'::regclass) as table_comment;

-- Check column comments
SELECT 
    col_description('accredited_investor_verifications'::regclass, 
        (SELECT ordinal_position 
         FROM information_schema.columns 
         WHERE table_name = 'accredited_investor_verifications' 
         AND column_name = 'third_party_verification_id')) as third_party_verification_id_comment,
    col_description('accredited_investor_verifications'::regclass, 
        (SELECT ordinal_position 
         FROM information_schema.columns 
         WHERE table_name = 'accredited_investor_verifications' 
         AND column_name = 'rejection_reason')) as rejection_reason_comment;
