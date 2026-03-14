-- Demo Data Seeding Script for Co-Ownership Marketplace
-- This script creates 20 demo users and 5 assets with ownership allocations

-- Clean up existing demo data (optional)
-- DELETE FROM ownership_records WHERE user_id IN (SELECT id FROM users WHERE email LIKE '%@demo.marketplace.com');
-- DELETE FROM assets WHERE name LIKE '%Demo%' OR name LIKE '%Luxury%' OR name LIKE '%Commercial%';
-- DELETE FROM users WHERE email LIKE '%@demo.marketplace.com';

BEGIN;

-- ============================================================================
-- STEP 1: Create 20 Demo Users
-- ============================================================================

INSERT INTO users (id, email, wallet_address, full_name, country, password_hash, created_at, updated_at)
VALUES
    (gen_random_uuid(), 'alice1@demo.marketplace.com', '7xK9mP2nQ4rS6tU8vW1yZ3aB5cD7eF9gH2jK4mN6pQ8r', 'Alice Anderson', 'United States', '$2b$12$demo_hash', NOW(), NOW()),
    (gen_random_uuid(), 'bob2@demo.marketplace.com', '9aB1cD3eF5gH7jK9mN2pQ4rS6tU8vW1yZ3xK5mP7nQ9', 'Bob Brown', 'United Kingdom', '$2b$12$demo_hash', NOW(), NOW()),
    (gen_random_uuid(), 'charlie3@demo.marketplace.com', '2cD4eF6gH8jK1mN3pQ5rS7tU9vW2yZ4aB6xK8mP1nQ3', 'Charlie Chen', 'Germany', '$2b$12$demo_hash', NOW(), NOW()),
    (gen_random_uuid(), 'diana4@demo.marketplace.com', '5eF7gH9jK2mN4pQ6rS8tU1vW3yZ5aB7cD9xK2mP4nQ6', 'Diana Davis', 'France', '$2b$12$demo_hash', NOW(), NOW()),
    (gen_random_uuid(), 'edward5@demo.marketplace.com', '8gH1jK3mN5pQ7rS9tU2vW4yZ6aB8cD1eF3xK5mP7nQ9', 'Edward Evans', 'Japan', '$2b$12$demo_hash', NOW(), NOW()),
    (gen_random_uuid(), 'fiona6@demo.marketplace.com', '1jK4mN6pQ8rS1tU3vW5yZ7aB9cD2eF4gH6xK8mP1nQ3', 'Fiona Fischer', 'Canada', '$2b$12$demo_hash', NOW(), NOW()),
    (gen_random_uuid(), 'george7@demo.marketplace.com', '4mN7pQ9rS2tU4vW6yZ8aB1cD3eF5gH7jK9xK2mP4nQ6', 'George Garcia', 'Australia', '$2b$12$demo_hash', NOW(), NOW()),
    (gen_random_uuid(), 'hannah8@demo.marketplace.com', '7pQ1rS3tU5vW7yZ9aB2cD4eF6gH8jK1mN3xK5mP7nQ9', 'Hannah Harris', 'Singapore', '$2b$12$demo_hash', NOW(), NOW()),
    (gen_random_uuid(), 'isaac9@demo.marketplace.com', '1rS4tU6vW8yZ1aB3cD5eF7gH9jK2mN4pQ6xK8mP1nQ3', 'Isaac Ivanov', 'Switzerland', '$2b$12$demo_hash', NOW(), NOW()),
    (gen_random_uuid(), 'julia10@demo.marketplace.com', '4tU7vW9yZ2aB4cD6eF8gH1jK3mN5pQ7rS9xK2mP4nQ6', 'Julia Johnson', 'Netherlands', '$2b$12$demo_hash', NOW(), NOW()),
    (gen_random_uuid(), 'kevin11@demo.marketplace.com', '7vW1yZ3aB5cD7eF9gH2jK4mN6pQ8rS1tU3xK5mP7nQ9', 'Kevin Anderson', 'United States', '$2b$12$demo_hash', NOW(), NOW()),
    (gen_random_uuid(), 'laura12@demo.marketplace.com', '1yZ4aB6cD8eF1gH3jK5mN7pQ9rS2tU4vW6xK8mP1nQ3', 'Laura Brown', 'United Kingdom', '$2b$12$demo_hash', NOW(), NOW()),
    (gen_random_uuid(), 'michael13@demo.marketplace.com', '4aB7cD9eF2gH4jK6mN8pQ1rS3tU5vW7yZ9xK2mP4nQ6', 'Michael Chen', 'Germany', '$2b$12$demo_hash', NOW(), NOW()),
    (gen_random_uuid(), 'nina14@demo.marketplace.com', '7cD1eF3gH5jK7mN9pQ2rS4tU6vW8yZ1aB3xK5mP7nQ9', 'Nina Davis', 'France', '$2b$12$demo_hash', NOW(), NOW()),
    (gen_random_uuid(), 'oliver15@demo.marketplace.com', '1eF4gH6jK8mN1pQ3rS5tU7vW9yZ2aB4cD6xK8mP1nQ3', 'Oliver Evans', 'Japan', '$2b$12$demo_hash', NOW(), NOW()),
    (gen_random_uuid(), 'patricia16@demo.marketplace.com', '4gH7jK9mN2pQ4rS6tU8vW1yZ3aB5cD7eF9xK2mP4nQ6', 'Patricia Fischer', 'Canada', '$2b$12$demo_hash', NOW(), NOW()),
    (gen_random_uuid(), 'quinn17@demo.marketplace.com', '7jK1mN3pQ5rS7tU9vW2yZ4aB6cD8eF1gH3xK5mP7nQ9', 'Quinn Garcia', 'Australia', '$2b$12$demo_hash', NOW(), NOW()),
    (gen_random_uuid(), 'rachel18@demo.marketplace.com', '1mN4pQ6rS8tU1vW3yZ5aB7cD9eF2gH4jK6xK8mP1nQ3', 'Rachel Harris', 'Singapore', '$2b$12$demo_hash', NOW(), NOW()),
    (gen_random_uuid(), 'samuel19@demo.marketplace.com', '4pQ7rS9tU2vW4yZ6aB8cD1eF3gH5jK7mN9xK2mP4nQ6', 'Samuel Ivanov', 'Switzerland', '$2b$12$demo_hash', NOW(), NOW()),
    (gen_random_uuid(), 'teresa20@demo.marketplace.com', '7rS1tU3vW5yZ7aB9cD2eF4gH6jK8mN1pQ3xK5mP7nQ9', 'Teresa Johnson', 'Netherlands', '$2b$12$demo_hash', NOW(), NOW());

