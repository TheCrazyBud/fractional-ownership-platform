-- Create verification_requests table for tracking asset verification workflow
-- Requirements: 1.4, 13.1, 13.2, 13.3

CREATE TABLE IF NOT EXISTS verification_requests (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    asset_id UUID NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
    request_type VARCHAR(50) NOT NULL,
    status VARCHAR(50) NOT NULL,
    provider VARCHAR(255) NOT NULL,
    provider_request_id VARCHAR(255),
    verification_report_url TEXT,
    rejection_reason TEXT,
    requested_at TIMESTAMP NOT NULL,
    completed_at TIMESTAMP,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW()
);

-- Create indexes for efficient querying
CREATE INDEX idx_verification_requests_asset_id ON verification_requests(asset_id);
CREATE INDEX idx_verification_requests_status ON verification_requests(status);
CREATE INDEX idx_verification_requests_provider_request_id ON verification_requests(provider_request_id);
CREATE INDEX idx_verification_requests_requested_at ON verification_requests(requested_at);

-- Add comment to table
COMMENT ON TABLE verification_requests IS 'Tracks third-party verification requests for assets';
COMMENT ON COLUMN verification_requests.request_type IS 'Type of verification: DOCUMENT_REVIEW, PHYSICAL_INSPECTION, or FULL';
COMMENT ON COLUMN verification_requests.status IS 'Status: PENDING, SUBMITTED, IN_PROGRESS, COMPLETED, REJECTED, or CANCELLED';
COMMENT ON COLUMN verification_requests.provider IS 'Name of the third-party verification provider';
COMMENT ON COLUMN verification_requests.provider_request_id IS 'External ID from the verification provider';
COMMENT ON COLUMN verification_requests.verification_report_url IS 'URL to the published verification report';
COMMENT ON COLUMN verification_requests.rejection_reason IS 'Reason for rejection if status is REJECTED';
