-- Simple Demo Data Seeder for Co-Ownership Marketplace
-- Creates 20 users and 5 assets with basic data

BEGIN;

-- Clean up existing demo data
DELETE FROM wallet_addresses WHERE user_id IN (SELECT id FROM users WHERE email LIKE '%@demo.marketplace.com');
DELETE FROM users WHERE email LIKE '%@demo.marketplace.com';
DELETE FROM assets WHERE title LIKE 'Demo%';

-- Insert 20 demo users
INSERT INTO users (id, email, kyc_status, jurisdiction_country, created_at, updated_at)
VALUES
    ('11111111-1111-1111-1111-111111111111', 'alice.johnson@demo.marketplace.com', 'APPROVED', 'US', NOW() - INTERVAL '90 days', NOW()),
    ('22222222-2222-2222-2222-222222222222', 'bob.smith@demo.marketplace.com', 'APPROVED', 'US', NOW() - INTERVAL '85 days', NOW()),
    ('33333333-3333-3333-3333-333333333333', 'charlie.brown@demo.marketplace.com', 'APPROVED', 'GB', NOW() - INTERVAL '80 days', NOW()),
    ('44444444-4444-4444-4444-444444444444', 'diana.prince@demo.marketplace.com', 'APPROVED', 'DE', NOW() - INTERVAL '75 days', NOW()),
    ('55555555-5555-5555-5555-555555555555', 'ethan.hunt@demo.marketplace.com', 'APPROVED', 'FR', NOW() - INTERVAL '70 days', NOW()),
    ('66666666-6666-6666-6666-666666666666', 'fiona.gallagher@demo.marketplace.com', 'APPROVED', 'CA', NOW() - INTERVAL '65 days', NOW()),
    ('77777777-7777-7777-7777-777777777777', 'george.washington@demo.marketplace.com', 'APPROVED', 'US', NOW() - INTERVAL '60 days', NOW()),
    ('88888888-8888-8888-8888-888888888888', 'hannah.montana@demo.marketplace.com', 'APPROVED', 'AU', NOW() - INTERVAL '55 days', NOW()),
    ('99999999-9999-9999-9999-999999999999', 'ian.malcolm@demo.marketplace.com', 'APPROVED', 'JP', NOW() - INTERVAL '50 days', NOW()),
    ('aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa', 'julia.roberts@demo.marketplace.com', 'APPROVED', 'IT', NOW() - INTERVAL '45 days', NOW()),
    ('bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb', 'kevin.hart@demo.marketplace.com', 'APPROVED', 'ES', NOW() - INTERVAL '40 days', NOW()),
    ('cccccccc-cccc-cccc-cccc-cccccccccccc', 'laura.croft@demo.marketplace.com', 'APPROVED', 'SG', NOW() - INTERVAL '35 days', NOW()),
    ('dddddddd-dddd-dddd-dddd-dddddddddddd', 'michael.scott@demo.marketplace.com', 'APPROVED', 'US', NOW() - INTERVAL '30 days', NOW()),
    ('eeeeeeee-eeee-eeee-eeee-eeeeeeeeeeee', 'nancy.drew@demo.marketplace.com', 'APPROVED', 'NL', NOW() - INTERVAL '25 days', NOW()),
    ('ffffffff-ffff-ffff-ffff-ffffffffffff', 'oliver.twist@demo.marketplace.com', 'APPROVED', 'CH', NOW() - INTERVAL '20 days', NOW()),
    ('10101010-1010-1010-1010-101010101010', 'patricia.jones@demo.marketplace.com', 'APPROVED', 'SE', NOW() - INTERVAL '15 days', NOW()),
    ('20202020-2020-2020-2020-202020202020', 'quincy.adams@demo.marketplace.com', 'APPROVED', 'NO', NOW() - INTERVAL '10 days', NOW()),
    ('30303030-3030-3030-3030-303030303030', 'rachel.green@demo.marketplace.com', 'APPROVED', 'DK', NOW() - INTERVAL '5 days', NOW()),
    ('40404040-4040-4040-4040-404040404040', 'samuel.jackson@demo.marketplace.com', 'APPROVED', 'BE', NOW() - INTERVAL '3 days', NOW()),
    ('50505050-5050-5050-5050-505050505050', 'tina.turner@demo.marketplace.com', 'APPROVED', 'AT', NOW() - INTERVAL '1 day', NOW());