-- ============================================================================
-- STEP 2: Create 5 Demo Assets
-- ============================================================================

INSERT INTO assets (id, name, asset_type, description, location, total_value, total_fractions, price_per_fraction, status, created_at, updated_at)
VALUES
    (
        gen_random_uuid(),
        'Luxury Yacht - Mediterranean Dream',
        'Yacht',
        '85-foot luxury yacht with 4 cabins, modern amenities, and professional crew quarters. Perfect for Mediterranean cruising.',
        'Monaco Marina, Monaco',
        5000000.00,
        10000,
        500.00,
        'active',
        NOW(),
        NOW()
    ),
    (
        gen_random_uuid(),
        'Commercial Building - Downtown Manhattan',
        'Commercial Real Estate',
        '12-story office building in prime Manhattan location with retail ground floor. Fully leased with premium tenants.',
        'New York, NY, USA',
        25000000.00,
        50000,
        500.00,
        'active',
        NOW(),
        NOW()
    ),
    (
        gen_random_uuid(),
        'Cargo Ship - Pacific Trader',
        'Cargo Vessel',
        'Container ship with 2,500 TEU capacity, operating Pacific trade routes. Generates consistent revenue from shipping contracts.',
        'Port of Singapore',
        15000000.00,
        30000,
        500.00,
        'active',
        NOW(),
        NOW()
    ),
    (
        gen_random_uuid(),
        'Luxury Resort - Maldives Paradise',
        'Hospitality',
        '50-villa luxury resort with private beaches, spa, and water sports facilities. High occupancy rates year-round.',
        'Maldives',
        35000000.00,
        70000,
        500.00,
        'active',
        NOW(),
        NOW()
    ),
    (
        gen_random_uuid(),
        'Private Jet - Gulfstream G650',
        'Aircraft',
        'Long-range business jet with luxury interior, seating for 18 passengers. Available for charter when not in use.',
        'London Luton Airport, UK',
        65000000.00,
        130000,
        500.00,
        'active',
        NOW(),
        NOW()
    );

