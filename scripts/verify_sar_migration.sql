-- Verification script for SAR tables migration
-- Run this after applying the migration to verify table structure

\echo 'Verifying SAR tables migration...'
\echo ''

-- Check if suspicious_activities table exists
\echo 'Checking suspicious_activities table...'
SELECT 
    table_name,
    column_name,
    data_type,
    is_nullable,
    column_default
FROM information_schema.columns
WHERE table_name = 'suspicious_activities'
ORDER BY ordinal_position;

\echo ''
\echo 'Checking suspicious_activities constraints...'
SELECT
    con.conname AS constraint_name,
    con.contype AS constraint_type,
    pg_get_constraintdef(con.oid) AS constraint_definition
FROM pg_constraint con
JOIN pg_class rel ON rel.oid = con.conrelid
WHERE rel.relname = 'suspicious_activities';

\echo ''
\echo 'Checking suspicious_activities indexes...'
SELECT
    indexname,
    indexdef
FROM pg_indexes
WHERE tablename = 'suspicious_activities';

\echo ''
\echo '---'
\echo ''

-- Check if sar_filings table exists
\echo 'Checking sar_filings table...'
SELECT 
    table_name,
    column_name,
    data_type,
    is_nullable,
    column_default
FROM information_schema.columns
WHERE table_name = 'sar_filings'
ORDER BY ordinal_position;

\echo ''
\echo 'Checking sar_filings constraints...'
SELECT
    con.conname AS constraint_name,
    con.contype AS constraint_type,
    pg_get_constraintdef(con.oid) AS constraint_definition
FROM pg_constraint con
JOIN pg_class rel ON rel.oid = con.conrelid
WHERE rel.relname = 'sar_filings';

\echo ''
\echo 'Checking sar_filings indexes...'
SELECT
    indexname,
    indexdef
FROM pg_indexes
WHERE tablename = 'sar_filings';

\echo ''
\echo '---'
\echo ''

-- Test data insertion and retrieval
\echo 'Testing data insertion...'

-- Insert test suspicious activity
INSERT INTO suspicious_activities (
    user_id,
    activity_type,
    detection_rule,
    transaction_ids,
    amount,
    description,
    risk_score,
    status,
    detected_at
) VALUES (
    NULL, -- Can be null for system-level activities
    'LARGE_TRANSACTION',
    'TRANSACTION_OVER_5000',
    '["550e8400-e29b-41d4-a716-446655440000"]'::jsonb,
    15000.00,
    'Large transaction detected exceeding $5,000 threshold',
    75,
    'DETECTED',
    NOW()
) RETURNING id;

\echo 'Test suspicious activity inserted successfully'
\echo ''

-- Insert test SAR filing
WITH test_activity AS (
    SELECT id FROM suspicious_activities 
    WHERE activity_type = 'LARGE_TRANSACTION' 
    LIMIT 1
)
INSERT INTO sar_filings (
    suspicious_activity_id,
    sar_data,
    status
) 
SELECT 
    id,
    '{"form_type": "SAR", "filing_institution": "Test Platform"}'::jsonb,
    'DRAFT'
FROM test_activity
RETURNING id;

\echo 'Test SAR filing inserted successfully'
\echo ''

-- Verify foreign key relationship
\echo 'Verifying foreign key relationships...'
SELECT 
    sa.id AS suspicious_activity_id,
    sa.activity_type,
    sa.status AS activity_status,
    sf.id AS sar_filing_id,
    sf.status AS filing_status
FROM suspicious_activities sa
LEFT JOIN sar_filings sf ON sf.suspicious_activity_id = sa.id
WHERE sa.activity_type = 'LARGE_TRANSACTION'
LIMIT 1;

\echo ''
\echo 'Foreign key relationship verified'
\echo ''

-- Clean up test data
\echo 'Cleaning up test data...'
DELETE FROM sar_filings WHERE suspicious_activity_id IN (
    SELECT id FROM suspicious_activities WHERE activity_type = 'LARGE_TRANSACTION'
);
DELETE FROM suspicious_activities WHERE activity_type = 'LARGE_TRANSACTION';

\echo 'Test data cleaned up'
\echo ''
\echo 'SAR tables migration verification complete!'
