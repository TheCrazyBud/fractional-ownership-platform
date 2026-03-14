use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Securities exemption record for an asset
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct SecuritiesExemption {
    pub id: Uuid,
    pub asset_id: Uuid,
    pub exemption_type: String,
    pub filing_date: Option<DateTime<Utc>>,
    pub form_d_number: Option<String>,
    pub max_offering_amount: Decimal,
    pub current_offering_amount: Decimal,
    pub state_registrations: Option<serde_json::Value>,
    pub accredited_only: bool,
    pub status: String,
    pub filing_data: Option<serde_json::Value>,
    pub exemption_rules: Option<serde_json::Value>,
    pub state_filing_status: Option<serde_json::Value>,
    pub edgar_filing_id: Option<String>,
    pub filing_confirmation: Option<serde_json::Value>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Type of securities exemption
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ExemptionType {
    RegATier1,   // Up to $20M in 12 months
    RegATier2,   // Up to $75M in 12 months
    RegD506B,    // Unlimited, up to 35 non-accredited
    RegD506C,    // Unlimited, accredited only
    RegCF,       // Up to $5M in 12 months
}

impl ExemptionType {
    /// Get maximum offering amount for exemption type
    pub fn max_offering_amount(&self) -> Decimal {
        match self {
            ExemptionType::RegATier1 => Decimal::from(20_000_000),
            ExemptionType::RegATier2 => Decimal::from(75_000_000),
            ExemptionType::RegD506B => Decimal::MAX, // Unlimited
            ExemptionType::RegD506C => Decimal::MAX, // Unlimited
            ExemptionType::RegCF => Decimal::from(5_000_000),
        }
    }

    /// Get string representation
    pub fn as_str(&self) -> &str {
        match self {
            ExemptionType::RegATier1 => "REG_A_TIER_1",
            ExemptionType::RegATier2 => "REG_A_TIER_2",
            ExemptionType::RegD506B => "REG_D_506B",
            ExemptionType::RegD506C => "REG_D_506C",
            ExemptionType::RegCF => "REG_CF",
        }
    }

    /// Check if exemption requires accredited investors only
    pub fn requires_accredited_only(&self) -> bool {
        matches!(self, ExemptionType::RegD506C)
    }

    /// Check if exemption allows non-accredited investors
    pub fn allows_non_accredited(&self) -> bool {
        !self.requires_accredited_only()
    }

    /// Get non-accredited investor limit
    pub fn non_accredited_limit(&self) -> Option<u32> {
        match self {
            ExemptionType::RegD506B => Some(35),
            ExemptionType::RegD506C => Some(0),
            _ => None, // No specific limit for Reg A and Reg CF
        }
    }
}

impl std::fmt::Display for ExemptionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ExemptionType::RegATier1 => write!(f, "REG_A_TIER_1"),
            ExemptionType::RegATier2 => write!(f, "REG_A_TIER_2"),
            ExemptionType::RegD506B => write!(f, "REG_D_506B"),
            ExemptionType::RegD506C => write!(f, "REG_D_506C"),
            ExemptionType::RegCF => write!(f, "REG_CF"),
        }
    }
}

/// Exemption status
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ExemptionStatus {
    Draft,
    Filed,
    Active,
    Closed,
    Suspended,
}

impl std::fmt::Display for ExemptionStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ExemptionStatus::Draft => write!(f, "DRAFT"),
            ExemptionStatus::Filed => write!(f, "FILED"),
            ExemptionStatus::Active => write!(f, "ACTIVE"),
            ExemptionStatus::Closed => write!(f, "CLOSED"),
            ExemptionStatus::Suspended => write!(f, "SUSPENDED"),
        }
    }
}

/// Request to create securities exemption
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateExemptionRequest {
    pub asset_id: Uuid,
    pub exemption_type: ExemptionType,
    pub max_offering_amount: Decimal,
    pub state_registrations: Vec<String>, // State codes
}

