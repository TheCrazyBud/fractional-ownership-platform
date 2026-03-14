use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// SPV (Special Purpose Vehicle) entity for holding real-world asset ownership
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Spv {
    pub id: Uuid,
    pub asset_id: Uuid,
    pub entity_name: String,
    pub entity_type: SpvEntityType,
    pub jurisdiction: String,
    pub registration_number: Option<String>,
    pub legal_address: Option<String>,
    pub legal_name: Option<String>,
    pub tax_id: Option<String>,
    pub registered_address: Option<String>,
    pub formation_date: Option<DateTime<Utc>>,
    pub status: SpvStatus,
    pub provider_id: Option<String>,
    pub provider_reference: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Type of SPV entity
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "VARCHAR", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SpvEntityType {
    Llc,
    Corporation,
    Trust,
    Partnership,
    Other,
}

impl std::fmt::Display for SpvEntityType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SpvEntityType::Llc => write!(f, "LLC"),
            SpvEntityType::Corporation => write!(f, "CORPORATION"),
            SpvEntityType::Trust => write!(f, "TRUST"),
            SpvEntityType::Partnership => write!(f, "PARTNERSHIP"),
            SpvEntityType::Other => write!(f, "OTHER"),
        }
    }
}

/// Status of SPV entity
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "VARCHAR", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SpvStatus {
    Pending,
    InFormation,
    Active,
    Suspended,
    Dissolved,
}

impl std::fmt::Display for SpvStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SpvStatus::Pending => write!(f, "PENDING"),
            SpvStatus::InFormation => write!(f, "IN_FORMATION"),
            SpvStatus::Active => write!(f, "ACTIVE"),
            SpvStatus::Suspended => write!(f, "SUSPENDED"),
            SpvStatus::Dissolved => write!(f, "DISSOLVED"),
        }
    }
}

/// Request to create a new SPV entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateSpvRequest {
    pub asset_id: Uuid,
    pub entity_name: String,
    pub entity_type: SpvEntityType,
    pub jurisdiction: String,
    pub legal_address: Option<String>,
}

/// Request to update an SPV entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateSpvRequest {
    pub entity_name: Option<String>,
    pub registration_number: Option<String>,
    pub legal_address: Option<String>,
    pub formation_date: Option<DateTime<Utc>>,
    pub status: Option<SpvStatus>,
    pub provider_reference: Option<String>,
}

/// Response from legal service provider for SPV creation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpvProviderResponse {
    pub provider_id: String,
    pub provider_reference: String,
    pub status: String,
    pub estimated_completion_date: Option<DateTime<Utc>>,
    pub registration_number: Option<String>,
}

impl Spv {
    /// Check if SPV is active
    pub fn is_active(&self) -> bool {
        matches!(self.status, SpvStatus::Active)
    }

    /// Check if SPV is pending or in formation
    pub fn is_pending(&self) -> bool {
        matches!(self.status, SpvStatus::Pending | SpvStatus::InFormation)
    }

    /// Check if SPV is dissolved
    pub fn is_dissolved(&self) -> bool {
        matches!(self.status, SpvStatus::Dissolved)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_spv(status: SpvStatus) -> Spv {
        Spv {
            id: Uuid::new_v4(),
            asset_id: Uuid::new_v4(),
            entity_name: "Test SPV LLC".to_string(),
            entity_type: SpvEntityType::Llc,
            jurisdiction: "Delaware".to_string(),
            registration_number: Some("12345678".to_string()),
            legal_address: Some("123 Main St, Wilmington, DE 19801".to_string()),
            formation_date: Some(Utc::now()),
            status,
            provider_id: Some("provider-123".to_string()),
            provider_reference: Some("ref-456".to_string()),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    #[test]
    fn test_is_active_when_active() {
        let spv = create_test_spv(SpvStatus::Active);
        assert!(spv.is_active());
    }

    #[test]
    fn test_is_active_when_pending() {
        let spv = create_test_spv(SpvStatus::Pending);
        assert!(!spv.is_active());
    }

    #[test]
    fn test_is_pending_when_pending() {
        let spv = create_test_spv(SpvStatus::Pending);
        assert!(spv.is_pending());
    }

    #[test]
    fn test_is_pending_when_in_formation() {
        let spv = create_test_spv(SpvStatus::InFormation);
        assert!(spv.is_pending());
    }

    #[test]
    fn test_is_pending_when_active() {
        let spv = create_test_spv(SpvStatus::Active);
        assert!(!spv.is_pending());
    }

    #[test]
    fn test_is_dissolved_when_dissolved() {
        let spv = create_test_spv(SpvStatus::Dissolved);
        assert!(spv.is_dissolved());
    }

    #[test]
    fn test_is_dissolved_when_active() {
        let spv = create_test_spv(SpvStatus::Active);
        assert!(!spv.is_dissolved());
    }

    #[test]
    fn test_entity_type_display() {
        assert_eq!(SpvEntityType::Llc.to_string(), "LLC");
        assert_eq!(SpvEntityType::Corporation.to_string(), "CORPORATION");
        assert_eq!(SpvEntityType::Trust.to_string(), "TRUST");
        assert_eq!(SpvEntityType::Partnership.to_string(), "PARTNERSHIP");
        assert_eq!(SpvEntityType::Other.to_string(), "OTHER");
    }

    #[test]
    fn test_status_display() {
        assert_eq!(SpvStatus::Pending.to_string(), "PENDING");
        assert_eq!(SpvStatus::InFormation.to_string(), "IN_FORMATION");
        assert_eq!(SpvStatus::Active.to_string(), "ACTIVE");
        assert_eq!(SpvStatus::Suspended.to_string(), "SUSPENDED");
        assert_eq!(SpvStatus::Dissolved.to_string(), "DISSOLVED");
    }
}