-- ============================================================================
-- STEP 3: Create Ownership Records (Distribute fractions to users)
-- ============================================================================

-- Yacht ownership (10 users)
INSERT INTO ownership_records (id, user_id, asset_id, fractions_owned, purchase_price, purchase_date, created_at, updated_at)
SELECT 
    gen_random_uuid(),
    u.id,
    a.id,
    CASE 
        WHEN ROW_NUMBER() OVER (ORDER BY u.email) = 1 THEN 2000
        WHEN ROW_NUMBER() OVER (ORDER BY u.email) = 2 THEN 1500
        WHEN ROW_NUMBER() OVER (ORDER BY u.email) = 3 THEN 1200
        WHEN ROW_NUMBER() OVER (ORDER BY u.email) = 4 THEN 1000
        WHEN ROW_NUMBER() OVER (ORDER BY u.email) = 5 THEN 900
        WHEN ROW_NUMBER() OVER (ORDER BY u.email) = 6 THEN 800
        WHEN ROW_NUMBER() OVER (ORDER BY u.email) = 7 THEN 700
        WHEN ROW_NUMBER() OVER (ORDER BY u.email) = 8 THEN 600
        WHEN ROW_NUMBER() OVER (ORDER BY u.email) = 9 THEN 650
        ELSE 650
    END as fractions,
    CASE 
        WHEN ROW_NUMBER() OVER (ORDER BY u.email) = 1 THEN 1000000.00
        WHEN ROW_NUMBER() OVER (ORDER BY u.email) = 2 THEN 750000.00
        WHEN ROW_NUMBER() OVER (ORDER BY u.email) = 3 THEN 600000.00
        WHEN ROW_NUMBER() OVER (ORDER BY u.email) = 4 THEN 500000.00
        WHEN ROW_NUMBER() OVER (ORDER BY u.email) = 5 THEN 450000.00
        WHEN ROW_NUMBER() OVER (ORDER BY u.email) = 6 THEN 400000.00
        WHEN ROW_NUMBER() OVER (ORDER BY u.email) = 7 THEN 350000.00
        WHEN ROW_NUMBER() OVER (ORDER BY u.email) = 8 THEN 300000.00
        WHEN ROW_NUMBER() OVER (ORDER BY u.email) = 9 THEN 325000.00
        ELSE 325000.00
    END as price,
    NOW() - INTERVAL '30 days',
    NOW(),
    NOW()
FROM users u
CROSS JOIN assets a
WHERE u.email LIKE '%@demo.marketplace.com'
AND a.name = 'Luxury Yacht - Mediterranean Dream'
LIMIT 10;