/// Form D filing data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FormDFilingData {
    pub issuer_name: String,
    pub issuer_address: String,
    pub issuer_phone: String,
    pub issuer_jurisdiction: String,
    pub issuer_ein: String,
    pub offering_type: String,
    pub total_offering_amount: Decimal,
    pub total_amount_sold: Decimal,
    pub total_remaining: Decimal,
    pub industry_group: String,
    pub revenue_range: Option<String>,
    pub federal_exemptions: Vec<String>,
    pub state_exemptions: Vec<String>,
}

/// Response from exemption creation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExemptionResponse {
    pub exemption_id: Uuid,
    pub asset_id: Uuid,
    pub exemption_type: String,
    pub status: String,
    pub max_offering_amount: Decimal,
    pub current_offering_amount: Decimal,
}

/// State registration requirement
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StateRegistration {
    pub state_code: String,
    pub registration_type: String, // 'NOTICE_FILING', 'REGISTRATION', 'EXEMPTION'
    pub filing_fee: Option<Decimal>,
    pub required_documents: Vec<String>,
    pub deadline: Option<DateTime<Utc>>,
    pub status: String, // 'REQUIRED', 'FILED', 'APPROVED', 'EXPIRED'
}

/// Offering amount record
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct OfferingAmount {
    pub id: Uuid,
    pub exemption_id: Uuid,
    pub investor_id: Uuid,
    pub amount: Decimal,
    pub transaction_date: DateTime<Utc>,
    pub transaction_id: Option<Uuid>,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl SecuritiesExemption {
    /// Check if offering has reached maximum amount
    pub fn is_offering_full(&self) -> bool {
        self.current_offering_amount >= self.max_offering_amount
    }

    /// Get remaining offering amount
    pub fn remaining_offering_amount(&self) -> Decimal {
        self.max_offering_amount - self.current_offering_amount
    }

    /// Check if exemption is active
    pub fn is_active(&self) -> bool {
        self.status == "ACTIVE"
    }

    /// Check if can accept investment amount
    pub fn can_accept_investment(&self, amount: Decimal) -> bool {
        self.is_active() && (self.current_offering_amount + amount) <= self.max_offering_amount
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn test_exemption_type_max_amounts() {
        assert_eq!(ExemptionType::RegATier1.max_offering_amount(), dec!(20000000));
        assert_eq!(ExemptionType::RegATier2.max_offering_amount(), dec!(75000000));
        assert_eq!(ExemptionType::RegCF.max_offering_amount(), dec!(5000000));
    }

    #[test]
    fn test_exemption_type_accredited_requirements() {
        assert!(!ExemptionType::RegATier1.requires_accredited_only());
        assert!(!ExemptionType::RegATier2.requires_accredited_only());
        assert!(!ExemptionType::RegD506B.requires_accredited_only());
        assert!(ExemptionType::RegD506C.requires_accredited_only());
        assert!(!ExemptionType::RegCF.requires_accredited_only());
    }

    #[test]
    fn test_exemption_type_non_accredited_limits() {
        assert_eq!(ExemptionType::RegD506B.non_accredited_limit(), Some(35));
        assert_eq!(ExemptionType::RegD506C.non_accredited_limit(), Some(0));
        assert_eq!(ExemptionType::RegATier1.non_accredited_limit(), None);
    }

    #[test]
    fn test_exemption_type_display() {
        assert_eq!(ExemptionType::RegATier1.to_string(), "REG_A_TIER_1");
        assert_eq!(ExemptionType::RegATier2.to_string(), "REG_A_TIER_2");
        assert_eq!(ExemptionType::RegD506B.to_string(), "REG_D_506B");
        assert_eq!(ExemptionType::RegD506C.to_string(), "REG_D_506C");
        assert_eq!(ExemptionType::RegCF.to_string(), "REG_CF");
    }
}
