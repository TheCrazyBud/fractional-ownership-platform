-- Demo Data Seeder for Co-Ownership Marketplace
-- This script populates the database with 20 demo users and 5 assets

BEGIN;

-- Clean up existing demo data (if any)
DELETE FROM compliance_records WHERE user_id IN (SELECT id FROM users WHERE email LIKE '%@demo.marketplace.com');
DELETE FROM ownership_records WHERE user_id IN (SELECT id FROM users WHERE email LIKE '%@demo.marketplace.com');
DELETE FROM wallet_addresses WHERE user_id IN (SELECT id FROM users WHERE email LIKE '%@demo.marketplace.com');
DELETE FROM users WHERE email LIKE '%@demo.marketplace.com';
DELETE FROM assets WHERE title LIKE 'Demo%';

-- Insert 20 demo users from different countries
INSERT INTO users (id, email, kyc_status, jurisdiction_country, jurisdiction_state, created_at, updated_at)
VALUES
    ('11111111-1111-1111-1111-111111111111', 'alice.johnson@demo.marketplace.com', 'APPROVED', 'US', 'CA', NOW() - INTERVAL '90 days', NOW()),
    ('22222222-2222-2222-2222-222222222222', 'bob.smith@demo.marketplace.com', 'APPROVED', 'US', 'NY', NOW() - INTERVAL '85 days', NOW()),
    ('33333333-3333-3333-3333-333333333333', 'charlie.brown@demo.marketplace.com', 'APPROVED', 'GB', NULL, NOW() - INTERVAL '80 days', NOW()),
    ('44444444-4444-4444-4444-444444444444', 'diana.prince@demo.marketplace.com', 'APPROVED', 'DE', NULL, NOW() - INTERVAL '75 days', NOW()),
    ('55555555-5555-5555-5555-555555555555', 'ethan.hunt@demo.marketplace.com', 'APPROVED', 'FR', NULL, NOW() - INTERVAL '70 days', NOW()),
    ('66666666-6666-6666-6666-666666666666', 'fiona.gallagher@demo.marketplace.com', 'APPROVED', 'CA', 'ON', NOW() - INTERVAL '65 days', NOW()),
    ('77777777-7777-7777-7777-777777777777', 'george.washington@demo.marketplace.com', 'APPROVED', 'US', 'TX', NOW() - INTERVAL '60 days', NOW()),
    ('88888888-8888-8888-8888-888888888888', 'hannah.montana@demo.marketplace.com', 'APPROVED', 'AU', 'NSW', NOW() - INTERVAL '55 days', NOW()),
    ('99999999-9999-9999-9999-999999999999', 'ian.malcolm@demo.marketplace.com', 'APPROVED', 'JP', NULL, NOW() - INTERVAL '50 days', NOW()),
    ('aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa', 'julia.roberts@demo.marketplace.com', 'APPROVED', 'IT', NULL, NOW() - INTERVAL '45 days', NOW()),
    ('bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb', 'kevin.hart@demo.marketplace.com', 'APPROVED', 'ES', NULL, NOW() - INTERVAL '40 days', NOW()),
    ('cccccccc-cccc-cccc-cccc-cccccccccccc', 'laura.croft@demo.marketplace.com', 'APPROVED', 'SG', NULL, NOW() - INTERVAL '35 days', NOW()),
    ('dddddddd-dddd-dddd-dddd-dddddddddddd', 'michael.scott@demo.marketplace.com', 'APPROVED', 'US', 'FL', NOW() - INTERVAL '30 days', NOW()),
    ('eeeeeeee-eeee-eeee-eeee-eeeeeeeeeeee', 'nancy.drew@demo.marketplace.com', 'APPROVED', 'NL', NULL, NOW() - INTERVAL '25 days', NOW()),
    ('ffffffff-ffff-ffff-ffff-ffffffffffff', 'oliver.twist@demo.marketplace.com', 'APPROVED', 'CH', NULL, NOW() - INTERVAL '20 days', NOW()),
    ('10101010-1010-1010-1010-101010101010', 'patricia.jones@demo.marketplace.com', 'APPROVED', 'SE', NULL, NOW() - INTERVAL '15 days', NOW()),
    ('20202020-2020-2020-2020-202020202020', 'quincy.adams@demo.marketplace.com', 'APPROVED', 'NO', NULL, NOW() - INTERVAL '10 days', NOW()),
    ('30303030-3030-3030-3030-303030303030', 'rachel.green@demo.marketplace.com', 'APPROVED', 'DK', NULL, NOW() - INTERVAL '5 days', NOW()),
    ('40404040-4040-4040-4040-404040404040', 'samuel.jackson@demo.marketplace.com', 'APPROVED', 'BE', NULL, NOW() - INTERVAL '3 days', NOW()),
    ('50505050-5050-5050-5050-505050505050', 'tina.turner@demo.marketplace.com', 'APPROVED', 'AT', NULL, NOW() - INTERVAL '1 day', NOW());

