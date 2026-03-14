use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Investment limit record for a user under a specific exemption type
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct InvestmentLimit {
    pub id: Uuid,
    pub user_id: Uuid,
    pub exemption_type: String,
    pub annual_income: Option<Decimal>,
    pub net_worth: Option<Decimal>,
    pub calculated_limit: Decimal,
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Investment tracking record for limit enforcement
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct InvestmentLimitTracking {
    pub id: Uuid,
    pub user_id: Uuid,
    pub asset_id: Uuid,
    pub exemption_id: Uuid,
    pub investment_amount: Decimal,
    pub cumulative_amount: Decimal,
    pub limit_at_time: Decimal,
    pub within_limit: bool,
    pub investment_date: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

/// Investment record for history queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvestmentRecord {
    pub id: Uuid,
    pub asset_id: Uuid,
    pub exemption_id: Uuid,
    pub investment_amount: Decimal,
    pub cumulative_amount: Decimal,
    pub limit_at_time: Decimal,
    pub within_limit: bool,
    pub investment_date: DateTime<Utc>,
}

impl From<InvestmentLimitTracking> for InvestmentRecord {
    fn from(tracking: InvestmentLimitTracking) -> Self {
        Self {
            id: tracking.id,
            asset_id: tracking.asset_id,
            exemption_id: tracking.exemption_id,
            investment_amount: tracking.investment_amount,
            cumulative_amount: tracking.cumulative_amount,
            limit_at_time: tracking.limit_at_time,
            within_limit: tracking.within_limit,
            investment_date: tracking.investment_date,
        }
    }
}

/// Result of investment eligibility check
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EligibilityResult {
    pub eligible: bool,
    pub reason: Option<String>,
    pub current_limit: Decimal,
    pub invested_amount: Decimal,
    pub remaining_capacity: Decimal,
}

/// Request to check investment eligibility
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckEligibilityRequest {
    pub user_id: Uuid,
    pub asset_id: Uuid,
    pub amount: Decimal,
}

/// Request to record an investment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordInvestmentRequest {
    pub user_id: Uuid,
    pub asset_id: Uuid,
    pub exemption_id: Uuid,
    pub amount: Decimal,
}

/// Request to calculate investment limit
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalculateLimitRequest {
    pub user_id: Uuid,
    pub exemption_type: String,
    pub annual_income: Option<Decimal>,
    pub net_worth: Option<Decimal>,
}

/// Response with calculated limit
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalculateLimitResponse {
    pub limit_id: Uuid,
    pub user_id: Uuid,
    pub exemption_type: String,
    pub calculated_limit: Decimal,
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
}

/// Request to get remaining capacity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemainingCapacityRequest {
    pub user_id: Uuid,
    pub exemption_type: String,
}

/// Response with remaining capacity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemainingCapacityResponse {
    pub user_id: Uuid,
    pub exemption_type: String,
    pub current_limit: Decimal,
    pub invested_amount: Decimal,
    pub remaining_capacity: Decimal,
}
