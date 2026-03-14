use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Revenue distribution record for an asset
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct RevenueDistribution {
    pub id: Uuid,
    pub asset_id: Uuid,
    pub distribution_period: String,
    pub total_revenue: Decimal,
    pub total_fees: Decimal,
    pub distributable_amount: Decimal,
    pub distribution_token: String,
    pub status: DistributionStatus,
    pub distributed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

/// Status of revenue distribution
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "VARCHAR", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DistributionStatus {
    Pending,
    Processing,
    Completed,
    Failed,
}

impl std::fmt::Display for DistributionStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DistributionStatus::Pending => write!(f, "PENDING"),
            DistributionStatus::Processing => write!(f, "PROCESSING"),
            DistributionStatus::Completed => write!(f, "COMPLETED"),
            DistributionStatus::Failed => write!(f, "FAILED"),
        }
    }
}

/// Request to create a revenue distribution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateRevenueDistributionRequest {
    pub asset_id: Uuid,
    pub distribution_period: String,
    pub total_revenue: Decimal,
    pub total_fees: Decimal,
    pub distribution_token: String,
}

/// Individual co-owner distribution amount (database record)
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct CoOwnerDistribution {
    pub id: Uuid,
    pub distribution_id: Uuid,
    pub owner_address: String,
    pub ownership_percentage: Decimal,
    pub distribution_amount: Decimal,
    pub status: CoOwnerDistributionStatus,
    pub transferred_at: Option<DateTime<Utc>>,
    pub tx_hash: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Status of individual co-owner distribution
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "VARCHAR", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CoOwnerDistributionStatus {
    Pending,
    Processing,
    Completed,
    Failed,
}

impl std::fmt::Display for CoOwnerDistributionStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CoOwnerDistributionStatus::Pending => write!(f, "PENDING"),
            CoOwnerDistributionStatus::Processing => write!(f, "PROCESSING"),
            CoOwnerDistributionStatus::Completed => write!(f, "COMPLETED"),
            CoOwnerDistributionStatus::Failed => write!(f, "FAILED"),
        }
    }
}

/// Calculated distribution for a co-owner (before saving to database)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalculatedDistribution {
    pub owner_address: String,
    pub ownership_percentage: Decimal,
    pub distribution_amount: Decimal,
}

impl RevenueDistribution {
    /// Calculate distributable amount
    pub fn calculate_distributable_amount(&self) -> Decimal {
        self.total_revenue - self.total_fees
    }

    /// Check if distribution is complete
    pub fn is_completed(&self) -> bool {
        matches!(self.status, DistributionStatus::Completed)
    }

    /// Check if revenue is sufficient to cover fees
    pub fn is_revenue_sufficient(&self) -> bool {
        self.total_revenue >= self.total_fees
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn create_test_revenue_distribution(
        total_revenue: Decimal,
        total_fees: Decimal,
        status: DistributionStatus,
    ) -> RevenueDistribution {
        RevenueDistribution {
            id: Uuid::new_v4(),
            asset_id: Uuid::new_v4(),
            distribution_period: "2024-Q1".to_string(),
            total_revenue,
            total_fees,
            distributable_amount: total_revenue - total_fees,
            distribution_token: "USDC".to_string(),
            status,
            distributed_at: None,
            created_at: Utc::now(),
        }
    }

    #[test]
    fn test_calculate_distributable_amount() {
        let distribution = create_test_revenue_distribution(
            dec!(10000.00),
            dec!(1000.00),
            DistributionStatus::Pending,
        );
        assert_eq!(distribution.calculate_distributable_amount(), dec!(9000.00));
    }

    #[test]
    fn test_calculate_distributable_amount_with_zero_fees() {
        let distribution = create_test_revenue_distribution(
            dec!(10000.00),
            Decimal::ZERO,
            DistributionStatus::Pending,
        );
        assert_eq!(distribution.calculate_distributable_amount(), dec!(10000.00));
    }

    #[test]
    fn test_is_completed_when_completed() {
        let distribution = create_test_revenue_distribution(
            dec!(10000.00),
            dec!(1000.00),
            DistributionStatus::Completed,
        );
        assert!(distribution.is_completed());
    }

    #[test]
    fn test_is_completed_when_pending() {
        let distribution = create_test_revenue_distribution(
            dec!(10000.00),
            dec!(1000.00),
            DistributionStatus::Pending,
        );
        assert!(!distribution.is_completed());
    }

    #[test]
    fn test_is_revenue_sufficient_when_sufficient() {
        let distribution = create_test_revenue_distribution(
            dec!(10000.00),
            dec!(1000.00),
            DistributionStatus::Pending,
        );
        assert!(distribution.is_revenue_sufficient());
    }

    #[test]
    fn test_is_revenue_sufficient_when_insufficient() {
        let distribution = create_test_revenue_distribution(
            dec!(1000.00),
            dec!(2000.00),
            DistributionStatus::Pending,
        );
        assert!(!distribution.is_revenue_sufficient());
    }

    #[test]
    fn test_is_revenue_sufficient_when_equal() {
        let distribution = create_test_revenue_distribution(
            dec!(1000.00),
            dec!(1000.00),
            DistributionStatus::Pending,
        );
        assert!(distribution.is_revenue_sufficient());
    }

    #[test]
    fn test_distribution_status_display() {
        assert_eq!(DistributionStatus::Pending.to_string(), "PENDING");
        assert_eq!(DistributionStatus::Processing.to_string(), "PROCESSING");
        assert_eq!(DistributionStatus::Completed.to_string(), "COMPLETED");
        assert_eq!(DistributionStatus::Failed.to_string(), "FAILED");
    }
}