-- Add wallet addresses for each user (Solana addresses)
INSERT INTO wallet_addresses (user_id, address, chain, verified, created_at)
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
INSERT INTO assets (id, asset_type, title, description, valuation, location_country, location_state, location_city, 
                    fraction_count, available_fractions, ownership_contract_address, ownership_chain, 
                    verification_status, published, created_at, updated_at)
VALUES
    -- 1. Luxury Yacht
    ('a1111111-1111-1111-1111-111111111111', 
     'YACHT', 
     'Demo Luxury Yacht - Mediterranean Explorer', 
     'A stunning 120-foot luxury yacht perfect for Mediterranean cruising. Features 5 staterooms, professional crew quarters, and state-of-the-art navigation systems.',
     5000000.00,
     'MC',
     NULL,
     'Monaco',
     1000,
     250,
     'DemoYachtContract111111111111111111111111111',
     'SOLANA',
     'APPROVED',
     true,
     NOW() - INTERVAL '60 days',
     NOW()),
    
    -- 2. Commercial Building
    ('a2222222-2222-2222-2222-222222222222',
     'COMMERCIAL_REAL_ESTATE',
     'Demo Prime Office Tower - Manhattan',
     'Class A office building in the heart of Manhattan. 25 floors, fully leased to Fortune 500 companies. Excellent rental yield.',
     25000000.00,
     'US',
     'NY',
     'New York',
     5000,
     1200,
     'DemoBuildingContract222222222222222222222222',
     'SOLANA',
     'APPROVED',
     true,
     NOW() - INTERVAL '55 days',
     NOW()),
    
    -- 3. Cargo Ship
    ('a3333333-3333-3333-3333-333333333333',
     'SHIP',
     'Demo Container Vessel - Pacific Trader',
     'Modern container ship with 8,000 TEU capacity. Currently under long-term charter to major shipping line.',
     15000000.00,
     'SG',
     NULL,
     'Singapore',
     3000,
     800,
     'DemoShipContract333333333333333333333333333',
     'SOLANA',
     'APPROVED',
     true,
     NOW() - INTERVAL '50 days',
     NOW()),
    
    -- 4. Luxury Resort
    ('a4444444-4444-4444-4444-444444444444',
     'HOSPITALITY',
     'Demo Beachfront Resort - Maldives Paradise',
     '50-villa luxury resort in the Maldives. Includes spa, restaurants, and water sports center. High occupancy rates year-round.',
     30000000.00,
     'MV',
     NULL,
     'Male',
     6000,
     1500,
     'DemoResortContract444444444444444444444444444',
     'SOLANA',
     'APPROVED',
     true,
     NOW() - INTERVAL '45 days',
     NOW()),
    
    -- 5. Private Jet
    ('a5555555-5555-5555-5555-555555555555',
     'AIRCRAFT',
     'Demo Business Jet - Gulfstream G650',
     'Top-of-the-line business jet with intercontinental range. Seats 18 passengers in luxury configuration.',
     8000000.00,
     'US',
     'FL',
     'Miami',
     1600,
     400,
     'DemoJetContract555555555555555555555555555555',
     'SOLANA',
     'APPROVED',
     true,
     NOW() - INTERVAL '40 days',
     NOW());