-- Add wallet addresses for each user
INSERT INTO wallet_addresses (user_id, address, chain, verified, added_at)
VALUES
    ('11111111-1111-1111-1111-111111111111', 'DemoWallet1111111111111111111111111111111111', 'SOLANA', true, NOW() - INTERVAL '90 days'),
    ('22222222-2222-2222-2222-222222222222', 'DemoWallet2222222222222222222222222222222222', 'SOLANA', true, NOW() - INTERVAL '85 days'),
    ('33333333-3333-3333-3333-333333333333', 'DemoWallet3333333333333333333333333333333333', 'SOLANA', true, NOW() - INTERVAL '80 days'),
    ('44444444-4444-4444-4444-444444444444', 'DemoWallet4444444444444444444444444444444444', 'SOLANA', true, NOW() - INTERVAL '75 days'),
    ('55555555-5555-5555-5555-555555555555', 'DemoWallet5555555555555555555555555555555555', 'SOLANA', true, NOW() - INTERVAL '70 days'),
    ('66666666-6666-6666-6666-666666666666', 'DemoWallet6666666666666666666666666666666666', 'SOLANA', true, NOW() - INTERVAL '65 days'),
    ('77777777-7777-7777-7777-777777777777', 'DemoWallet7777777777777777777777777777777777', 'SOLANA', true, NOW() - INTERVAL '60 days'),
    ('88888888-8888-8888-8888-888888888888', 'DemoWallet8888888888888888888888888888888888', 'SOLANA', true, NOW() - INTERVAL '55 days'),
    ('99999999-9999-9999-9999-999999999999', 'DemoWallet9999999999999999999999999999999999', 'SOLANA', true, NOW() - INTERVAL '50 days'),
    ('aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa', 'DemoWalletAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA', 'SOLANA', true, NOW() - INTERVAL '45 days'),
    ('bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb', 'DemoWalletBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBB', 'SOLANA', true, NOW() - INTERVAL '40 days'),
    ('cccccccc-cccc-cccc-cccc-cccccccccccc', 'DemoWalletCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCC', 'SOLANA', true, NOW() - INTERVAL '35 days'),
    ('dddddddd-dddd-dddd-dddd-dddddddddddd', 'DemoWalletDDDDDDDDDDDDDDDDDDDDDDDDDDDDDDDDDD', 'SOLANA', true, NOW() - INTERVAL '30 days'),
    ('eeeeeeee-eeee-eeee-eeee-eeeeeeeeeeee', 'DemoWalletEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEE', 'SOLANA', true, NOW() - INTERVAL '25 days'),
    ('ffffffff-ffff-ffff-ffff-ffffffffffff', 'DemoWalletFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF', 'SOLANA', true, NOW() - INTERVAL '20 days'),
    ('10101010-1010-1010-1010-101010101010', 'DemoWallet1010101010101010101010101010101010', 'SOLANA', true, NOW() - INTERVAL '15 days'),
    ('20202020-2020-2020-2020-202020202020', 'DemoWallet2020202020202020202020202020202020', 'SOLANA', true, NOW() - INTERVAL '10 days'),
    ('30303030-3030-3030-3030-303030303030', 'DemoWallet3030303030303030303030303030303030', 'SOLANA', true, NOW() - INTERVAL '5 days'),
    ('40404040-4040-4040-4040-404040404040', 'DemoWallet4040404040404040404040404040404040', 'SOLANA', true, NOW() - INTERVAL '3 days'),
    ('50505050-5050-5050-5050-505050505050', 'DemoWallet5050505050505050505050505050505050', 'SOLANA', true, NOW() - INTERVAL '1 day');

-- Insert 5 high-value assets
INSERT INTO assets (id, asset_type, title, description, valuation, location_country, location_city, 
                    fraction_count, available_fractions, ownership_contract_address, ownership_chain, 
                    verification_status, published, created_at, updated_at)
