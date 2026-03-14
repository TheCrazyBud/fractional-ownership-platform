-- Test Data Seeding Script for E2E Testing
-- This script creates test users and assets matching the actual database schema

BEGIN;

-- ============================================================================
-- STEP 1: Create Test Users with KYC Approved Status
-- ============================================================================

-- Create 5 test users
INSERT INTO users (id, email, kyc_status, jurisdiction_country, jurisdiction_state, created_at, updated_at)
VALUES
    ('11111111-1111-1111-1111-111111111111', 'test1@example.com', 'APPROVED', 'US', 'NY', NOW(), NOW()),
    ('22222222-2222-2222-2222-222222222222', 'test2@example.com', 'APPROVED', 'US', 'CA', NOW(), NOW()),
    ('33333333-3333-3333-3333-333333333333', 'test3@example.com', 'APPROVED', 'GB', NULL, NOW(), NOW()),
    ('44444444-4444-4444-4444-444444444444', 'test4@example.com', 'APPROVED', 'DE', NULL, NOW(), NOW()),
    ('55555555-5555-5555-5555-555555555555', 'test5@example.com', 'APPROVED', 'JP', NULL, NOW(), NOW())
ON CONFLICT (email) DO NOTHING;

-- ============================================================================
-- STEP 2: Add Wallet Addresses for Test Users
-- ============================================================================

INSERT INTO wallet_addresses (user_id, address, chain, verified, added_at)
VALUES
    ('11111111-1111-1111-1111-111111111111', '7xK9mP2nQ4rS6tU8vW1yZ3aB5cD7eF9gH2jK4mN6pQ8r', 'solana', true, NOW()),
    ('11111111-1111-1111-1111-111111111111', '0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb1', 'ethereum', true, NOW()),
    ('22222222-2222-2222-2222-222222222222', '9aB1cD3eF5gH7jK9mN2pQ4rS6tU8vW1yZ3xK5mP7nQ9', 'solana', true, NOW()),
    ('22222222-2222-2222-2222-222222222222', '0x8626f6940E2eb28930eFb4CeF49B2d1F2C9C1199', 'ethereum', true, NOW()),
    ('33333333-3333-3333-3333-333333333333', '2cD4eF6gH8jK1mN3pQ5rS7tU9vW2yZ4aB6xK8mP1nQ3', 'solana', true, NOW()),
    ('44444444-4444-4444-4444-444444444444', '5eF7gH9jK2mN4pQ6rS8tU1vW3yZ5aB7cD9xK2mP4nQ6', 'solana', true, NOW()),
    ('55555555-5555-5555-5555-555555555555', '8gH1jK3mN5pQ7rS9tU2vW4yZ6aB8cD1eF3xK5mP7nQ9', 'solana', true, NOW())
ON CONFLICT (address, chain) DO NOTHING;

-- ============================================================================
-- STEP 3: Create Test Assets
-- ============================================================================

INSERT INTO assets (id, asset_type, title, description, valuation, location_country, location_state, location_city, fraction_count, available_fractions, ownership_contract_address, ownership_chain, verification_status, created_at, updated_at)
VALUES
    (
        'aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa',
        'YACHT',
        'Luxury Yacht - Mediterranean Dream',
        '85-foot luxury yacht with 4 cabins, modern amenities, and professional crew quarters.',
        5000000.00,
        'MC',
        NULL,
        'Monaco',
        10000,
        5000,
        'YachtToken123456789',
        'solana',
        'VERIFIED',
        NOW(),
        NOW()
    ),
    (
        'bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb',
        'REAL_ESTATE',
        'Commercial Building - Downtown Manhattan',
        '12-story office building in prime Manhattan location with retail ground floor.',
        25000000.00,
        'US',
        'NY',
        'New York',
        50000,
        30000,
        'BuildingToken987654321',
        'solana',
        'VERIFIED',
        NOW(),
        NOW()
    ),
    (
        'cccccccc-cccc-cccc-cccc-cccccccccccc',
        'AIRCRAFT',
        'Private Jet - Gulfstream G650',
        'Long-range business jet with luxury interior, seating for 18 passengers.',
        65000000.00,
        'GB',
        NULL,
        'London',
        130000,
        100000,
        'JetToken456789123',
        'solana',
        'VERIFIED',
        NOW(),
        NOW()
    )
