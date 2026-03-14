use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Ownership record tracking co-owner stakes in an asset
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct OwnershipRecord {
    pub id: Uuid,
    pub asset_id: Uuid,
    pub owner_address: String,
    pub fraction_count: i32,
    pub ownership_percentage: Decimal,
    pub acquired_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Request to create or update ownership record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateOwnershipRequest {
    pub asset_id: Uuid,
    pub owner_address: String,
    pub fraction_count: i32,
    pub ownership_percentage: Decimal,
}

/// Portfolio asset information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortfolioAsset {
    pub asset_id: Uuid,
    pub asset_title: String,
    pub fraction_count: i32,
    pub ownership_percentage: Decimal,
    pub current_value_usd: Decimal,
    pub purchase_price_usd: Decimal,
    pub revenue_received: Decimal,
    pub fees_paid: Decimal,
    // Performance metrics (Requirements 16.3, 16.4)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub roi_percentage: Option<Decimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub yield_percentage: Option<Decimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub appreciation_percentage: Option<Decimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_return_usd: Option<Decimal>,
}

/// User portfolio summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Portfolio {
    pub user_id: Uuid,
    pub total_value_usd: Decimal,
    pub assets: Vec<PortfolioAsset>,
    pub total_revenue: Decimal,
    pub total_fees_paid: Decimal,
}

impl OwnershipRecord {
    /// Check if ownership record is valid
    pub fn is_valid(&self) -> bool {
        self.fraction_count > 0 && self.ownership_percentage > Decimal::ZERO
    }

    /// Calculate voting power (same as ownership percentage)
    pub fn voting_power(&self) -> Decimal {
        self.ownership_percentage
    }
}

impl PortfolioAsset {
    /// Calculate ROI (Return on Investment) percentage
    /// 
    /// Formula: ROI = ((current_value + revenue - fees) - purchase_price) / purchase_price × 100%
    /// 
    /// Returns None if purchase_price is zero (to avoid division by zero)
    /// 
    /// **Validates: Requirements 16.4**
    pub fn calculate_roi(&self) -> Option<Decimal> {
        if self.purchase_price_usd == Decimal::ZERO {
            return None;
        }

        let total_value = self.current_value_usd + self.revenue_received - self.fees_paid;
        let gain = total_value - self.purchase_price_usd;
        let roi = (gain / self.purchase_price_usd) * Decimal::from(100);
        
        Some(roi)
    }

    /// Calculate yield percentage (income return)
    /// 
    /// Formula: Yield = (revenue - fees) / purchase_price × 100%
    /// 
    /// Returns None if purchase_price is zero
    /// 
    /// **Validates: Requirements 16.4**
    pub fn calculate_yield(&self) -> Option<Decimal> {
        if self.purchase_price_usd == Decimal::ZERO {
            return None;
        }

        let net_income = self.revenue_received - self.fees_paid;
        let yield_pct = (net_income / self.purchase_price_usd) * Decimal::from(100);
        
        Some(yield_pct)
    }

    /// Calculate appreciation percentage (capital gain)
    /// 
    /// Formula: Appreciation = (current_value - purchase_price) / purchase_price × 100%
    /// 
    /// Returns None if purchase_price is zero
    /// 
    /// **Validates: Requirements 16.4**
    pub fn calculate_appreciation(&self) -> Option<Decimal> {
        if self.purchase_price_usd == Decimal::ZERO {
            return None;
        }

        let capital_gain = self.current_value_usd - self.purchase_price_usd;
        let appreciation = (capital_gain / self.purchase_price_usd) * Decimal::from(100);
        
        Some(appreciation)
    }

    /// Calculate total return in USD
    /// 
    /// Formula: Total Return = (current_value + revenue - fees) - purchase_price
    /// 
    /// **Validates: Requirements 16.4**
    pub fn calculate_total_return(&self) -> Decimal {
        let total_value = self.current_value_usd + self.revenue_received - self.fees_paid;
        total_value - self.purchase_price_usd
    }

    /// Create a new PortfolioAsset with calculated performance metrics
    /// 
    /// This method calculates all performance metrics and returns a new instance
    /// with the metrics populated.
    /// 
    /// **Validates: Requirements 16.3, 16.4**
    pub fn with_performance_metrics(mut self) -> Self {
        self.roi_percentage = self.calculate_roi();
        self.yield_percentage = self.calculate_yield();
        self.appreciation_percentage = self.calculate_appreciation();
        self.total_return_usd = Some(self.calculate_total_return());
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn create_test_ownership_record(fraction_count: i32, ownership_percentage: Decimal) -> OwnershipRecord {
        OwnershipRecord {
            id: Uuid::new_v4(),
            asset_id: Uuid::new_v4(),
            owner_address: "0x1234567890abcdef".to_string(),
            fraction_count,
            ownership_percentage,
            acquired_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    #[test]
    fn test_is_valid_with_positive_values() {
        let record = create_test_ownership_record(10, dec!(25.5));
        assert!(record.is_valid());
    }

    #[test]
    fn test_is_valid_with_zero_fractions() {
        let record = create_test_ownership_record(0, dec!(25.5));
        assert!(!record.is_valid());
    }

    #[test]
    fn test_is_valid_with_negative_fractions() {
        let record = create_test_ownership_record(-5, dec!(25.5));
        assert!(!record.is_valid());
    }

    #[test]
    fn test_is_valid_with_zero_percentage() {
        let record = create_test_ownership_record(10, Decimal::ZERO);
        assert!(!record.is_valid());
    }

    #[test]
    fn test_voting_power_equals_ownership_percentage() {
        let percentage = dec!(33.33);
        let record = create_test_ownership_record(10, percentage);
        assert_eq!(record.voting_power(), percentage);
    }

    #[test]
    fn test_voting_power_with_full_ownership() {
        let record = create_test_ownership_record(100, dec!(100.0));
        assert_eq!(record.voting_power(), dec!(100.0));
    }
}
