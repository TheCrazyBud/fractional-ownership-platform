-- Verification script for state compliance migration
-- Run this after applying migration to verify tables were created correctly

\echo 'Verifying state_registrations table...'
SELECT 
    column_name, 
    data_type, 
    is_nullable,
    column_default
FROM information_schema.columns 
WHERE table_name = 'state_registrations'
ORDER BY ordinal_position;

\echo ''
\echo 'Verifying state_exemption_rules table...'
SELECT 
    column_name, 
    data_type, 
    is_nullable,
    column_default
FROM information_schema.columns 
WHERE table_name = 'state_exemption_rules'
ORDER BY ordinal_position;

\echo ''
\echo 'Verifying indexes...'
SELECT 
    tablename,
    indexname,
    indexdef
FROM pg_indexes 
WHERE tablename IN ('state_registrations', 'state_exemption_rules')
ORDER BY tablename, indexname;

\echo ''
\echo 'Verifying foreign key constraints...'
SELECT
    tc.table_name,
    kcu.column_name,
    ccu.table_name AS foreign_table_name,
    ccu.column_name AS foreign_column_name
FROM information_schema.table_constraints AS tc
JOIN information_schema.key_column_usage AS kcu
    ON tc.constraint_name = kcu.constraint_name
JOIN information_schema.constraint_column_usage AS ccu
    ON ccu.constraint_name = tc.constraint_name
WHERE tc.constraint_type = 'FOREIGN KEY'
    AND tc.table_name IN ('state_registrations', 'state_exemption_rules')
ORDER BY tc.table_name;

\echo ''
\echo 'Verifying unique constraints...'
SELECT
    tc.table_name,
    tc.constraint_name,
    kcu.column_name
FROM information_schema.table_constraints AS tc
JOIN information_schema.key_column_usage AS kcu
    ON tc.constraint_name = kcu.constraint_name
WHERE tc.constraint_type = 'UNIQUE'
    AND tc.table_name IN ('state_registrations', 'state_exemption_rules')
ORDER BY tc.table_name;

\echo ''
\echo 'Checking seeded state exemption rules...'
SELECT 
    state_code,
    exemption_type,
    requires_filing,
    filing_fee
FROM state_exemption_rules
ORDER BY state_code, exemption_type;

\echo ''
\echo 'State compliance migration verification complete!'
