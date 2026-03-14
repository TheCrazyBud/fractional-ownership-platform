use crate::error::AppError;
use crate::models::investment_limits::{
    EligibilityResult, InvestmentLimit, InvestmentRecord,
};
use crate::repositories::investment_limits::InvestmentLimitsRepository;
use crate::repositories::securities_exemption::SecuritiesExemptionRepository;
use crate::services::accredited_investor::AccreditedInvestorService;
use chrono::{DateTime, Datelike, Duration, Utc};
use rust_decimal::Decimal;
use std::str::FromStr;
use tracing::{error, info, warn};
use uuid::Uuid;

pub struct InvestmentLimitsService {
    repository: InvestmentLimitsRepository,
    exemption_repository: SecuritiesExemptionRepository,
    accredited_service: Option<AccreditedInvestorService>,
}

impl InvestmentLimitsService {
    pub fn new(
        repository: InvestmentLimitsRepository,
        exemption_repository: SecuritiesExemptionRepository,
    ) -> Self {
        Self {
            repository,
            exemption_repository,
            accredited_service: None,
        }
    }

    /// Create service with accredited investor integration
    pub fn with_accredited_service(
        repository: InvestmentLimitsRepository,
        exemption_repository: SecuritiesExemptionRepository,
        accredited_service: AccreditedInvestorService,
    ) -> Self {
        Self {
            repository,
            exemption_repository,
            accredited_service: Some(accredited_service),
        }
    }

    /// Calculate investment limit for user under specific exemption
    /// Requirements: 3.1, 3.2, 3.3
    pub async fn calculate_investment_limit(
        &self,
        user_id: Uuid,
        exemption_type: &str,
        annual_income: Option<Decimal>,
        net_worth: Option<Decimal>,
    ) -> Result<InvestmentLimit, AppError> {
        info!(
            "Calculating investment limit for user {} under exemption {}",
            user_id, exemption_type
        );

        // Check if user is accredited (if service is available)
        let is_accredited = if let Some(ref service) = self.accredited_service {
            service.is_user_accredited(user_id).await.unwrap_or(false)
        } else {
            false
        };

        // Calculate limit based on exemption type
        let calculated_limit = match exemption_type {
            "REG_A_TIER_2" => {
                self.calculate_reg_a_tier2_limit(is_accredited, annual_income, net_worth)?
            }
            "REG_CF" => self.calculate_reg_cf_limit(annual_income, net_worth)?,
            "REG_D_506B" | "REG_D_506C" => {
                // Reg D has no investment limits for accredited investors
                // For non-accredited in 506(b), there are disclosure requirements but no amount limits
                Decimal::MAX
            }
            "REG_A_TIER_1" => {
                // Reg A Tier 1 has no investment limits
                Decimal::MAX
            }
            _ => {
                return Err(AppError::ValidationError(format!(
                    "Unknown exemption type: {}",
                    exemption_type
                )));
            }
        };

        // Calculate 12-month period (rolling)
        let today = Utc::now().date_naive();
        let period_start = today;
        let period_end = today + chrono::Duration::days(365);

        // Store the calculated limit
        let limit = self
            .repository
            .upsert_limit(
                user_id,
                exemption_type,
                annual_income,
                net_worth,
                calculated_limit,
                period_start,
                period_end,
            )
            .await?;

        info!(
            "Calculated investment limit {} for user {} under exemption {}",
            calculated_limit, user_id, exemption_type
        );

        Ok(limit)
    }

    /// Calculate Reg A Tier 2 investment limit
    /// Requirement 3.1: Non-accredited investors limited to 10% of greater of annual income or net worth
    fn calculate_reg_a_tier2_limit(
        &self,
        is_accredited: bool,
        annual_income: Option<Decimal>,
        net_worth: Option<Decimal>,
    ) -> Result<Decimal, AppError> {
        if is_accredited {
            // No limit for accredited investors
            return Ok(Decimal::MAX);
        }

        // For non-accredited, require income or net worth
        let income = annual_income.ok_or_else(|| {
            AppError::ValidationError(
                "Annual income required for non-accredited investor under Reg A Tier 2".to_string(),
            )
        })?;

        let net_worth = net_worth.ok_or_else(|| {
            AppError::ValidationError(
                "Net worth required for non-accredited investor under Reg A Tier 2".to_string(),
            )
        })?;

        // 10% of greater of annual income or net worth
        let greater = income.max(net_worth);
        let ten_percent = Decimal::from_str("0.10").unwrap();
        let limit = greater * ten_percent;

        Ok(limit)
    }

