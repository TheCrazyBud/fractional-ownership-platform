use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Compliance record for regulatory tracking
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ComplianceRecord {
    pub id: Uuid,
    pub user_id: Uuid,
    pub record_type: String,
    pub data: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
}

/// Type of compliance record
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "VARCHAR", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ComplianceRecordType {
    KycVerification,
    AmlScreening,
    AccreditedInvestor,
    SanctionsCheck,
    TransactionReport,
    AuditTrail,
}

impl std::fmt::Display for ComplianceRecordType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ComplianceRecordType::KycVerification => write!(f, "KYC_VERIFICATION"),
            ComplianceRecordType::AmlScreening => write!(f, "AML_SCREENING"),
            ComplianceRecordType::AccreditedInvestor => write!(f, "ACCREDITED_INVESTOR"),
            ComplianceRecordType::SanctionsCheck => write!(f, "SANCTIONS_CHECK"),
            ComplianceRecordType::TransactionReport => write!(f, "TRANSACTION_REPORT"),
            ComplianceRecordType::AuditTrail => write!(f, "AUDIT_TRAIL"),
        }
    }
}

impl ComplianceRecordType {
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "KYC_VERIFICATION" => Some(ComplianceRecordType::KycVerification),
            "AML_SCREENING" => Some(ComplianceRecordType::AmlScreening),
            "ACCREDITED_INVESTOR" => Some(ComplianceRecordType::AccreditedInvestor),
            "SANCTIONS_CHECK" => Some(ComplianceRecordType::SanctionsCheck),
            "TRANSACTION_REPORT" => Some(ComplianceRecordType::TransactionReport),
            "AUDIT_TRAIL" => Some(ComplianceRecordType::AuditTrail),
            _ => None,
        }
    }
}

/// Request to create a compliance record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateComplianceRecordRequest {
    pub user_id: Uuid,
    pub record_type: ComplianceRecordType,
    pub data: serde_json::Value,
    pub expires_at: Option<DateTime<Utc>>,
}

/// AML risk level
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RiskLevel {
    Low,
    Medium,
    High,
    Prohibited,
}

/// AML screening result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AmlResult {
    pub user_id: Uuid,
    pub risk_level: RiskLevel,
    pub flags: Vec<String>,
    pub screened_at: DateTime<Utc>,
}

/// KYC verification data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KycData {
    pub full_name: String,
    pub date_of_birth: String,
    pub nationality: String,
    pub address: String,
    pub id_document_url: String,
    pub selfie_document_url: String,
}

impl ComplianceRecord {
    /// Check if record has expired
    pub fn is_expired(&self) -> bool {
        if let Some(expires_at) = self.expires_at {
            Utc::now() > expires_at
        } else {
            false
        }
    }

    /// Check if record should be retained (7 years for KYC/AML, 10 years for audit trail)
    pub fn should_be_retained(&self) -> bool {
        let retention_years = match self.record_type.as_str() {
            "KYC_VERIFICATION" | "AML_SCREENING" => 7,
            "AUDIT_TRAIL" => 10,
            _ => 7,
        };

        let retention_date = self.created_at + chrono::Duration::days(retention_years * 365);
        Utc::now() < retention_date
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn create_test_compliance_record(
        record_type: &str,
        created_at: DateTime<Utc>,
        expires_at: Option<DateTime<Utc>>,
    ) -> ComplianceRecord {
        ComplianceRecord {
            id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            record_type: record_type.to_string(),
            data: json!({"test": "data"}),
            created_at,
            expires_at,
        }
    }

    #[test]
    fn test_is_expired_when_expired() {
        let expires_at = Utc::now() - chrono::Duration::hours(1);
        let record = create_test_compliance_record(
            "KYC_VERIFICATION",
            Utc::now(),
            Some(expires_at),
        );
        assert!(record.is_expired());
    }

    #[test]
    fn test_is_expired_when_not_expired() {
        let expires_at = Utc::now() + chrono::Duration::hours(1);
        let record = create_test_compliance_record(
            "KYC_VERIFICATION",
            Utc::now(),
            Some(expires_at),
        );
        assert!(!record.is_expired());
    }

    #[test]
    fn test_is_expired_when_no_expiration() {
        let record = create_test_compliance_record(
            "AUDIT_TRAIL",
            Utc::now(),
            None,
        );
        assert!(!record.is_expired());
    }

    #[test]
    fn test_should_be_retained_kyc_within_7_years() {
        let created_at = Utc::now() - chrono::Duration::days(365 * 5); // 5 years ago
        let record = create_test_compliance_record(
            "KYC_VERIFICATION",
            created_at,
            None,
        );
        assert!(record.should_be_retained());
    }

    #[test]
    fn test_should_be_retained_kyc_after_7_years() {
        let created_at = Utc::now() - chrono::Duration::days(365 * 8); // 8 years ago
        let record = create_test_compliance_record(
            "KYC_VERIFICATION",
            created_at,
            None,
        );
        assert!(!record.should_be_retained());
    }

    #[test]
    fn test_should_be_retained_aml_within_7_years() {
        let created_at = Utc::now() - chrono::Duration::days(365 * 6); // 6 years ago
        let record = create_test_compliance_record(
            "AML_SCREENING",
            created_at,
            None,
        );
        assert!(record.should_be_retained());
    }

    #[test]
    fn test_should_be_retained_audit_trail_within_10_years() {
        let created_at = Utc::now() - chrono::Duration::days(365 * 9); // 9 years ago
        let record = create_test_compliance_record(
            "AUDIT_TRAIL",
            created_at,
            None,
        );
        assert!(record.should_be_retained());
    }

    #[test]
    fn test_should_be_retained_audit_trail_after_10_years() {
        let created_at = Utc::now() - chrono::Duration::days(365 * 11); // 11 years ago
        let record = create_test_compliance_record(
            "AUDIT_TRAIL",
            created_at,
            None,
        );
        assert!(!record.should_be_retained());
    }

    #[test]
    fn test_compliance_record_type_display() {
        assert_eq!(ComplianceRecordType::KycVerification.to_string(), "KYC_VERIFICATION");
        assert_eq!(ComplianceRecordType::AmlScreening.to_string(), "AML_SCREENING");
        assert_eq!(ComplianceRecordType::AccreditedInvestor.to_string(), "ACCREDITED_INVESTOR");
        assert_eq!(ComplianceRecordType::SanctionsCheck.to_string(), "SANCTIONS_CHECK");
        assert_eq!(ComplianceRecordType::TransactionReport.to_string(), "TRANSACTION_REPORT");
        assert_eq!(ComplianceRecordType::AuditTrail.to_string(), "AUDIT_TRAIL");
    }
}
