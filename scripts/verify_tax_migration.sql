-- Verification script for tax reporting migration
-- Run this after applying migration to verify tables were created correctly

\echo 'Verifying tax_documents table...'
SELECT 
    column_name, 
    data_type, 
    is_nullable,
    column_default
FROM information_schema.columns 
WHERE table_name = 'tax_documents'
ORDER BY ordinal_position;

\echo ''
\echo 'Verifying dividend_distributions table...'
SELECT 
    column_name, 
    data_type, 
    is_nullable,
    column_default
FROM information_schema.columns 
WHERE table_name = 'dividend_distributions'
ORDER BY ordinal_position;

\echo ''
\echo 'Verifying securities_sales table...'
SELECT 
    column_name, 
    data_type, 
    is_nullable,
    column_default
FROM information_schema.columns 
WHERE table_name = 'securities_sales'
ORDER BY ordinal_position;

\echo ''
\echo 'Verifying indexes...'
SELECT 
    tablename,
    indexname,
    indexdef
FROM pg_indexes 
WHERE tablename IN ('tax_documents', 'dividend_distributions', 'securities_sales')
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
    AND tc.table_name IN ('tax_documents', 'dividend_distributions', 'securities_sales')
ORDER BY tc.table_name;

\echo ''
\echo 'Tax reporting migration verification complete!'
