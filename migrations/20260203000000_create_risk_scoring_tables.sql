-- Migration: Create Risk Scoring and Security Tables
-- Phase 1: Foundation & Critical Security

-- Create user_risk_profiles table
CREATE TABLE user_risk_profiles (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    risk_score INTEGER NOT NULL DEFAULT 50, -- 0-100
    risk_level VARCHAR(20) NOT NULL DEFAULT 'MEDIUM', -- LOW, MEDIUM, HIGH, CRITICAL
    account_age_days INTEGER,
    login_frequency DECIMAL(10, 2),
    device_consistency_score DECIMAL(5, 2),
    location_consistency_score DECIMAL(5, 2),
    transaction_velocity DECIMAL(10, 2),
    dispute_count INTEGER DEFAULT 0,
    fraud_flags JSONB DEFAULT '[]',
    last_calculated_at TIMESTAMP NOT NULL DEFAULT NOW(),
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW(),
    UNIQUE(user_id)
);

CREATE INDEX idx_user_risk_user_id ON user_risk_profiles(user_id);
CREATE INDEX idx_user_risk_score ON user_risk_profiles(risk_score);
CREATE INDEX idx_user_risk_level ON user_risk_profiles(risk_level);

-- Create transaction_anomalies table
CREATE TABLE transaction_anomalies (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    transaction_id UUID NOT NULL,
    user_id UUID NOT NULL REFERENCES users(id),
    anomaly_type VARCHAR(50) NOT NULL, -- UNUSUAL_AMOUNT, UNUSUAL_TIME, UNUSUAL_LOCATION, etc.
    confidence_score DECIMAL(5, 2) NOT NULL, -- 0.00-1.00
    details JSONB NOT NULL,
    status VARCHAR(20) NOT NULL DEFAULT 'PENDING', -- PENDING, REVIEWED, CONFIRMED_FRAUD, FALSE_POSITIVE
    action_taken VARCHAR(50), -- BLOCKED, FLAGGED, ADDITIONAL_VERIFICATION
    reviewed_by UUID REFERENCES users(id),
    reviewed_at TIMESTAMP,
    created_at TIMESTAMP NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_anomalies_transaction ON transaction_anomalies(transaction_id);
CREATE INDEX idx_anomalies_user ON transaction_anomalies(user_id);
CREATE INDEX idx_anomalies_status ON transaction_anomalies(status);
CREATE INDEX idx_anomalies_type ON transaction_anomalies(anomaly_type);

-- Add liveness and device fingerprinting columns to users table
ALTER TABLE users ADD COLUMN IF NOT EXISTS liveness_verified BOOLEAN DEFAULT false;
ALTER TABLE users ADD COLUMN IF NOT EXISTS liveness_verified_at TIMESTAMP;
ALTER TABLE users ADD COLUMN IF NOT EXISTS device_fingerprint VARCHAR(255);
ALTER TABLE users ADD COLUMN IF NOT EXISTS anti_phishing_code VARCHAR(20);

-- Create device_fingerprints table
CREATE TABLE device_fingerprints (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    fingerprint_hash VARCHAR(255) NOT NULL,
    device_type VARCHAR(50),
    browser VARCHAR(100),
    os VARCHAR(100),
    first_seen_at TIMESTAMP NOT NULL DEFAULT NOW(),
    last_seen_at TIMESTAMP NOT NULL DEFAULT NOW(),
    is_trusted BOOLEAN DEFAULT false,
    created_at TIMESTAMP NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_device_fingerprints_user ON device_fingerprints(user_id);
CREATE INDEX idx_device_fingerprints_hash ON device_fingerprints(fingerprint_hash);

-- Create whitelisted_wallets table
CREATE TABLE whitelisted_wallets (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    wallet_address VARCHAR(255) NOT NULL,
    chain VARCHAR(20) NOT NULL, -- BTC, ETH, SOL
    label VARCHAR(100),
    status VARCHAR(20) NOT NULL DEFAULT 'PENDING', -- PENDING, ACTIVE, REMOVED
    activation_date TIMESTAMP,
    added_at TIMESTAMP NOT NULL DEFAULT NOW(),
    removed_at TIMESTAMP,
    UNIQUE(user_id, wallet_address, chain)
);

CREATE INDEX idx_whitelisted_wallets_user ON whitelisted_wallets(user_id);
CREATE INDEX idx_whitelisted_wallets_status ON whitelisted_wallets(status);

-- Create withdrawal_requests table
CREATE TABLE withdrawal_requests (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id),
    amount DECIMAL(20, 8) NOT NULL,
    currency VARCHAR(10) NOT NULL,
    destination_wallet VARCHAR(255) NOT NULL,
    chain VARCHAR(20) NOT NULL,
    status VARCHAR(20) NOT NULL DEFAULT 'PENDING', -- PENDING, COOLING, APPROVED, REJECTED, COMPLETED
    cooling_until TIMESTAMP,
    approved_at TIMESTAMP,
    completed_at TIMESTAMP,
    transaction_hash VARCHAR(255),
    rejection_reason TEXT,
    created_at TIMESTAMP NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_withdrawal_requests_user ON withdrawal_requests(user_id);
CREATE INDEX idx_withdrawal_requests_status ON withdrawal_requests(status);
CREATE INDEX idx_withdrawal_requests_cooling ON withdrawal_requests(cooling_until);