    /// Calculate Reg CF investment limit
    /// Requirements 3.2, 3.3: Complex calculation based on $124K threshold
    fn calculate_reg_cf_limit(
        &self,
        annual_income: Option<Decimal>,
        net_worth: Option<Decimal>,
    ) -> Result<Decimal, AppError> {
        let income = annual_income.ok_or_else(|| {
            AppError::ValidationError(
                "Annual income required for Reg CF investment".to_string(),
            )
        })?;

        let net_worth = net_worth.ok_or_else(|| {
            AppError::ValidationError("Net worth required for Reg CF investment".to_string())
        })?;

        let threshold = Decimal::from(124_000);

        let limit = if income < threshold && net_worth < threshold {
            // Greater of $2,500 or 5% of lesser of income/net worth
            let lesser = income.min(net_worth);
            let five_percent = Decimal::from_str("0.05").unwrap();
            let five_percent_amount = lesser * five_percent;
            let min_amount = Decimal::from(2_500);
            five_percent_amount.max(min_amount)
        } else {
            // 10% of lesser of income or net worth
            let lesser = income.min(net_worth);
            let ten_percent = Decimal::from_str("0.10").unwrap();
            lesser * ten_percent
        };

        Ok(limit)
    }

    /// Check if investment is within limits
    /// Requirements: 3.5, 3.6
    pub async fn check_investment_eligibility(
        &self,
        user_id: Uuid,
        asset_id: Uuid,
        amount: Decimal,
    ) -> Result<EligibilityResult, AppError> {
        info!(
            "Checking investment eligibility for user {} asset {} amount {}",
            user_id, asset_id, amount
        );

        // Get asset's exemption
        let exemption = self
            .exemption_repository
            .get_by_asset_id(asset_id)
            .await?
            .ok_or_else(|| {
                AppError::NotFound(format!("No exemption found for asset {}", asset_id))
            })?;

        // Get or calculate current limit
        let limit = match self
            .repository
            .get_active_limit(user_id, &exemption.exemption_type)
            .await?
        {
            Some(limit) => limit,
            None => {
                // No limit exists, need to calculate it
                // For now, return error - in production, we'd prompt user for income/net worth
                return Ok(EligibilityResult {
                    eligible: false,
                    reason: Some(
                        "Investment limit not calculated. Please provide income and net worth information.".to_string()
                    ),
                    current_limit: Decimal::ZERO,
                    invested_amount: Decimal::ZERO,
                    remaining_capacity: Decimal::ZERO,
                });
            }
        };

        // Calculate 12-month rolling period
        let now = Utc::now();
        let period_start = now - Duration::days(365);
        let period_end = now;

        // Get aggregate investments in the period
        let invested_amount = self
            .repository
            .get_aggregate_investments(user_id, &exemption.exemption_type, period_start, period_end)
            .await?;

        // Calculate remaining capacity
        let remaining_capacity = if limit.calculated_limit == Decimal::MAX {
            Decimal::MAX
        } else {
            limit.calculated_limit - invested_amount
        };

        // Check if investment would exceed limit
        let eligible = if limit.calculated_limit == Decimal::MAX {
            true
        } else {
            invested_amount + amount <= limit.calculated_limit
        };

        let reason = if !eligible {
            Some(format!(
                "Investment of {} would exceed your limit of {}. You have already invested {} in the past 12 months, leaving {} remaining capacity.",
                amount, limit.calculated_limit, invested_amount, remaining_capacity
            ))
        } else {
            None
        };

        Ok(EligibilityResult {
            eligible,
            reason,
            current_limit: limit.calculated_limit,
            invested_amount,
            remaining_capacity,
        })
    }

    /// Get remaining investment capacity for user
    /// Requirement: 3.6
    pub async fn get_remaining_capacity(
        &self,
        user_id: Uuid,
        exemption_type: &str,
    ) -> Result<Decimal, AppError> {
        info!(
            "Getting remaining capacity for user {} under exemption {}",
            user_id, exemption_type
        );

        // Get active limit
        let limit = self
            .repository
            .get_active_limit(user_id, exemption_type)
            .await?
            .ok_or_else(|| {
                AppError::NotFound(format!(
                    "No active limit found for user {} under exemption {}",
                    user_id, exemption_type
                ))
            })?;

        // Calculate 12-month rolling period
        let now = Utc::now();
        let period_start = now - Duration::days(365);
        let period_end = now;

        // Get aggregate investments
        let invested_amount = self
            .repository
            .get_aggregate_investments(user_id, exemption_type, period_start, period_end)
            .await?;

        // Calculate remaining capacity
        let remaining = if limit.calculated_limit == Decimal::MAX {
            Decimal::MAX
        } else {
            limit.calculated_limit - invested_amount
        };

        Ok(remaining.max(Decimal::ZERO))
    }

