-- Initial database schema for Co-Ownership Marketplace
-- This migration creates all required tables for the platform

-- Enable UUID extension
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

-- Users table
CREATE TABLE IF NOT EXISTS users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email VARCHAR(255) UNIQUE NOT NULL,
    kyc_status VARCHAR(50) NOT NULL DEFAULT 'PENDING',
    jurisdiction_country VARCHAR(2),
    jurisdiction_state VARCHAR(50),
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW(),
    last_login_at TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_users_email ON users(email);
CREATE INDEX IF NOT EXISTS idx_users_kyc_status ON users(kyc_status);

-- Wallet addresses table
CREATE TABLE IF NOT EXISTS wallet_addresses (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    address VARCHAR(255) NOT NULL,
    chain VARCHAR(50) NOT NULL,
    verified BOOLEAN NOT NULL DEFAULT false,
    added_at TIMESTAMP NOT NULL DEFAULT NOW(),
    UNIQUE(address, chain)
);

CREATE INDEX IF NOT EXISTS idx_wallet_addresses_user_id ON wallet_addresses(user_id);
CREATE INDEX IF NOT EXISTS idx_wallet_addresses_address ON wallet_addresses(address);

-- Assets table
CREATE TABLE IF NOT EXISTS assets (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    asset_type VARCHAR(50) NOT NULL,
    title VARCHAR(500) NOT NULL,
    description TEXT,
    valuation DECIMAL(20, 2) NOT NULL,
    location_country VARCHAR(2),
    location_state VARCHAR(50),
    location_city VARCHAR(255),
    fraction_count INTEGER NOT NULL,
    available_fractions INTEGER NOT NULL,
    ownership_contract_address VARCHAR(255),
    ownership_chain VARCHAR(50),
    spv_entity_id VARCHAR(255),
    verification_status VARCHAR(50) NOT NULL DEFAULT 'PENDING',
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_assets_type ON assets(asset_type);
CREATE INDEX IF NOT EXISTS idx_assets_verification_status ON assets(verification_status);
CREATE INDEX IF NOT EXISTS idx_assets_contract_address ON assets(ownership_contract_address);

-- Ownership records table
CREATE TABLE IF NOT EXISTS ownership_records (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    asset_id UUID NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
    owner_address VARCHAR(255) NOT NULL,
    fraction_count INTEGER NOT NULL,
    ownership_percentage DECIMAL(10, 6) NOT NULL,
    acquired_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_ownership_asset_id ON ownership_records(asset_id);
CREATE INDEX IF NOT EXISTS idx_ownership_owner_address ON ownership_records(owner_address);
CREATE UNIQUE INDEX IF NOT EXISTS idx_ownership_asset_owner ON ownership_records(asset_id, owner_address);

-- Payments table
CREATE TABLE IF NOT EXISTS payments (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    payment_id VARCHAR(255) UNIQUE NOT NULL,
    user_id UUID NOT NULL REFERENCES users(id),
    asset_id UUID NOT NULL REFERENCES assets(id),
    payment_chain VARCHAR(50) NOT NULL,
    payment_address VARCHAR(255) NOT NULL,
    amount_required DECIMAL(30, 18) NOT NULL,
    amount_paid DECIMAL(30, 18),
    usd_value DECIMAL(20, 2) NOT NULL,
    tx_hash VARCHAR(255),
    confirmations INTEGER DEFAULT 0,
    finality_reached BOOLEAN DEFAULT false,
    status VARCHAR(50) NOT NULL,
    price_snapshot JSONB NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW(),
    expires_at TIMESTAMP NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_payments_user_id ON payments(user_id);
CREATE INDEX IF NOT EXISTS idx_payments_asset_id ON payments(asset_id);
CREATE INDEX IF NOT EXISTS idx_payments_status ON payments(status);
CREATE INDEX IF NOT EXISTS idx_payments_tx_hash ON payments(tx_hash);

-- Proposals table
CREATE TABLE IF NOT EXISTS proposals (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    asset_id UUID NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
    proposal_type VARCHAR(50) NOT NULL,
    title VARCHAR(500) NOT NULL,
    description TEXT,
    proposer_address VARCHAR(255) NOT NULL,
    voting_start_time TIMESTAMP NOT NULL,
    voting_end_time TIMESTAMP NOT NULL,
    status VARCHAR(50) NOT NULL,
    votes_for DECIMAL(20, 6) DEFAULT 0,
    votes_against DECIMAL(20, 6) DEFAULT 0,
    total_voting_power DECIMAL(20, 6) NOT NULL,
    quorum_required DECIMAL(10, 6) NOT NULL,
    execution_data TEXT,
    executed_at TIMESTAMP,
    created_at TIMESTAMP NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_proposals_asset_id ON proposals(asset_id);
CREATE INDEX IF NOT EXISTS idx_proposals_status ON proposals(status);
CREATE INDEX IF NOT EXISTS idx_proposals_voting_end_time ON proposals(voting_end_time);

-- Votes table
CREATE TABLE IF NOT EXISTS votes (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    proposal_id UUID NOT NULL REFERENCES proposals(id) ON DELETE CASCADE,
    voter_address VARCHAR(255) NOT NULL,
    support BOOLEAN NOT NULL,
    voting_power DECIMAL(20, 6) NOT NULL,
    tx_hash VARCHAR(255),
    voted_at TIMESTAMP NOT NULL DEFAULT NOW(),
    UNIQUE(proposal_id, voter_address)
);

CREATE INDEX IF NOT EXISTS idx_votes_proposal_id ON votes(proposal_id);
CREATE INDEX IF NOT EXISTS idx_votes_voter_address ON votes(voter_address);

-- Revenue distributions table
CREATE TABLE IF NOT EXISTS revenue_distributions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    asset_id UUID NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
    distribution_period VARCHAR(50) NOT NULL,
    total_revenue DECIMAL(20, 2) NOT NULL,
    total_fees DECIMAL(20, 2) NOT NULL,
    distributable_amount DECIMAL(20, 2) NOT NULL,
    distribution_token VARCHAR(50) NOT NULL,
    status VARCHAR(50) NOT NULL,
    distributed_at TIMESTAMP,
    created_at TIMESTAMP NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_revenue_distributions_asset_id ON revenue_distributions(asset_id);
CREATE INDEX IF NOT EXISTS idx_revenue_distributions_status ON revenue_distributions(status);

-- Compliance records table
CREATE TABLE IF NOT EXISTS compliance_records (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    record_type VARCHAR(50) NOT NULL,
    data JSONB NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    expires_at TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_compliance_user_id ON compliance_records(user_id);
CREATE INDEX IF NOT EXISTS idx_compliance_type ON compliance_records(record_type);
CREATE INDEX IF NOT EXISTS idx_compliance_expires_at ON compliance_records(expires_at);