-- Commercial Building ownership (15 users)
INSERT INTO ownership_records (id, user_id, asset_id, fractions_owned, purchase_price, purchase_date, created_at, updated_at)
SELECT 
    gen_random_uuid(),
    u.id,
    a.id,
    CASE 
        WHEN ROW_NUMBER() OVER (ORDER BY u.email) <= 5 THEN 5000
        WHEN ROW_NUMBER() OVER (ORDER BY u.email) <= 10 THEN 3000
        ELSE 2000
    END as fractions,
    CASE 
        WHEN ROW_NUMBER() OVER (ORDER BY u.email) <= 5 THEN 2500000.00
        WHEN ROW_NUMBER() OVER (ORDER BY u.email) <= 10 THEN 1500000.00
        ELSE 1000000.00
    END as price,
    NOW() - INTERVAL '45 days',
    NOW(),
    NOW()
FROM users u
CROSS JOIN assets a
WHERE u.email LIKE '%@demo.marketplace.com'
AND a.name = 'Commercial Building - Downtown Manhattan'
LIMIT 15;

-- Cargo Ship ownership (12 users)
INSERT INTO ownership_records (id, user_id, asset_id, fractions_owned, purchase_price, purchase_date, created_at, updated_at)
SELECT 
    gen_random_uuid(),
    u.id,
    a.id,
    CASE 
        WHEN ROW_NUMBER() OVER (ORDER BY u.email) <= 4 THEN 4000
        WHEN ROW_NUMBER() OVER (ORDER BY u.email) <= 8 THEN 3000
        ELSE 2000
    END as fractions,
    CASE 
        WHEN ROW_NUMBER() OVER (ORDER BY u.email) <= 4 THEN 2000000.00
        WHEN ROW_NUMBER() OVER (ORDER BY u.email) <= 8 THEN 1500000.00
        ELSE 1000000.00
    END as price,
    NOW() - INTERVAL '20 days',
    NOW(),
    NOW()
FROM users u
CROSS JOIN assets a
WHERE u.email LIKE '%@demo.marketplace.com'
AND a.name = 'Cargo Ship - Pacific Trader'
LIMIT 12;

-- Luxury Resort ownership (18 users)
INSERT INTO ownership_records (id, user_id, asset_id, fractions_owned, purchase_price, purchase_date, created_at, updated_at)
SELECT 
    gen_random_uuid(),
    u.id,
    a.id,
    CASE 
        WHEN ROW_NUMBER() OVER (ORDER BY u.email) <= 6 THEN 6000
        WHEN ROW_NUMBER() OVER (ORDER BY u.email) <= 12 THEN 4000
        ELSE 2000
    END as fractions,
    CASE 
        WHEN ROW_NUMBER() OVER (ORDER BY u.email) <= 6 THEN 3000000.00
        WHEN ROW_NUMBER() OVER (ORDER BY u.email) <= 12 THEN 2000000.00
        ELSE 1000000.00
    END as price,
    NOW() - INTERVAL '15 days',
    NOW(),
    NOW()
FROM users u
CROSS JOIN assets a
WHERE u.email LIKE '%@demo.marketplace.com'
AND a.name = 'Luxury Resort - Maldives Paradise'
LIMIT 18;

-- Private Jet ownership (20 users - all users)
INSERT INTO ownership_records (id, user_id, asset_id, fractions_owned, purchase_price, purchase_date, created_at, updated_at)
SELECT 
    gen_random_uuid(),
    u.id,
    a.id,
    CASE 
        WHEN ROW_NUMBER() OVER (ORDER BY u.email) <= 5 THEN 10000
        WHEN ROW_NUMBER() OVER (ORDER BY u.email) <= 10 THEN 8000
        WHEN ROW_NUMBER() OVER (ORDER BY u.email) <= 15 THEN 6000
        ELSE 4000
    END as fractions,
    CASE 
        WHEN ROW_NUMBER() OVER (ORDER BY u.email) <= 5 THEN 5000000.00
        WHEN ROW_NUMBER() OVER (ORDER BY u.email) <= 10 THEN 4000000.00
        WHEN ROW_NUMBER() OVER (ORDER BY u.email) <= 15 THEN 3000000.00
        ELSE 2000000.00
    END as price,
    NOW() - INTERVAL '10 days',
    NOW(),
    NOW()