    /// Record investment for limit tracking
    /// Requirement: 3.4
    pub async fn record_investment(
        &self,
        user_id: Uuid,
        asset_id: Uuid,
        exemption_id: Uuid,
        amount: Decimal,
    ) -> Result<(), AppError> {
        info!(
            "Recording investment for user {} asset {} amount {}",
            user_id, asset_id, amount
        );

        // Get exemption to determine type
        let exemption = self
            .exemption_repository
            .get_by_id(exemption_id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Exemption {} not found", exemption_id)))?;

        // Get active limit
        let limit = self
            .repository
            .get_active_limit(user_id, &exemption.exemption_type)
            .await?
            .ok_or_else(|| {
                AppError::NotFound(format!(
                    "No active limit found for user {} under exemption {}",
                    user_id, exemption.exemption_type
                ))
            })?;

        // Calculate 12-month rolling period
        let now = Utc::now();
        let period_start = now - Duration::days(365);
        let period_end = now;

        // Get current aggregate
        let current_aggregate = self
            .repository
            .get_aggregate_investments(user_id, &exemption.exemption_type, period_start, period_end)
            .await?;

        // Calculate new cumulative amount
        let cumulative_amount = current_aggregate + amount;

        // Check if within limit
        let within_limit = if limit.calculated_limit == Decimal::MAX {
            true
        } else {
            cumulative_amount <= limit.calculated_limit
        };

        // Record the investment
        self.repository
            .record_investment(
                user_id,
                asset_id,
                exemption_id,
                amount,
                cumulative_amount,
                limit.calculated_limit,
                within_limit,
                now,
            )
            .await?;

        if !within_limit {
            warn!(
                "Investment recorded but exceeds limit! User {} cumulative {} limit {}",
                user_id, cumulative_amount, limit.calculated_limit
            );
        }

        Ok(())
    }

    /// Get investment history for user in a period
    /// Requirement: 3.4
    pub async fn get_investment_history(
        &self,
        user_id: Uuid,
        period_start: DateTime<Utc>,
        period_end: DateTime<Utc>,
    ) -> Result<Vec<InvestmentRecord>, AppError> {
        info!(
            "Getting investment history for user {} from {} to {}",
            user_id, period_start, period_end
        );

        let tracking_records = self
            .repository
            .get_investment_history(user_id, period_start, period_end)
            .await?;

        let records = tracking_records
            .into_iter()
            .map(InvestmentRecord::from)
            .collect();

        Ok(records)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Helper to create a test service with dummy pool
    fn create_test_service() -> InvestmentLimitsService {
        // Use a valid postgres URL format (won't actually connect in these unit tests)
        let dummy_url = "postgres://localhost/test";
        InvestmentLimitsService::new(
            InvestmentLimitsRepository::new(sqlx::PgPool::connect_lazy(dummy_url).unwrap()),
            SecuritiesExemptionRepository::new(sqlx::PgPool::connect_lazy(dummy_url).unwrap()),
        )
    }

    #[test]
    fn test_calculate_reg_a_tier2_limit_accredited() {
        let service = create_test_service();

        // Accredited investors have no limit
        let limit = service
            .calculate_reg_a_tier2_limit(true, None, None)
            .unwrap();
        assert_eq!(limit, Decimal::MAX);
    }

    #[test]
    fn test_calculate_reg_a_tier2_limit_non_accredited() {
        let service = create_test_service();

        // Non-accredited: 10% of greater of income or net worth
        let income = Decimal::from(100_000);
        let net_worth = Decimal::from(150_000);

        let limit = service
            .calculate_reg_a_tier2_limit(false, Some(income), Some(net_worth))
            .unwrap();

        // Should be 10% of 150,000 = 15,000
        assert_eq!(limit, Decimal::from(15_000));
    }

    #[test]
    fn test_calculate_reg_cf_limit_low_income() {
        let service = create_test_service();

        // Both below $124K threshold
        let income = Decimal::from(50_000);
        let net_worth = Decimal::from(60_000);

        let limit = service
            .calculate_reg_cf_limit(Some(income), Some(net_worth))
            .unwrap();

        // Should be greater of $2,500 or 5% of lesser (50,000)
        // 5% of 50,000 = 2,500, so should be 2,500
        assert_eq!(limit, Decimal::from(2_500));
    }

    #[test]
    fn test_calculate_reg_cf_limit_high_income() {
        let service = create_test_service();

        // Both above $124K threshold
        let income = Decimal::from(200_000);
        let net_worth = Decimal::from(150_000);

        let limit = service
            .calculate_reg_cf_limit(Some(income), Some(net_worth))
            .unwrap();

        // Should be 10% of lesser (150,000) = 15,000
        assert_eq!(limit, Decimal::from(15_000));
    }

    #[test]
    fn test_calculate_reg_cf_limit_very_low_income() {
        let service = create_test_service();

        // Very low income - 5% would be less than $2,500
        let income = Decimal::from(30_000);
        let net_worth = Decimal::from(20_000);

        let limit = service
            .calculate_reg_cf_limit(Some(income), Some(net_worth))
            .unwrap();

        // 5% of 20,000 = 1,000, but minimum is $2,500
        assert_eq!(limit, Decimal::from(2_500));
    }
}
