-- Verification script for disclosure tables migration
-- Run this after applying the migration to verify tables were created correctly

\echo 'Verifying disclosure_documents table...'
SELECT 
    table_name,
    column_name,
    data_type,
    is_nullable,
    column_default
FROM information_schema.columns
WHERE table_name = 'disclosure_documents'
ORDER BY ordinal_position;

\echo ''
\echo 'Verifying material_events table...'
SELECT 
    table_name,
    column_name,
    data_type,
    is_nullable,
    column_default
FROM information_schema.columns
WHERE table_name = 'material_events'
ORDER BY ordinal_position;

\echo ''
\echo 'Verifying indexes...'
SELECT 
    tablename,
    indexname,
    indexdef
FROM pg_indexes
WHERE tablename IN ('disclosure_documents', 'material_events')
ORDER BY tablename, indexname;

\echo ''
\echo 'Verifying constraints...'
SELECT
    tc.table_name,
    tc.constraint_name,
    tc.constraint_type,
    cc.check_clause
FROM information_schema.table_constraints tc
LEFT JOIN information_schema.check_constraints cc
    ON tc.constraint_name = cc.constraint_name
WHERE tc.table_name IN ('disclosure_documents', 'material_events')
ORDER BY tc.table_name, tc.constraint_type, tc.constraint_name;

\echo ''
\echo 'Testing insert into disclosure_documents...'
INSERT INTO disclosure_documents (
    asset_id,
    exemption_id,
    document_type,
    filing_period,
    document_data,
    status,
    due_date
) VALUES (
    (SELECT id FROM assets LIMIT 1),
    (SELECT id FROM securities_exemptions LIMIT 1),
    'FORM_C',
    'Q1_2026',
    '{"test": "data"}'::jsonb,
    'DRAFT',
    NOW() + INTERVAL '30 days'
) RETURNING id;

\echo ''
\echo 'Testing insert into material_events...'
INSERT INTO material_events (
    asset_id,
    event_type,
    event_description,
    event_date,
    disclosure_required
) VALUES (
    (SELECT id FROM assets LIMIT 1),
    'MANAGEMENT_CHANGE',
    'Test material event',
    NOW(),
    TRUE
) RETURNING id;

\echo ''
\echo 'Cleaning up test data...'
DELETE FROM material_events WHERE event_description = 'Test material event';
DELETE FROM disclosure_documents WHERE document_data = '{"test": "data"}'::jsonb;

\echo ''
\echo 'Migration verification complete!'
