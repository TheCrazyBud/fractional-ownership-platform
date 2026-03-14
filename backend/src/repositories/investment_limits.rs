use crate::error::AppError;
use crate::models::investment_limits::{InvestmentLimit, InvestmentLimitTracking};
use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use sqlx::PgPool;
use tracing::{error, info};
use uuid::Uuid;

pub struct InvestmentLimitsRepository {
    pool: PgPool,
}

impl InvestmentLimitsRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Create or update investment limit for a user
    pub async fn upsert_limit(
        &self,
        user_id: Uuid,
        exemption_type: &str,
        annual_income: Option<Decimal>,
        net_worth: Option<Decimal>,
        calculated_limit: Decimal,
        period_start: NaiveDate,
        period_end: NaiveDate,
    ) -> Result<InvestmentLimit, AppError> {
        let result = sqlx::query_as::<_, InvestmentLimit>(
            r#"
            INSERT INTO investment_limits (
                user_id, exemption_type, annual_income, net_worth, 
                calculated_limit, period_start, period_end, updated_at
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, NOW())
            ON CONFLICT (user_id, exemption_type, period_start)
            DO UPDATE SET
                annual_income = EXCLUDED.annual_income,
                net_worth = EXCLUDED.net_worth,
                calculated_limit = EXCLUDED.calculated_limit,
                period_end = EXCLUDED.period_end,
                updated_at = NOW()
            RETURNING *
            "#,
        )
        .bind(user_id)
        .bind(exemption_type)
        .bind(annual_income)
        .bind(net_worth)
        .bind(calculated_limit)
        .bind(period_start)
        .bind(period_end)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| {
            error!("Failed to upsert investment limit: {}", e);
            AppError::DatabaseError(e.to_string())
        })?;

        info!(
            "Upserted investment limit for user {} with exemption type {}",
            user_id, exemption_type
        );

        Ok(result)
    }

    /// Get active investment limit for user and exemption type
    pub async fn get_active_limit(
        &self,
        user_id: Uuid,
        exemption_type: &str,
    ) -> Result<Option<InvestmentLimit>, AppError> {
        let today = chrono::Utc::now().date_naive();

        let result = sqlx::query_as::<_, InvestmentLimit>(
            r#"
            SELECT * FROM investment_limits
            WHERE user_id = $1 
              AND exemption_type = $2
              AND period_start <= $3
              AND period_end >= $3
            ORDER BY created_at DESC
            LIMIT 1
            "#,
        )
        .bind(user_id)
        .bind(exemption_type)
        .bind(today)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| {
            error!("Failed to get active investment limit: {}", e);
            AppError::DatabaseError(e.to_string())
        })?;

        Ok(result)
    }

    /// Record an investment for tracking
    pub async fn record_investment(
        &self,
        user_id: Uuid,
        asset_id: Uuid,
        exemption_id: Uuid,
        investment_amount: Decimal,
        cumulative_amount: Decimal,
        limit_at_time: Decimal,
        within_limit: bool,
        investment_date: DateTime<Utc>,
    ) -> Result<InvestmentLimitTracking, AppError> {
        let result = sqlx::query_as::<_, InvestmentLimitTracking>(
            r#"
            INSERT INTO investment_limit_tracking (
                user_id, asset_id, exemption_id, investment_amount,
                cumulative_amount, limit_at_time, within_limit, investment_date
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            RETURNING *
            "#,
        )
        .bind(user_id)
        .bind(asset_id)
        .bind(exemption_id)
        .bind(investment_amount)
        .bind(cumulative_amount)
        .bind(limit_at_time)
        .bind(within_limit)
        .bind(investment_date)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| {
            error!("Failed to record investment tracking: {}", e);
            AppError::DatabaseError(e.to_string())
        })?;

        info!(
            "Recorded investment tracking for user {} amount {}",
            user_id, investment_amount
        );

        Ok(result)
    }

    /// Get aggregate investment amount for user in a period
    pub async fn get_aggregate_investments(
        &self,
        user_id: Uuid,
        exemption_type: &str,
        period_start: DateTime<Utc>,
        period_end: DateTime<Utc>,
    ) -> Result<Decimal, AppError> {
        // Get exemption IDs for this exemption type
        let exemption_ids: Vec<Uuid> = sqlx::query_scalar(
            r#"
            SELECT id FROM securities_exemptions
            WHERE exemption_type = $1
            "#,
        )
        .bind(exemption_type)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| {
            error!("Failed to get exemption IDs: {}", e);
            AppError::DatabaseError(e.to_string())
        })?;

        if exemption_ids.is_empty() {
            return Ok(Decimal::ZERO);
        }

        let result: Option<Decimal> = sqlx::query_scalar(
            r#"
            SELECT COALESCE(SUM(investment_amount), 0)
            FROM investment_limit_tracking
            WHERE user_id = $1
              AND exemption_id = ANY($2)
              AND investment_date >= $3
              AND investment_date <= $4
            "#,
        )
        .bind(user_id)
        .bind(&exemption_ids)
        .bind(period_start)
        .bind(period_end)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| {
            error!("Failed to get aggregate investments: {}", e);
            AppError::DatabaseError(e.to_string())
        })?;

        Ok(result.unwrap_or(Decimal::ZERO))
    }

    /// Get investment history for user in a period
    pub async fn get_investment_history(
        &self,
        user_id: Uuid,
        period_start: DateTime<Utc>,
        period_end: DateTime<Utc>,
    ) -> Result<Vec<InvestmentLimitTracking>, AppError> {
        let result = sqlx::query_as::<_, InvestmentLimitTracking>(
            r#"
            SELECT * FROM investment_limit_tracking
            WHERE user_id = $1
              AND investment_date >= $2
              AND investment_date <= $3
            ORDER BY investment_date DESC
            "#,
        )
        .bind(user_id)
        .bind(period_start)
        .bind(period_end)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| {
            error!("Failed to get investment history: {}", e);
            AppError::DatabaseError(e.to_string())
        })?;

        Ok(result)
    }

    /// Get all limits for a user
    pub async fn get_user_limits(
        &self,
        user_id: Uuid,
    ) -> Result<Vec<InvestmentLimit>, AppError> {
        let result = sqlx::query_as::<_, InvestmentLimit>(
            r#"
            SELECT * FROM investment_limits
            WHERE user_id = $1
            ORDER BY created_at DESC
            "#,
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| {
            error!("Failed to get user limits: {}", e);
            AppError::DatabaseError(e.to_string())
        })?;

        Ok(result)
    }
}
