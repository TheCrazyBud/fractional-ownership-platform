// SAR (Suspicious Activity Report) Models
// Supports AML compliance and FinCEN reporting requirements

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Suspicious activity detected by the system
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct SuspiciousActivity {
    pub id: Uuid,
    pub user_id: Option<Uuid>,
    pub activity_type: String,
    pub detection_rule: String,
    pub transaction_ids: Option<serde_json::Value>,
    pub amount: Option<Decimal>,
    pub description: String,
    pub risk_score: i32,
    pub status: String,
    pub reviewer_id: Option<Uuid>,
    pub review_notes: Option<String>,
    pub detected_at: DateTime<Utc>,
    pub reviewed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

/// SAR filing record
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct SARFiling {
    pub id: Uuid,
    pub suspicious_activity_id: Uuid,
    pub sar_number: Option<String>,
    pub filing_date: Option<DateTime<Utc>>,
    pub fincen_confirmation: Option<String>,
    pub sar_data: serde_json::Value,
    pub status: String,
    pub submission_response: Option<serde_json::Value>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Activity type enumeration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ActivityType {
    LargeTransaction,
    RapidMovement,
    Structuring,
    SanctionedJurisdiction,
    UnusualPattern,
}

impl ActivityType {
    pub fn as_str(&self) -> &str {
        match self {
            ActivityType::LargeTransaction => "LARGE_TRANSACTION",
            ActivityType::RapidMovement => "RAPID_MOVEMENT",
            ActivityType::Structuring => "STRUCTURING",
            ActivityType::SanctionedJurisdiction => "SANCTIONED_JURISDICTION",
            ActivityType::UnusualPattern => "UNUSUAL_PATTERN",
        }
    }
}

/// Suspicious activity status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum SuspiciousActivityStatus {
    Detected,
    UnderReview,
    Filed,
    Dismissed,
}

impl SuspiciousActivityStatus {
    pub fn as_str(&self) -> &str {
        match self {
            SuspiciousActivityStatus::Detected => "DETECTED",
            SuspiciousActivityStatus::UnderReview => "UNDER_REVIEW",
            SuspiciousActivityStatus::Filed => "FILED",
            SuspiciousActivityStatus::Dismissed => "DISMISSED",
        }
    }
}

/// SAR filing status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum SARFilingStatus {
    Draft,
    Submitted,
    Accepted,
    Rejected,
}

impl SARFilingStatus {
    pub fn as_str(&self) -> &str {
        match self {
            SARFilingStatus::Draft => "DRAFT",
            SARFilingStatus::Submitted => "SUBMITTED",
            SARFilingStatus::Accepted => "ACCEPTED",
            SARFilingStatus::Rejected => "REJECTED",
        }
    }
}

/// Review action for suspicious activity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ReviewAction {
    Approve,
    Dismiss,
    RequestMoreInfo,
}

/// Transaction data for SAR detection
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    pub id: Uuid,
    pub user_id: Uuid,
    pub amount: Decimal,
    pub timestamp: DateTime<Utc>,
    pub transaction_type: String,
    pub source_jurisdiction: Option<String>,
    pub destination_jurisdiction: Option<String>,
}

/// SAR form data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SARFormData {
    pub filing_institution: String,
    pub filing_institution_tin: String,
    pub subject_information: SubjectInformation,
    pub suspicious_activity_information: SuspiciousActivityInformation,
    pub narrative: String,
    pub filing_date: DateTime<Utc>,
}

/// Subject information for SAR
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubjectInformation {
    pub name: String,
    pub address: String,
    pub identification_type: String,
    pub identification_number: String,
    pub date_of_birth: Option<String>,
}

/// Suspicious activity information for SAR
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SuspiciousActivityInformation {
    pub activity_type: String,
    pub date_of_activity: DateTime<Utc>,
    pub amount_involved: Decimal,
    pub transaction_count: i32,
    pub description: String,
}

/// Create suspicious activity request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateSuspiciousActivityRequest {
    pub user_id: Option<Uuid>,
    pub activity_type: String,
    pub detection_rule: String,
    pub transaction_ids: Vec<Uuid>,
    pub amount: Option<Decimal>,
    pub description: String,
    pub risk_score: i32,
}

/// Review suspicious activity request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewSuspiciousActivityRequest {
    pub reviewer_id: Uuid,
    pub action: ReviewAction,
    pub notes: String,
}