VALUES
    ('a1111111-1111-1111-1111-111111111111', 
     'YACHT', 
     'Demo Luxury Yacht - Mediterranean Explorer', 
     'A stunning 120-foot luxury yacht perfect for Mediterranean cruising. Features 5 staterooms, professional crew quarters, and state-of-the-art navigation systems.',
     5000000.00,
     'MC',
     'Monaco',
     1000,
     250,
     'DemoYachtContract111111111111111111111111111',
     'SOLANA',
     'APPROVED',
     true,
     NOW() - INTERVAL '60 days',
     NOW()),
    
    ('a2222222-2222-2222-2222-222222222222',
     'COMMERCIAL_REAL_ESTATE',
     'Demo Prime Office Tower - Manhattan',
     'Class A office building in the heart of Manhattan. 25 floors, fully leased to Fortune 500 companies. Excellent rental yield.',
     25000000.00,
     'US',
     'New York',
     5000,
     1200,
     'DemoBuildingContract222222222222222222222222',
     'SOLANA',
     'APPROVED',
     true,
     NOW() - INTERVAL '55 days',
     NOW()),
    
    ('a3333333-3333-3333-3333-333333333333',
     'SHIP',
     'Demo Container Vessel - Pacific Trader',
     'Modern container ship with 8,000 TEU capacity. Currently under long-term charter to major shipping line.',
     15000000.00,
     'SG',
     'Singapore',
     3000,
     800,
     'DemoShipContract333333333333333333333333333',
     'SOLANA',
     'APPROVED',
     true,
     NOW() - INTERVAL '50 days',
     NOW()),
    
    ('a4444444-4444-4444-4444-444444444444',
     'HOSPITALITY',
     'Demo Beachfront Resort - Maldives Paradise',
     '50-villa luxury resort in the Maldives. Includes spa, restaurants, and water sports center. High occupancy rates year-round.',
     30000000.00,
     'MV',
     'Male',
     6000,
     1500,
     'DemoResortContract444444444444444444444444444',
     'SOLANA',
     'APPROVED',
     true,
     NOW() - INTERVAL '45 days',
     NOW()),
    
    ('a5555555-5555-5555-5555-555555555555',
     'AIRCRAFT',
     'Demo Business Jet - Gulfstream G650',
     'Top-of-the-line business jet with intercontinental range. Seats 18 passengers in luxury configuration.',
     8000000.00,
     'US',
     'Miami',
     1600,
     400,
     'DemoJetContract555555555555555555555555555555',
     'SOLANA',
     'APPROVED',
     true,
     NOW() - INTERVAL '40 days',
     NOW());

