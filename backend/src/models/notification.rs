use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Notification type
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "text")]
pub enum NotificationType {
    ProposalCreated,
    ProposalVoted,
    ProposalExecuted,
    RevenueDistributed,
    MaintenanceFeesDue,
    UsageBookingConfirmed,
    KycStatusUpdated,
    PaymentReceived,
    VerificationExpired,
    VerificationExpiring,
}

impl std::fmt::Display for NotificationType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NotificationType::ProposalCreated => write!(f, "PROPOSAL_CREATED"),
            NotificationType::ProposalVoted => write!(f, "PROPOSAL_VOTED"),
            NotificationType::ProposalExecuted => write!(f, "PROPOSAL_EXECUTED"),
            NotificationType::RevenueDistributed => write!(f, "REVENUE_DISTRIBUTED"),
            NotificationType::MaintenanceFeesDue => write!(f, "MAINTENANCE_FEES_DUE"),
            NotificationType::UsageBookingConfirmed => write!(f, "USAGE_BOOKING_CONFIRMED"),
            NotificationType::KycStatusUpdated => write!(f, "KYC_STATUS_UPDATED"),
            NotificationType::PaymentReceived => write!(f, "PAYMENT_RECEIVED"),
            NotificationType::VerificationExpired => write!(f, "VERIFICATION_EXPIRED"),
            NotificationType::VerificationExpiring => write!(f, "VERIFICATION_EXPIRING"),
        }
    }
}

/// Notification delivery channel
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum NotificationChannel {
    Email,
    Push,
    Both,
}

/// Notification status
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "text")]
pub enum NotificationStatus {
    Pending,
    Sent,
    Failed,
    Delivered,
}

impl std::fmt::Display for NotificationStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NotificationStatus::Pending => write!(f, "PENDING"),
            NotificationStatus::Sent => write!(f, "SENT"),
            NotificationStatus::Failed => write!(f, "FAILED"),
            NotificationStatus::Delivered => write!(f, "DELIVERED"),
        }
    }
}

/// Notification record
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Notification {
    pub id: Uuid,
    pub user_id: Uuid,
    pub notification_type: String,
    pub title: String,
    pub message: String,
    pub channel: String,
    pub status: String,
    pub metadata: Option<serde_json::Value>,
    pub sent_at: Option<DateTime<Utc>>,
    pub delivered_at: Option<DateTime<Utc>>,
    pub error_message: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// Request to send a notification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SendNotificationRequest {
    pub user_id: Uuid,
    pub notification_type: NotificationType,
    pub title: String,
    pub message: String,
    pub channel: NotificationChannel,
    pub metadata: Option<serde_json::Value>,
}

/// Notification delivery result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationDeliveryResult {
    pub notification_id: Uuid,
    pub user_id: Uuid,
    pub channel: String,
    pub status: NotificationStatus,
    pub sent_at: Option<DateTime<Utc>>,
    pub error_message: Option<String>,
}
