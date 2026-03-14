use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Accredited investor verification record
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct AccreditedInvestorVerification {
    pub id: Uuid,
    pub user_id: Uuid,
    pub verification_method: String,
    pub verification_provider: Option<String>,
    pub verification_data: serde_json::Value,
    pub status: String,
    pub verified_at: Option<DateTime<Utc>>,
    pub expires_at: Option<DateTime<Utc>>,
    pub third_party_verification_id: Option<String>,
    pub third_party_response: Option<serde_json::Value>,
    pub rejection_reason: Option<String>,
    pub reviewer_id: Option<Uuid>,
    pub reviewed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Verification method for accredited investor
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum VerificationMethod {
    Income,      // $200K individual, $300K joint for last 2 years
    NetWorth,    // $1M+ excluding primary residence
    Professional, // Series 7, 65, 82 license holders
    Entity,      // Entity with $5M+ in assets
}

impl std::fmt::Display for VerificationMethod {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            VerificationMethod::Income => write!(f, "INCOME"),
            VerificationMethod::NetWorth => write!(f, "NET_WORTH"),
            VerificationMethod::Professional => write!(f, "PROFESSIONAL"),
            VerificationMethod::Entity => write!(f, "ENTITY"),
        }
    }
}

/// Verification status
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum VerificationStatus {
    Pending,
    Approved,
    Rejected,
    Expired,
}

impl std::fmt::Display for VerificationStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            VerificationStatus::Pending => write!(f, "PENDING"),
            VerificationStatus::Approved => write!(f, "APPROVED"),
            VerificationStatus::Rejected => write!(f, "REJECTED"),
            VerificationStatus::Expired => write!(f, "EXPIRED"),
        }
    }
}

/// Request to initiate accredited investor verification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InitiateAccreditedVerificationRequest {
    pub user_id: Uuid,
    pub verification_method: VerificationMethod,
    pub verification_data: serde_json::Value,
}

/// Income verification data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IncomeVerificationData {
    pub annual_income: f64,
    pub joint_income: Option<f64>,
    pub year_1: i32,
    pub year_2: i32,
    pub tax_return_urls: Vec<String>,
    pub w2_urls: Vec<String>,
}

/// Net worth verification data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetWorthVerificationData {
    pub total_assets: f64,
    pub total_liabilities: f64,
    pub primary_residence_value: f64,
    pub primary_residence_mortgage: f64,
    pub net_worth: f64, // Excluding primary residence
    pub bank_statement_urls: Vec<String>,
    pub brokerage_statement_urls: Vec<String>,
}

/// Professional certification verification data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfessionalVerificationData {
    pub license_type: String, // "SERIES_7", "SERIES_65", "SERIES_82"
    pub license_number: String,
    pub issuing_authority: String,
    pub issue_date: String,
    pub expiration_date: Option<String>,
    pub verification_url: Option<String>,
}

/// Entity verification data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityVerificationData {
    pub entity_name: String,
    pub entity_type: String, // "CORPORATION", "LLC", "PARTNERSHIP", "TRUST"
    pub total_assets: f64,
    pub financial_statement_url: String,
    pub formation_documents_url: String,
}

/// Response from accredited investor verification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccreditedVerificationResponse {
    pub verification_id: Uuid,
    pub user_id: Uuid,
    pub status: String,
    pub is_accredited: bool,
    pub verified_at: Option<DateTime<Utc>>,
    pub expires_at: Option<DateTime<Utc>>,
}

impl AccreditedInvestorVerification {
    /// Check if verification is expired
    pub fn is_expired(&self) -> bool {
        if let Some(expires_at) = self.expires_at {
            Utc::now() > expires_at
        } else {
            false
        }
    }

    /// Check if verification is approved and not expired
    pub fn is_valid(&self) -> bool {
        self.status == "APPROVED" && !self.is_expired()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_verification_method_display() {
        assert_eq!(VerificationMethod::Income.to_string(), "INCOME");
        assert_eq!(VerificationMethod::NetWorth.to_string(), "NET_WORTH");
        assert_eq!(VerificationMethod::Professional.to_string(), "PROFESSIONAL");
        assert_eq!(VerificationMethod::Entity.to_string(), "ENTITY");
    }

    #[test]
    fn test_verification_status_display() {
        assert_eq!(VerificationStatus::Pending.to_string(), "PENDING");
        assert_eq!(VerificationStatus::Approved.to_string(), "APPROVED");
        assert_eq!(VerificationStatus::Rejected.to_string(), "REJECTED");
        assert_eq!(VerificationStatus::Expired.to_string(), "EXPIRED");
    }
}