FROM users u
CROSS JOIN assets a
WHERE u.email LIKE '%@demo.marketplace.com'
AND a.name = 'Private Jet - Gulfstream G650'
LIMIT 20;

-- ============================================================================
-- STEP 4: Create Compliance Records for all users
-- ============================================================================

INSERT INTO compliance_records (id, user_id, record_type, data, verified_at, created_at, updated_at)
SELECT 
    gen_random_uuid(),
    id,
    'kyc_verification',
    jsonb_build_object(
        'status', 'APPROVED',
        'applicant_id', 'demo_' || id::text,
        'verified_at', NOW() - INTERVAL '60 days',
        'verification_level', 'full',
        'documents_verified', true
    ),
    NOW() - INTERVAL '60 days',
    NOW(),
    NOW()
FROM users
WHERE email LIKE '%@demo.marketplace.com';

INSERT INTO compliance_records (id, user_id, record_type, data, verified_at, created_at, updated_at)
SELECT 
    gen_random_uuid(),
    id,
    'aml_screening',
    jsonb_build_object(
        'status', 'APPROVED',
        'risk_level', 'LOW',
        'screening_date', NOW() - INTERVAL '55 days',
        'no_adverse_findings', true
    ),
    NOW() - INTERVAL '55 days',
    NOW(),
    NOW()
FROM users
WHERE email LIKE '%@demo.marketplace.com';

INSERT INTO compliance_records (id, user_id, record_type, data, verified_at, created_at, updated_at)
SELECT 
    gen_random_uuid(),
    id,
    'sanctions_screening',
    jsonb_build_object(
        'status', 'APPROVED',
        'screening_date', NOW() - INTERVAL '50 days',
        'no_matches_found', true,
        'lists_checked', array['OFAC', 'UN', 'EU']
    ),
    NOW() - INTERVAL '50 days',
    NOW(),
    NOW()
FROM users
WHERE email LIKE '%@demo.marketplace.com';

COMMIT;

-- ============================================================================
-- Verification Queries
-- ============================================================================

-- Count users
SELECT COUNT(*) as total_users FROM users WHERE email LIKE '%@demo.marketplace.com';

-- Count assets
SELECT COUNT(*) as total_assets FROM assets WHERE name LIKE '%Luxury%' OR name LIKE '%Commercial%' OR name LIKE '%Cargo%' OR name LIKE '%Private%';

-- Count ownership records
SELECT COUNT(*) as total_ownership_records FROM ownership_records;

-- Show asset distribution
SELECT 
    a.name,
    a.asset_type,
    COUNT(o.id) as num_owners,
    SUM(o.fractions_owned) as total_fractions_distributed,
    a.total_fractions,
    ROUND((SUM(o.fractions_owned)::numeric / a.total_fractions::numeric) * 100, 2) as percent_distributed
FROM assets a
LEFT JOIN ownership_records o ON a.id = o.asset_id
WHERE a.name LIKE '%Luxury%' OR a.name LIKE '%Commercial%' OR a.name LIKE '%Cargo%' OR a.name LIKE '%Private%'
GROUP BY a.id, a.name, a.asset_type, a.total_fractions
ORDER BY a.name;

-- Show top owners by total investment
SELECT 
    u.full_name,
    u.country,
    COUNT(o.id) as num_assets_owned,
    SUM(o.purchase_price) as total_invested
FROM users u
JOIN ownership_records o ON u.id = o.user_id
WHERE u.email LIKE '%@demo.marketplace.com'
GROUP BY u.id, u.full_name, u.country
ORDER BY total_invested DESC
LIMIT 10;

-- Show compliance status
SELECT 
    record_type,
    COUNT(*) as total_records,
    COUNT(CASE WHEN data->>'status' = 'APPROVED' THEN 1 END) as approved
FROM compliance_records
WHERE user_id IN (SELECT id FROM users WHERE email LIKE '%@demo.marketplace.com')
GROUP BY record_type;
