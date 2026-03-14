use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Asset model representing a real-world or digital asset listed for co-ownership
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Asset {
    pub id: Uuid,
    pub asset_type: AssetType,
    pub title: String,
    pub description: Option<String>,
    pub valuation: Decimal,
    pub location_country: Option<String>,
    pub location_state: Option<String>,
    pub location_city: Option<String>,
    pub fraction_count: i32,
    pub available_fractions: i32,
    pub ownership_contract_address: Option<String>,
    pub ownership_chain: Option<String>,
    pub spv_entity_id: Option<String>,
    pub verification_status: VerificationStatus,
    pub listing_fee_amount: Option<Decimal>,
    pub listing_fee_paid: bool,
    pub listing_fee_paid_at: Option<DateTime<Utc>>,
    pub published: bool,
    pub published_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Type of asset being listed
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "VARCHAR", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AssetType {
    RealEstate,
    Vehicle,
    Machinery,
    Art,
    Business,
    Digital,
}

impl std::fmt::Display for AssetType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AssetType::RealEstate => write!(f, "REAL_ESTATE"),
            AssetType::Vehicle => write!(f, "VEHICLE"),
            AssetType::Machinery => write!(f, "MACHINERY"),
            AssetType::Art => write!(f, "ART"),
            AssetType::Business => write!(f, "BUSINESS"),
            AssetType::Digital => write!(f, "DIGITAL"),
        }
    }
}

/// Verification status of an asset
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "VARCHAR", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum VerificationStatus {
    Pending,
    InProgress,
    Verified,
    Rejected,
}

impl std::fmt::Display for VerificationStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            VerificationStatus::Pending => write!(f, "PENDING"),
            VerificationStatus::InProgress => write!(f, "IN_PROGRESS"),
            VerificationStatus::Verified => write!(f, "VERIFIED"),
            VerificationStatus::Rejected => write!(f, "REJECTED"),
        }
    }
}

/// Location information for an asset
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Location {
    pub country: Option<String>,
    pub state: Option<String>,
    pub city: Option<String>,
}

/// Request to create a new asset listing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateAssetRequest {
    pub asset_type: AssetType,
    pub title: String,
    pub description: String,
    pub valuation: Decimal,
    pub location: Location,
    pub fraction_count: i32,
}

/// Request to update an asset
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateAssetRequest {
    pub title: Option<String>,
    pub description: Option<String>,
    pub valuation: Option<Decimal>,
    pub verification_status: Option<VerificationStatus>,
    pub ownership_contract_address: Option<String>,
    pub ownership_chain: Option<String>,
    pub spv_entity_id: Option<String>,
}

