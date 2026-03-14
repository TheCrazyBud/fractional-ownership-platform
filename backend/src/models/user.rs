use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// User model representing a platform user
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct User {
    pub id: Uuid,
    pub email: String,
    pub kyc_status: String,
    pub jurisdiction_country: Option<String>,
    pub jurisdiction_state: Option<String>,
    pub address_line1: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub postal_code: Option<String>,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub tax_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub last_login_at: Option<DateTime<Utc>>,
}

/// KYC verification status
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "VARCHAR", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum KycStatus {
    Pending,
    Approved,
    Rejected,
    Expired,
}

impl std::fmt::Display for KycStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            KycStatus::Pending => write!(f, "PENDING"),
            KycStatus::Approved => write!(f, "APPROVED"),
            KycStatus::Rejected => write!(f, "REJECTED"),
            KycStatus::Expired => write!(f, "EXPIRED"),
        }
    }
}

/// Wallet address associated with a user
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct WalletAddress {
    pub id: Uuid,
    pub user_id: Uuid,
    pub address: String,
    pub chain: String,
    pub verified: bool,
    pub added_at: DateTime<Utc>,
}

/// Request to create a new user
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateUserRequest {
    pub email: String,
    pub wallet_address: String,
    pub wallet_signature: String,
}

/// Request to add a wallet address
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddWalletRequest {
    pub address: String,
    pub chain: String,
    pub signature: String,
}

/// User profile update request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateUserRequest {
    pub jurisdiction_country: Option<String>,
    pub jurisdiction_state: Option<String>,
}

impl User {
    /// Check if user has completed KYC
    pub fn is_kyc_approved(&self) -> bool {
        self.kyc_status == "APPROVED"
    }

    /// Check if user needs KYC renewal
    pub fn needs_kyc_renewal(&self) -> bool {
        self.kyc_status == "EXPIRED"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_user(kyc_status: &str) -> User {
        User {
            id: Uuid::new_v4(),
            email: "test@example.com".to_string(),
            kyc_status: kyc_status.to_string(),
            jurisdiction_country: Some("US".to_string()),
            jurisdiction_state: Some("CA".to_string()),
            created_at: Utc::now(),
            updated_at: Utc::now(),
            last_login_at: None,
        }
    }

    #[test]
    fn test_is_kyc_approved_when_approved() {
        let user = create_test_user("APPROVED");
        assert!(user.is_kyc_approved());
    }

    #[test]
    fn test_is_kyc_approved_when_pending() {
        let user = create_test_user("PENDING");
        assert!(!user.is_kyc_approved());
    }

    #[test]
    fn test_is_kyc_approved_when_rejected() {
        let user = create_test_user("REJECTED");
        assert!(!user.is_kyc_approved());
    }

    #[test]
    fn test_is_kyc_approved_when_expired() {
        let user = create_test_user("EXPIRED");
        assert!(!user.is_kyc_approved());
    }

    #[test]
    fn test_needs_kyc_renewal_when_expired() {
        let user = create_test_user("EXPIRED");
        assert!(user.needs_kyc_renewal());
    }

    #[test]
    fn test_needs_kyc_renewal_when_approved() {
        let user = create_test_user("APPROVED");
        assert!(!user.needs_kyc_renewal());
    }

    #[test]
    fn test_kyc_status_display() {
        assert_eq!(KycStatus::Pending.to_string(), "PENDING");
        assert_eq!(KycStatus::Approved.to_string(), "APPROVED");
        assert_eq!(KycStatus::Rejected.to_string(), "REJECTED");
        assert_eq!(KycStatus::Expired.to_string(), "EXPIRED");
    }
}
