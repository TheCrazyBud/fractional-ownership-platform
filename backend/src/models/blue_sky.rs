use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct StateRegistration {
    pub id: Uuid,
    pub asset_id: Uuid,
    pub exemption_id: Uuid,
    pub state_code: String,
    pub registration_type: String,
    pub filing_date: Option<DateTime<Utc>>,
    pub expiration_date: Option<DateTime<Utc>>,
    pub filing_fee: Option<Decimal>,
    pub confirmation_number: Option<String>,
    pub status: String,
    pub filing_data: Option<serde_json::Value>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct StateExemptionRule {
    pub id: Uuid,
    pub state_code: String,
    pub exemption_type: String,
    pub requires_filing: bool,
    pub filing_fee: Option<Decimal>,
    pub filing_requirements: Option<serde_json::Value>,
    pub investor_limits: Option<serde_json::Value>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StateRegistrationRequirement {
    pub state_code: String,
    pub registration_type: String,
    pub filing_fee: Decimal,
    pub required_documents: Vec<String>,
    pub deadline: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StateFilingDocument {
    pub registration_id: Uuid,
    pub state_code: String,
    pub document_type: String,
    pub document_data: serde_json::Value,
    pub generated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RegistrationType {
    NoticeFiling,
    Registration,
    Exemption,
}

impl RegistrationType {
    pub fn as_str(&self) -> &str {
        match self {
            RegistrationType::NoticeFiling => "NOTICE_FILING",
            RegistrationType::Registration => "REGISTRATION",
            RegistrationType::Exemption => "EXEMPTION",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RegistrationStatus {
    Required,
    Filed,
    Approved,
    Expired,
}

impl RegistrationStatus {
    pub fn as_str(&self) -> &str {
        match self {
            RegistrationStatus::Required => "REQUIRED",
            RegistrationStatus::Filed => "FILED",
            RegistrationStatus::Approved => "APPROVED",
            RegistrationStatus::Expired => "EXPIRED",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateStateRegistrationRequest {
    pub asset_id: Uuid,
    pub exemption_id: Uuid,
    pub state_code: String,
    pub registration_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateStateRulesRequest {
    pub state_code: String,
    pub exemption_type: String,
    pub requires_filing: bool,
    pub filing_fee: Option<Decimal>,
    pub filing_requirements: Option<serde_json::Value>,
    pub investor_limits: Option<serde_json::Value>,
}