ON CONFLICT (id) DO NOTHING;

-- ============================================================================
-- STEP 4: Create Ownership Records
-- ============================================================================

-- Yacht ownership
INSERT INTO ownership_records (asset_id, owner_address, fraction_count, ownership_percentage, acquired_at, updated_at)
VALUES
    ('aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa', '7xK9mP2nQ4rS6tU8vW1yZ3aB5cD7eF9gH2jK4mN6pQ8r', 2000, 20.00, NOW() - INTERVAL '30 days', NOW()),
    ('aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa', '9aB1cD3eF5gH7jK9mN2pQ4rS6tU8vW1yZ3xK5mP7nQ9', 1500, 15.00, NOW() - INTERVAL '25 days', NOW()),
    ('aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa', '2cD4eF6gH8jK1mN3pQ5rS7tU9vW2yZ4aB6xK8mP1nQ3', 1500, 15.00, NOW() - INTERVAL '20 days', NOW())
ON CONFLICT (asset_id, owner_address) DO NOTHING;

-- Building ownership
INSERT INTO ownership_records (asset_id, owner_address, fraction_count, ownership_percentage, acquired_at, updated_at)
VALUES
    ('bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb', '7xK9mP2nQ4rS6tU8vW1yZ3aB5cD7eF9gH2jK4mN6pQ8r', 5000, 10.00, NOW() - INTERVAL '45 days', NOW()),
    ('bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb', '5eF7gH9jK2mN4pQ6rS8tU1vW3yZ5aB7cD9xK2mP4nQ6', 8000, 16.00, NOW() - INTERVAL '40 days', NOW()),
    ('bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb', '8gH1jK3mN5pQ7rS9tU2vW4yZ6aB8cD1eF3xK5mP7nQ9', 7000, 14.00, NOW() - INTERVAL '35 days', NOW())
ON CONFLICT (asset_id, owner_address) DO NOTHING;

-- Jet ownership
INSERT INTO ownership_records (asset_id, owner_address, fraction_count, ownership_percentage, acquired_at, updated_at)
VALUES
    ('cccccccc-cccc-cccc-cccc-cccccccccccc', '9aB1cD3eF5gH7jK9mN2pQ4rS6tU8vW1yZ3xK5mP7nQ9', 10000, 7.69, NOW() - INTERVAL '15 days', NOW()),
    ('cccccccc-cccc-cccc-cccc-cccccccccccc', '2cD4eF6gH8jK1mN3pQ5rS7tU9vW2yZ4aB6xK8mP1nQ3', 10000, 7.69, NOW() - INTERVAL '10 days', NOW()),
    ('cccccccc-cccc-cccc-cccc-cccccccccccc', '5eF7gH9jK2mN4pQ6rS8tU1vW3yZ5aB7cD9xK2mP4nQ6', 10000, 7.69, NOW() - INTERVAL '5 days', NOW())
ON CONFLICT (asset_id, owner_address) DO NOTHING;

-- ============================================================================
-- STEP 5: Create Compliance Records
-- ============================================================================