/// Filters for searching assets
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetFilters {
    pub asset_type: Option<AssetType>,
    pub verification_status: Option<VerificationStatus>,
    pub min_valuation: Option<Decimal>,
    pub max_valuation: Option<Decimal>,
    pub location_country: Option<String>,
    pub location_state: Option<String>,
    pub location_city: Option<String>,
    pub has_available_fractions: Option<bool>,
    pub published_only: Option<bool>,
    pub search_query: Option<String>,
    pub sort_by: Option<AssetSortField>,
    pub sort_order: Option<SortOrder>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

/// Fields that can be used for sorting assets
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AssetSortField {
    CreatedAt,
    UpdatedAt,
    PublishedAt,
    Valuation,
    Title,
    AvailableFractions,
}

impl AssetSortField {
    pub fn as_sql_column(&self) -> &str {
        match self {
            AssetSortField::CreatedAt => "created_at",
            AssetSortField::UpdatedAt => "updated_at",
            AssetSortField::PublishedAt => "published_at",
            AssetSortField::Valuation => "valuation",
            AssetSortField::Title => "title",
            AssetSortField::AvailableFractions => "available_fractions",
        }
    }
}

/// Sort order for asset queries
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SortOrder {
    Asc,
    Desc,
}

impl SortOrder {
    pub fn as_sql(&self) -> &str {
        match self {
            SortOrder::Asc => "ASC",
            SortOrder::Desc => "DESC",
        }
    }
}

impl Default for AssetFilters {
    fn default() -> Self {
        Self {
            asset_type: None,
            verification_status: None,
            min_valuation: None,
            max_valuation: None,
            location_country: None,
            location_state: None,
            location_city: None,
            has_available_fractions: None,
            published_only: Some(true), // Default to showing only published assets
            search_query: None,
            sort_by: Some(AssetSortField::CreatedAt),
            sort_order: Some(SortOrder::Desc),
            limit: Some(20),
            offset: Some(0),
        }
    }
}

impl Asset {
    /// Check if asset has available fractions for purchase
    pub fn has_available_fractions(&self) -> bool {
        self.available_fractions > 0
    }

    /// Check if asset is verified
    pub fn is_verified(&self) -> bool {
        matches!(self.verification_status, VerificationStatus::Verified)
    }

    /// Calculate ownership percentage for a given fraction count
    pub fn calculate_ownership_percentage(&self, fractions: i32) -> Decimal {
        if self.fraction_count == 0 {
            Decimal::ZERO
        } else {
            Decimal::from(fractions) / Decimal::from(self.fraction_count) * Decimal::from(100)
        }
    }

    /// Check if fraction count is valid (doesn't exceed available)
    pub fn is_fraction_count_valid(&self, fractions: i32) -> bool {
        fractions > 0 && fractions <= self.available_fractions
    }

    /// Check if listing fee has been paid
    pub fn is_listing_fee_paid(&self) -> bool {
        self.listing_fee_paid
    }

    /// Check if asset is published to marketplace
    pub fn is_published(&self) -> bool {
        self.published
    }

    /// Check if asset is ready for publication (verified and fee paid)
    pub fn is_ready_for_publication(&self) -> bool {
        self.is_verified() && self.is_listing_fee_paid()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn create_test_asset(
        fraction_count: i32,
        available_fractions: i32,
        verification_status: VerificationStatus,
    ) -> Asset {
        Asset {
            id: Uuid::new_v4(),
            asset_type: AssetType::RealEstate,
            title: "Test Property".to_string(),
            description: Some("A test property".to_string()),
            valuation: dec!(1000000.00),
            location_country: Some("US".to_string()),
            location_state: Some("CA".to_string()),
            location_city: Some("San Francisco".to_string()),
            fraction_count,
            available_fractions,
            ownership_contract_address: None,
            ownership_chain: None,
            spv_entity_id: None,
            verification_status,
            listing_fee_amount: None,
            listing_fee_paid: false,
            listing_fee_paid_at: None,
            published: false,
            published_at: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    #[test]
    fn test_has_available_fractions_when_available() {
        let asset = create_test_asset(100, 50, VerificationStatus::Verified);
        assert!(asset.has_available_fractions());
    }

    #[test]
    fn test_has_available_fractions_when_none() {
        let asset = create_test_asset(100, 0, VerificationStatus::Verified);
        assert!(!asset.has_available_fractions());
    }

    #[test]
    fn test_is_verified_when_verified() {
        let asset = create_test_asset(100, 50, VerificationStatus::Verified);
        assert!(asset.is_verified());
    }

    #[test]
    fn test_is_verified_when_pending() {
        let asset = create_test_asset(100, 50, VerificationStatus::Pending);
        assert!(!asset.is_verified());
    }

    #[test]
    fn test_is_verified_when_rejected() {
        let asset = create_test_asset(100, 50, VerificationStatus::Rejected);
        assert!(!asset.is_verified());
    }

    #[test]
    fn test_calculate_ownership_percentage() {
        let asset = create_test_asset(100, 50, VerificationStatus::Verified);
        assert_eq!(asset.calculate_ownership_percentage(25), dec!(25.0));
    }

    #[test]
    fn test_calculate_ownership_percentage_full() {
        let asset = create_test_asset(100, 100, VerificationStatus::Verified);
        assert_eq!(asset.calculate_ownership_percentage(100), dec!(100.0));
    }

    #[test]
    fn test_calculate_ownership_percentage_with_zero_total() {
        let asset = create_test_asset(0, 0, VerificationStatus::Verified);
        assert_eq!(asset.calculate_ownership_percentage(10), Decimal::ZERO);
    }

    #[test]
    fn test_is_fraction_count_valid_when_valid() {
        let asset = create_test_asset(100, 50, VerificationStatus::Verified);
        assert!(asset.is_fraction_count_valid(25));
    }

    #[test]
    fn test_is_fraction_count_valid_when_exceeds_available() {
        let asset = create_test_asset(100, 50, VerificationStatus::Verified);
        assert!(!asset.is_fraction_count_valid(75));
    }

    #[test]
    fn test_is_fraction_count_valid_when_zero() {
        let asset = create_test_asset(100, 50, VerificationStatus::Verified);
        assert!(!asset.is_fraction_count_valid(0));
    }

    #[test]
    fn test_is_fraction_count_valid_when_negative() {
        let asset = create_test_asset(100, 50, VerificationStatus::Verified);
        assert!(!asset.is_fraction_count_valid(-10));
    }

    #[test]
    fn test_asset_type_display() {
        assert_eq!(AssetType::RealEstate.to_string(), "REAL_ESTATE");
        assert_eq!(AssetType::Vehicle.to_string(), "VEHICLE");
        assert_eq!(AssetType::Machinery.to_string(), "MACHINERY");
        assert_eq!(AssetType::Art.to_string(), "ART");
        assert_eq!(AssetType::Business.to_string(), "BUSINESS");
        assert_eq!(AssetType::Digital.to_string(), "DIGITAL");
    }

    #[test]
    fn test_verification_status_display() {
        assert_eq!(VerificationStatus::Pending.to_string(), "PENDING");
        assert_eq!(VerificationStatus::InProgress.to_string(), "IN_PROGRESS");
        assert_eq!(VerificationStatus::Verified.to_string(), "VERIFIED");
        assert_eq!(VerificationStatus::Rejected.to_string(), "REJECTED");
    }

    #[test]
    fn test_is_listing_fee_paid_when_paid() {
        let mut asset = create_test_asset(100, 50, VerificationStatus::Verified);
        asset.listing_fee_paid = true;
        assert!(asset.is_listing_fee_paid());
    }

    #[test]
    fn test_is_listing_fee_paid_when_not_paid() {
        let asset = create_test_asset(100, 50, VerificationStatus::Verified);
        assert!(!asset.is_listing_fee_paid());
    }

    #[test]
    fn test_is_published_when_published() {
        let mut asset = create_test_asset(100, 50, VerificationStatus::Verified);
        asset.published = true;
        assert!(asset.is_published());
    }

    #[test]
    fn test_is_published_when_not_published() {
        let asset = create_test_asset(100, 50, VerificationStatus::Verified);
        assert!(!asset.is_published());
    }

    #[test]
    fn test_is_ready_for_publication_when_ready() {
        let mut asset = create_test_asset(100, 50, VerificationStatus::Verified);
        asset.listing_fee_paid = true;
        assert!(asset.is_ready_for_publication());
    }

    #[test]
    fn test_is_ready_for_publication_when_not_verified() {
        let mut asset = create_test_asset(100, 50, VerificationStatus::Pending);
        asset.listing_fee_paid = true;
        assert!(!asset.is_ready_for_publication());
    }

    #[test]
    fn test_is_ready_for_publication_when_fee_not_paid() {
        let asset = create_test_asset(100, 50, VerificationStatus::Verified);
        assert!(!asset.is_ready_for_publication());
    }
}
