use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Verification request for an asset
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct VerificationRequest {
    pub id: Uuid,
    pub asset_id: Uuid,
    pub request_type: VerificationType,
    pub status: VerificationRequestStatus,
    pub provider: String,
    pub provider_request_id: Option<String>,
    pub verification_report_url: Option<String>,
    pub rejection_reason: Option<String>,
    pub requested_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Type of verification required
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "VARCHAR", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum VerificationType {
    /// Document verification only
    DocumentReview,
    /// Physical on-site inspection
    PhysicalInspection,
    /// Full verification (documents + physical)
    Full,
}

impl std::fmt::Display for VerificationType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            VerificationType::DocumentReview => write!(f, "DOCUMENT_REVIEW"),
            VerificationType::PhysicalInspection => write!(f, "PHYSICAL_INSPECTION"),
            VerificationType::Full => write!(f, "FULL"),
        }
    }
}

/// Status of a verification request
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "VARCHAR", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum VerificationRequestStatus {
    /// Request created but not yet submitted to provider
    Pending,
    /// Submitted to verification provider
    Submitted,
    /// Provider is actively verifying
    InProgress,
    /// Verification completed successfully
    Completed,
    /// Verification failed or rejected
    Rejected,
    /// Request cancelled
    Cancelled,
}

impl std::fmt::Display for VerificationRequestStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            VerificationRequestStatus::Pending => write!(f, "PENDING"),
            VerificationRequestStatus::Submitted => write!(f, "SUBMITTED"),
            VerificationRequestStatus::InProgress => write!(f, "IN_PROGRESS"),
            VerificationRequestStatus::Completed => write!(f, "COMPLETED"),
            VerificationRequestStatus::Rejected => write!(f, "REJECTED"),
            VerificationRequestStatus::Cancelled => write!(f, "CANCELLED"),
        }
    }
}

/// Request to create a verification request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateVerificationRequest {
    pub asset_id: Uuid,
    pub verification_type: VerificationType,
}

/// Verification report published for an asset
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerificationReport {
    pub verification_id: Uuid,
    pub asset_id: Uuid,
    pub verification_type: VerificationType,
    pub provider: String,
    pub report_url: String,
    pub verified_at: DateTime<Utc>,
    pub summary: String,
}

/// Response from third-party verification provider
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerificationProviderResponse {
    pub provider_request_id: String,
    pub status: VerificationRequestStatus,
    pub report_url: Option<String>,
    pub rejection_reason: Option<String>,
}

impl VerificationRequest {
    /// Check if verification is complete
    pub fn is_complete(&self) -> bool {
        matches!(self.status, VerificationRequestStatus::Completed)
    }

    /// Check if verification is rejected
    pub fn is_rejected(&self) -> bool {
        matches!(self.status, VerificationRequestStatus::Rejected)
    }

    /// Check if verification is in progress
    pub fn is_in_progress(&self) -> bool {
        matches!(
            self.status,
            VerificationRequestStatus::Submitted | VerificationRequestStatus::InProgress
        )
    }

    /// Check if verification can be cancelled
    pub fn can_be_cancelled(&self) -> bool {
        matches!(
            self.status,
            VerificationRequestStatus::Pending | VerificationRequestStatus::Submitted
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_verification(status: VerificationRequestStatus) -> VerificationRequest {
        VerificationRequest {
            id: Uuid::new_v4(),
            asset_id: Uuid::new_v4(),
            request_type: VerificationType::Full,
            status,
            provider: "TestProvider".to_string(),
            provider_request_id: Some("test-123".to_string()),
            verification_report_url: None,
            rejection_reason: None,
            requested_at: Utc::now(),
            completed_at: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    #[test]
    fn test_is_complete() {
        let verification = create_test_verification(VerificationRequestStatus::Completed);
        assert!(verification.is_complete());

        let verification = create_test_verification(VerificationRequestStatus::Pending);
        assert!(!verification.is_complete());
    }

    #[test]
    fn test_is_rejected() {
        let verification = create_test_verification(VerificationRequestStatus::Rejected);
        assert!(verification.is_rejected());

        let verification = create_test_verification(VerificationRequestStatus::Completed);
        assert!(!verification.is_rejected());
    }

    #[test]
    fn test_is_in_progress() {
        let verification = create_test_verification(VerificationRequestStatus::Submitted);
        assert!(verification.is_in_progress());

        let verification = create_test_verification(VerificationRequestStatus::InProgress);
        assert!(verification.is_in_progress());

        let verification = create_test_verification(VerificationRequestStatus::Completed);
        assert!(!verification.is_in_progress());
    }

    #[test]
    fn test_can_be_cancelled() {
        let verification = create_test_verification(VerificationRequestStatus::Pending);
        assert!(verification.can_be_cancelled());

        let verification = create_test_verification(VerificationRequestStatus::Submitted);
        assert!(verification.can_be_cancelled());

        let verification = create_test_verification(VerificationRequestStatus::InProgress);
        assert!(!verification.can_be_cancelled());

        let verification = create_test_verification(VerificationRequestStatus::Completed);
        assert!(!verification.can_be_cancelled());
    }

    #[test]
    fn test_verification_type_display() {
        assert_eq!(
            VerificationType::DocumentReview.to_string(),
            "DOCUMENT_REVIEW"
        );
        assert_eq!(
            VerificationType::PhysicalInspection.to_string(),
            "PHYSICAL_INSPECTION"
        );
        assert_eq!(VerificationType::Full.to_string(), "FULL");
    }

    #[test]
    fn test_verification_status_display() {
        assert_eq!(
            VerificationRequestStatus::Pending.to_string(),
            "PENDING"
        );
        assert_eq!(
            VerificationRequestStatus::Submitted.to_string(),
            "SUBMITTED"
        );
        assert_eq!(
            VerificationRequestStatus::InProgress.to_string(),
            "IN_PROGRESS"
        );
        assert_eq!(
            VerificationRequestStatus::Completed.to_string(),
            "COMPLETED"
        );
        assert_eq!(
            VerificationRequestStatus::Rejected.to_string(),
            "REJECTED"
        );
        assert_eq!(
            VerificationRequestStatus::Cancelled.to_string(),
            "CANCELLED"
        );
    }
}
