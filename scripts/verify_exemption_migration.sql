-- Verification script for exemption tracking migration
-- Checks that all tables and columns were created correctly

-- Check offering_amounts table exists and has correct structure
SELECT 
    table_name,
    column_name,
    data_type,
    is_nullable
FROM information_schema.columns
WHERE table_name = 'offering_amounts'
ORDER BY ordinal_position;

-- Check new columns in securities_exemptions table
SELECT 
    column_name,
    data_type,
    is_nullable
FROM information_schema.columns
WHERE table_name = 'securities_exemptions'
    AND column_name IN ('exemption_rules', 'state_filing_status', 'edgar_filing_id', 'filing_confirmation')
ORDER BY column_name;

-- Check indexes on offering_amounts table
SELECT 
    indexname,
    indexdef
FROM pg_indexes
WHERE tablename = 'offering_amounts'
ORDER BY indexname;

-- Check index on securities_exemptions edgar_filing_id
SELECT 
    indexname,
    indexdef
FROM pg_indexes
WHERE tablename = 'securities_exemptions'
    AND indexname = 'idx_securities_exemptions_edgar_filing'
ORDER BY indexname;

-- Count existing records (should be 0 for new table)
SELECT 
    'offering_amounts' as table_name,
    COUNT(*) as record_count
FROM offering_amounts;