INSERT INTO compliance_records (user_id, record_type, data, created_at, expires_at)
VALUES
    ('11111111-1111-1111-1111-111111111111', 'KYC', '{"status": "APPROVED", "level": "FULL", "verified_at": "2024-01-15T10:00:00Z"}', NOW() - INTERVAL '60 days', NOW() + INTERVAL '365 days'),
    ('11111111-1111-1111-1111-111111111111', 'AML', '{"status": "APPROVED", "risk_level": "LOW", "screening_date": "2024-01-15T10:00:00Z"}', NOW() - INTERVAL '60 days', NOW() + INTERVAL '365 days'),
    ('22222222-2222-2222-2222-222222222222', 'KYC', '{"status": "APPROVED", "level": "FULL", "verified_at": "2024-01-16T10:00:00Z"}', NOW() - INTERVAL '59 days', NOW() + INTERVAL '365 days'),
    ('22222222-2222-2222-2222-222222222222', 'AML', '{"status": "APPROVED", "risk_level": "LOW", "screening_date": "2024-01-16T10:00:00Z"}', NOW() - INTERVAL '59 days', NOW() + INTERVAL '365 days'),
    ('33333333-3333-3333-3333-333333333333', 'KYC', '{"status": "APPROVED", "level": "FULL", "verified_at": "2024-01-17T10:00:00Z"}', NOW() - INTERVAL '58 days', NOW() + INTERVAL '365 days'),
    ('33333333-3333-3333-3333-333333333333', 'AML', '{"status": "APPROVED", "risk_level": "LOW", "screening_date": "2024-01-17T10:00:00Z"}', NOW() - INTERVAL '58 days', NOW() + INTERVAL '365 days'),
    ('44444444-4444-4444-4444-444444444444', 'KYC', '{"status": "APPROVED", "level": "FULL", "verified_at": "2024-01-18T10:00:00Z"}', NOW() - INTERVAL '57 days', NOW() + INTERVAL '365 days'),
    ('44444444-4444-4444-4444-444444444444', 'AML', '{"status": "APPROVED", "risk_level": "LOW", "screening_date": "2024-01-18T10:00:00Z"}', NOW() - INTERVAL '57 days', NOW() + INTERVAL '365 days'),
    ('55555555-5555-5555-5555-555555555555', 'KYC', '{"status": "APPROVED", "level": "FULL", "verified_at": "2024-01-19T10:00:00Z"}', NOW() - INTERVAL '56 days', NOW() + INTERVAL '365 days'),
    ('55555555-5555-5555-5555-555555555555', 'AML', '{"status": "APPROVED", "risk_level": "LOW", "screening_date": "2024-01-19T10:00:00Z"}', NOW() - INTERVAL '56 days', NOW() + INTERVAL '365 days');

-- ============================================================================
-- STEP 6: Create Test Proposals
-- ============================================================================

INSERT INTO proposals (id, asset_id, proposal_type, title, description, proposer_address, voting_start_time, voting_end_time, status, votes_for, votes_against, total_voting_power, quorum_required, created_at)
VALUES
    (
        'dddddddd-dddd-dddd-dddd-dddddddddddd',
        'aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa',
        'MAINTENANCE',
        'Annual Yacht Maintenance',
        'Proposal to conduct annual maintenance and upgrades for the yacht.',
        '7xK9mP2nQ4rS6tU8vW1yZ3aB5cD7eF9gH2jK4mN6pQ8r',
        NOW() - INTERVAL '5 days',
        NOW() + INTERVAL '5 days',
        'ACTIVE',
        0,
        0,
        5000,
        0.51,
        NOW() - INTERVAL '5 days'
    ),
    (
        'eeeeeeee-eeee-eeee-eeee-eeeeeeeeeeee',
        'bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb',
        'RENOVATION',
        'Building Lobby Renovation',
        'Proposal to renovate the building lobby and common areas.',
        '7xK9mP2nQ4rS6tU8vW1yZ3aB5cD7eF9gH2jK4mN6pQ8r',
        NOW() - INTERVAL '3 days',
        NOW() + INTERVAL '7 days',
        'ACTIVE',
        0,
        0,
        20000,
        0.51,
        NOW() - INTERVAL '3 days'
    )
ON CONFLICT (id) DO NOTHING;

COMMIT;

-- ============================================================================
-- Verification Queries
-- ============================================================================

SELECT 'Users created:' as info, COUNT(*) as count FROM users WHERE email LIKE 'test%@example.com';
SELECT 'Wallet addresses created:' as info, COUNT(*) as count FROM wallet_addresses;
SELECT 'Assets created:' as info, COUNT(*) as count FROM assets WHERE id IN ('aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa', 'bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb', 'cccccccc-cccc-cccc-cccc-cccccccccccc');
SELECT 'Ownership records created:' as info, COUNT(*) as count FROM ownership_records WHERE asset_id IN ('aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa', 'bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb', 'cccccccc-cccc-cccc-cccc-cccccccccccc');
SELECT 'Compliance records created:' as info, COUNT(*) as count FROM compliance_records WHERE user_id IN ('11111111-1111-1111-1111-111111111111', '22222222-2222-2222-2222-222222222222', '33333333-3333-3333-3333-333333333333', '44444444-4444-4444-4444-444444444444', '55555555-5555-5555-5555-555555555555');
SELECT 'Proposals created:' as info, COUNT(*) as count FROM proposals WHERE id IN ('dddddddd-dddd-dddd-dddd-dddddddddddd', 'eeeeeeee-eeee-eeee-eeee-eeeeeeeeeeee');