-- Distribute ownership fractions to users
-- Yacht ownership (750 fractions distributed)
INSERT INTO ownership_records (asset_id, user_id, fraction_count, purchase_price_per_fraction, purchase_date, blockchain_tx_hash, blockchain_confirmed)
VALUES
    ('a1111111-1111-1111-1111-111111111111', '11111111-1111-1111-1111-111111111111', 100, 5000.00, NOW() - INTERVAL '58 days', 'DemoTxYacht1111111111111111111111111111111111111', true),
    ('a1111111-1111-1111-1111-111111111111', '22222222-2222-2222-2222-222222222222', 80, 5000.00, NOW() - INTERVAL '57 days', 'DemoTxYacht2222222222222222222222222222222222222', true),
    ('a1111111-1111-1111-1111-111111111111', '33333333-3333-3333-3333-333333333333', 75, 5000.00, NOW() - INTERVAL '56 days', 'DemoTxYacht3333333333333333333333333333333333333', true),
    ('a1111111-1111-1111-1111-111111111111', '44444444-4444-4444-4444-444444444444', 70, 5000.00, NOW() - INTERVAL '55 days', 'DemoTxYacht4444444444444444444444444444444444444', true),
    ('a1111111-1111-1111-1111-111111111111', '55555555-5555-5555-5555-555555555555', 65, 5000.00, NOW() - INTERVAL '54 days', 'DemoTxYacht5555555555555555555555555555555555555', true),
    ('a1111111-1111-1111-1111-111111111111', '66666666-6666-6666-6666-666666666666', 60, 5000.00, NOW() - INTERVAL '53 days', 'DemoTxYacht6666666666666666666666666666666666666', true),
    ('a1111111-1111-1111-1111-111111111111', '77777777-7777-7777-7777-777777777777', 55, 5000.00, NOW() - INTERVAL '52 days', 'DemoTxYacht7777777777777777777777777777777777777', true),
    ('a1111111-1111-1111-1111-111111111111', '88888888-8888-8888-8888-888888888888', 50, 5000.00, NOW() - INTERVAL '51 days', 'DemoTxYacht8888888888888888888888888888888888888', true),
    ('a1111111-1111-1111-1111-111111111111', '99999999-9999-9999-9999-999999999999', 45, 5000.00, NOW() - INTERVAL '50 days', 'DemoTxYacht9999999999999999999999999999999999999', true),
    ('a1111111-1111-1111-1111-111111111111', 'aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa', 40, 5000.00, NOW() - INTERVAL '49 days', 'DemoTxYachtAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA', true),
    ('a1111111-1111-1111-1111-111111111111', 'bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb', 35, 5000.00, NOW() - INTERVAL '48 days', 'DemoTxYachtBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBB', true),
    ('a1111111-1111-1111-1111-111111111111', 'cccccccc-cccc-cccc-cccc-cccccccccccc', 30, 5000.00, NOW() - INTERVAL '47 days', 'DemoTxYachtCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCC', true),
    ('a1111111-1111-1111-1111-111111111111', 'dddddddd-dddd-dddd-dddd-dddddddddddd', 25, 5000.00, NOW() - INTERVAL '46 days', 'DemoTxYachtDDDDDDDDDDDDDDDDDDDDDDDDDDDDDDDDDDDDD', true),
    ('a1111111-1111-1111-1111-111111111111', 'eeeeeeee-eeee-eeee-eeee-eeeeeeeeeeee', 20, 5000.00, NOW() - INTERVAL '45 days', 'DemoTxYachtEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEE', true);

-- Office Building ownership (3800 fractions distributed)
INSERT INTO ownership_records (asset_id, user_id, fraction_count, purchase_price_per_fraction, purchase_date, blockchain_tx_hash, blockchain_confirmed)
VALUES
    ('a2222222-2222-2222-2222-222222222222', '11111111-1111-1111-1111-111111111111', 300, 5000.00, NOW() - INTERVAL '53 days', 'DemoTxBuilding111111111111111111111111111111111', true),
    ('a2222222-2222-2222-2222-222222222222', '22222222-2222-2222-2222-222222222222', 280, 5000.00, NOW() - INTERVAL '52 days', 'DemoTxBuilding222222222222222222222222222222222', true),
    ('a2222222-2222-2222-2222-222222222222', '33333333-3333-3333-3333-333333333333', 260, 5000.00, NOW() - INTERVAL '51 days', 'DemoTxBuilding333333333333333333333333333333333', true),
    ('a2222222-2222-2222-2222-222222222222', '44444444-4444-4444-4444-444444444444', 240, 5000.00, NOW() - INTERVAL '50 days', 'DemoTxBuilding444444444444444444444444444444444', true),
    ('a2222222-2222-2222-2222-222222222222', '55555555-5555-5555-5555-555555555555', 220, 5000.00, NOW() - INTERVAL '49 days', 'DemoTxBuilding555555555555555555555555555555555', true),
    ('a2222222-2222-2222-2222-222222222222', '66666666-6666-6666-6666-666666666666', 200, 5000.00, NOW() - INTERVAL '48 days', 'DemoTxBuilding666666666666666666666666666666666', true),
    ('a2222222-2222-2222-2222-222222222222', '77777777-7777-7777-7777-777777777777', 180, 5000.00, NOW() - INTERVAL '47 days', 'DemoTxBuilding777777777777777777777777777777777', true),
    ('a2222222-2222-2222-2222-222222222222', '88888888-8888-8888-8888-888888888888', 160, 5000.00, NOW() - INTERVAL '46 days', 'DemoTxBuilding888888888888888888888888888888888', true),
    ('a2222222-2222-2222-2222-222222222222', '99999999-9999-9999-9999-999999999999', 140, 5000.00, NOW() - INTERVAL '45 days', 'DemoTxBuilding999999999999999999999999999999999', true),
    ('a2222222-2222-2222-2222-222222222222', 'aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa', 120, 5000.00, NOW() - INTERVAL '44 days', 'DemoTxBuildingAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA', true),
    ('a2222222-2222-2222-2222-222222222222', 'bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb', 100, 5000.00, NOW() - INTERVAL '43 days', 'DemoTxBuildingBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBB', true),
    ('a2222222-2222-2222-2222-222222222222', 'cccccccc-cccc-cccc-cccc-cccccccccccc', 200, 5000.00, NOW() - INTERVAL '42 days', 'DemoTxBuildingCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCC', true),
    ('a2222222-2222-2222-2222-222222222222', 'dddddddd-dddd-dddd-dddd-dddddddddddd', 180, 5000.00, NOW() - INTERVAL '41 days', 'DemoTxBuildingDDDDDDDDDDDDDDDDDDDDDDDDDDDDDDDDD', true),
    ('a2222222-2222-2222-2222-222222222222', 'eeeeeeee-eeee-eeee-eeee-eeeeeeeeeeee', 160, 5000.00, NOW() - INTERVAL '40 days', 'DemoTxBuildingEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEEE', true),
    ('a2222222-2222-2222-2222-222222222222', 'ffffffff-ffff-ffff-ffff-ffffffffffff', 140, 5000.00, NOW() - INTERVAL '39 days', 'DemoTxBuildingFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF', true),
    ('a2222222-2222-2222-2222-222222222222', '10101010-1010-1010-1010-101010101010', 120, 5000.00, NOW() - INTERVAL '38 days', 'DemoTxBuilding101010101010101010101010101010101', true),
    ('a2222222-2222-2222-2222-222222222222', '20202020-2020-2020-2020-202020202020', 100, 5000.00, NOW() - INTERVAL '37 days', 'DemoTxBuilding202020202020202020202020202020202', true),
    ('a2222222-2222-2222-2222-222222222222', '30303030-3030-3030-3030-303030303030', 200, 5000.00, NOW() - INTERVAL '36 days', 'DemoTxBuilding303030303030303030303030303030303', true),
    ('a2222222-2222-2222-2222-222222222222', '40404040-4040-4040-4040-404040404040', 180, 5000.00, NOW() - INTERVAL '35 days', 'DemoTxBuilding404040404040404040404040404040404', true),
    ('a2222222-2222-2222-2222-222222222222', '50505050-5050-5050-5050-505050505050', 160, 5000.00, NOW() - INTERVAL '34 days', 'DemoTxBuilding505050505050505050505050505050505', true);

