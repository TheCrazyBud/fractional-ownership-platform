-- Create notifications table
-- Requirements: 6.2 (Proposal notification tracking)

CREATE TABLE IF NOT EXISTS notifications (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    notification_type TEXT NOT NULL,
    title VARCHAR(200) NOT NULL,
    message TEXT NOT NULL,
    channel TEXT NOT NULL, -- EMAIL, PUSH, or BOTH
    status TEXT NOT NULL DEFAULT 'PENDING', -- PENDING, SENT, FAILED, DELIVERED
    metadata JSONB,
    sent_at TIMESTAMP,
    delivered_at TIMESTAMP,
    error_message TEXT,
    created_at TIMESTAMP NOT NULL DEFAULT NOW()
);

-- Create indexes for efficient queries
CREATE INDEX idx_notifications_user_id ON notifications(user_id);
CREATE INDEX idx_notifications_status ON notifications(status);
CREATE INDEX idx_notifications_type ON notifications(notification_type);
CREATE INDEX idx_notifications_created_at ON notifications(created_at DESC);
CREATE INDEX idx_notifications_user_status ON notifications(user_id, status);

-- Add comment
COMMENT ON TABLE notifications IS 'Stores notification records for email and push notifications sent to users';
COMMENT ON COLUMN notifications.notification_type IS 'Type of notification: PROPOSAL_CREATED, PROPOSAL_VOTED, PROPOSAL_EXECUTED, REVENUE_DISTRIBUTED, etc.';
COMMENT ON COLUMN notifications.channel IS 'Delivery channel: EMAIL, PUSH, or BOTH';
COMMENT ON COLUMN notifications.status IS 'Delivery status: PENDING, SENT, FAILED, DELIVERED';
COMMENT ON COLUMN notifications.metadata IS 'Additional data specific to the notification type (e.g., proposal_id, asset_id)';
COMMENT ON COLUMN notifications.sent_at IS 'Timestamp when notification was sent to the delivery service';
COMMENT ON COLUMN notifications.delivered_at IS 'Timestamp when notification was delivered/read by the user';
COMMENT ON COLUMN notifications.error_message IS 'Error message if notification delivery failed';