-- Add ownership records (using owner_address from wallet_addresses)
INSERT INTO ownership_records (asset_id, owner_address, fraction_count, ownership_percentage, acquired_at, updated_at)
VALUES
    -- Yacht ownership
    ('a1111111-1111-1111-1111-111111111111', 'DemoWallet1111111111111111111111111111111111', 100, 10.00, NOW() - INTERVAL '58 days', NOW()),
    ('a1111111-1111-1111-1111-111111111111', 'DemoWallet2222222222222222222222222222222222', 80, 8.00, NOW() - INTERVAL '57 days', NOW()),
    ('a1111111-1111-1111-1111-111111111111', 'DemoWallet3333333333333333333333333333333333', 75, 7.50, NOW() - INTERVAL '56 days', NOW()),
    ('a1111111-1111-1111-1111-111111111111', 'DemoWallet4444444444444444444444444444444444', 70, 7.00, NOW() - INTERVAL '55 days', NOW()),
    ('a1111111-1111-1111-1111-111111111111', 'DemoWallet5555555555555555555555555555555555', 65, 6.50, NOW() - INTERVAL '54 days', NOW()),
    
    -- Office Building ownership
    ('a2222222-2222-2222-2222-222222222222', 'DemoWallet1111111111111111111111111111111111', 300, 6.00, NOW() - INTERVAL '53 days', NOW()),
    ('a2222222-2222-2222-2222-222222222222', 'DemoWallet2222222222222222222222222222222222', 280, 5.60, NOW() - INTERVAL '52 days', NOW()),
    ('a2222222-2222-2222-2222-222222222222', 'DemoWallet3333333333333333333333333333333333', 260, 5.20, NOW() - INTERVAL '51 days', NOW()),
    ('a2222222-2222-2222-2222-222222222222', 'DemoWallet4444444444444444444444444444444444', 240, 4.80, NOW() - INTERVAL '50 days', NOW()),
    ('a2222222-2222-2222-2222-222222222222', 'DemoWallet5555555555555555555555555555555555', 220, 4.40, NOW() - INTERVAL '49 days', NOW()),
    
    -- Cargo Ship ownership
    ('a3333333-3333-3333-3333-333333333333', 'DemoWallet6666666666666666666666666666666666', 200, 6.67, NOW() - INTERVAL '48 days', NOW()),
    ('a3333333-3333-3333-3333-333333333333', 'DemoWallet7777777777777777777777777777777777', 180, 6.00, NOW() - INTERVAL '47 days', NOW()),
    ('a3333333-3333-3333-3333-333333333333', 'DemoWallet8888888888888888888888888888888888', 160, 5.33, NOW() - INTERVAL '46 days', NOW()),
    
    -- Resort ownership
    ('a4444444-4444-4444-4444-444444444444', 'DemoWallet9999999999999999999999999999999999', 400, 6.67, NOW() - INTERVAL '43 days', NOW()),
    ('a4444444-4444-4444-4444-444444444444', 'DemoWalletAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA', 380, 6.33, NOW() - INTERVAL '42 days', NOW()),
    ('a4444444-4444-4444-4444-444444444444', 'DemoWalletBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBB', 360, 6.00, NOW() - INTERVAL '41 days', NOW()),
    
    -- Private Jet ownership
    ('a5555555-5555-5555-5555-555555555555', 'DemoWalletCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCC', 150, 9.38, NOW() - INTERVAL '38 days', NOW()),
    ('a5555555-5555-5555-5555-555555555555', 'DemoWalletDDDDDDDDDDDDDDDDDDDDDDDDDDDDDDDDDD', 140, 8.75, NOW() - INTERVAL '37 days', NOW()),
    ('a5555555-5555-5555-5555-555555555555', 'DemoWalletEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEE', 130, 8.13, NOW() - INTERVAL '36 days', NOW());

-- Add compliance records for all users
INSERT INTO compliance_records (user_id, record_type, data, created_at, expires_at)
SELECT 
    id,
    'KYC',
    jsonb_build_object(
        'provider', 'SUMSUB',
        'status', 'APPROVED',
        'reference_id', 'DEMO_KYC_' || SUBSTRING(id::text, 1, 8),
        'verified_at', (created_at + INTERVAL '1 day')::text
    ),
    created_at + INTERVAL '1 day',
    created_at + INTERVAL '365 days'
FROM users WHERE email LIKE '%@demo.marketplace.com';

INSERT INTO compliance_records (user_id, record_type, data, created_at)
SELECT 
    id,
    'AML',
    jsonb_build_object(
        'provider', 'CHAINALYSIS',
        'status', 'APPROVED',
        'reference_id', 'DEMO_AML_' || SUBSTRING(id::text, 1, 8),
        'verified_at', (created_at + INTERVAL '1 day')::text
    ),
    created_at + INTERVAL '1 day'
FROM users WHERE email LIKE '%@demo.marketplace.com';

COMMIT;

-- Display summary
\echo ''
\echo '========================================='
\echo 'DEMO DATA SEEDING COMPLETE'
\echo '========================================='
\echo ''

SELECT COUNT(*) as "Demo Users Created" FROM users WHERE email LIKE '%@demo.marketplace.com';
SELECT COUNT(*) as "Assets Created" FROM assets WHERE title LIKE 'Demo%';
SELECT COUNT(*) as "Ownership Records" FROM ownership_records;
SELECT COUNT(*) as "Compliance Records" FROM compliance_records WHERE user_id IN (SELECT id FROM users WHERE email LIKE '%@demo.marketplace.com');

\echo ''
\echo 'Asset Distribution:'
SELECT 
    a.title as "Asset",
    COUNT(o.id) as "Owners",
    SUM(o.fraction_count) as "Fractions Sold",
    a.available_fractions as "Available"
FROM assets a
LEFT JOIN ownership_records o ON a.id = o.asset_id
WHERE a.title LIKE 'Demo%'
GROUP BY a.id, a.title, a.available_fractions
ORDER BY a.title;