-- Add compliance records for all users (KYC, AML, Sanctions)
INSERT INTO compliance_records (user_id, record_type, status, provider, provider_reference_id, verified_at, expires_at, created_at, updated_at)
SELECT 
    id,
    'KYC',
    'APPROVED',
    'SUMSUB',
    'DEMO_KYC_' || SUBSTRING(id::text, 1, 8),
    created_at + INTERVAL '1 day',
    created_at + INTERVAL '365 days',
    created_at + INTERVAL '1 day',
    NOW()
FROM users WHERE email LIKE '%@demo.marketplace.com';

INSERT INTO compliance_records (user_id, record_type, status, provider, provider_reference_id, verified_at, created_at, updated_at)
SELECT 
    id,
    'AML',
    'APPROVED',
    'CHAINALYSIS',
    'DEMO_AML_' || SUBSTRING(id::text, 1, 8),
    created_at + INTERVAL '1 day',
    created_at + INTERVAL '1 day',
    NOW()
FROM users WHERE email LIKE '%@demo.marketplace.com';

INSERT INTO compliance_records (user_id, record_type, status, provider, provider_reference_id, verified_at, created_at, updated_at)
SELECT 
    id,
    'SANCTIONS',
    'APPROVED',
    'CHAINALYSIS',
    'DEMO_SANC_' || SUBSTRING(id::text, 1, 8),
    created_at + INTERVAL '1 day',
    created_at + INTERVAL '1 day',
    NOW()
FROM users WHERE email LIKE '%@demo.marketplace.com';

COMMIT;

-- Display summary
SELECT COUNT(*) as total_users FROM users WHERE email LIKE '%@demo.marketplace.com';
SELECT COUNT(*) as total_assets FROM assets WHERE title LIKE 'Demo%';
SELECT COUNT(*) as total_ownership_records FROM ownership_records;
SELECT 
    a.title,
    COUNT(o.id) as num_owners,
    SUM(o.fraction_count) as fractions_sold,
    a.available_fractions as fractions_available
FROM assets a
LEFT JOIN ownership_records o ON a.id = o.asset_id
WHERE a.title LIKE 'Demo%'
GROUP BY a.id, a.title, a.available_fractions
ORDER BY a.title;

SELECT 
    record_type,
    COUNT(*) as total_records,
    SUM(CASE WHEN status = 'APPROVED' THEN 1 ELSE 0 END) as approved
FROM compliance_records
WHERE user_id IN (SELECT id FROM users WHERE email LIKE '%@demo.marketplace.com')
GROUP BY record_type;
