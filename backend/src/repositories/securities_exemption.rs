use crate::error::AppError;
use crate::models::securities_exemption::SecuritiesExemption;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use sqlx::PgPool;
use uuid::Uuid;

pub struct SecuritiesExemptionRepository {
    pool: PgPool,
}

impl SecuritiesExemptionRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Create a new securities exemption
    pub async fn create(
        &self,
        asset_id: Uuid,
        exemption_type: &str,
        max_offering_amount: Decimal,
        state_registrations: Option<serde_json::Value>,
        accredited_only: bool,
        exemption_rules: Option<serde_json::Value>,
    ) -> Result<SecuritiesExemption, AppError> {
        let exemption = sqlx::query_as::<_, SecuritiesExemption>(
            r#"
            INSERT INTO securities_exemptions 
            (asset_id, exemption_type, max_offering_amount, current_offering_amount, 
             state_registrations, accredited_only, status, exemption_rules)
            VALUES ($1, $2, $3, 0, $4, $5, 'DRAFT', $6)
            RETURNING *
            "#,
        )
        .bind(asset_id)
        .bind(exemption_type)
        .bind(max_offering_amount)
        .bind(state_registrations)
        .bind(accredited_only)
        .bind(exemption_rules)
        .fetch_one(&self.pool)
        .await?;

        Ok(exemption)
    }

    /// Get exemption by ID
    pub async fn get_by_id(&self, id: Uuid) -> Result<Option<SecuritiesExemption>, AppError> {
        let exemption = sqlx::query_as::<_, SecuritiesExemption>(
            "SELECT * FROM securities_exemptions WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(exemption)
    }

    /// Get exemption by ID (alias that returns error if not found)
    pub async fn get_exemption(&self, id: Uuid) -> Result<SecuritiesExemption, AppError> {
        self.get_by_id(id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Securities exemption with id {} not found", id)))
    }

    /// Get exemption by asset ID
    pub async fn get_by_asset_id(
        &self,
        asset_id: Uuid,
    ) -> Result<Option<SecuritiesExemption>, AppError> {
        let exemption = sqlx::query_as::<_, SecuritiesExemption>(
            "SELECT * FROM securities_exemptions WHERE asset_id = $1 ORDER BY created_at DESC LIMIT 1",
        )
        .bind(asset_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(exemption)
    }

    /// Update exemption status
    pub async fn update_status(
        &self,
        id: Uuid,
        status: &str,
    ) -> Result<SecuritiesExemption, AppError> {
        let exemption = sqlx::query_as::<_, SecuritiesExemption>(
            r#"
            UPDATE securities_exemptions 
            SET status = $2, updated_at = NOW()
            WHERE id = $1
            RETURNING *
            "#,
        )
        .bind(id)
        .bind(status)
        .fetch_one(&self.pool)
        .await?;

        Ok(exemption)
    }

    /// Update Form D filing information
    pub async fn update_form_d_filing(
        &self,
        id: Uuid,
        edgar_filing_id: &str,
        filing_confirmation: Option<serde_json::Value>,
    ) -> Result<SecuritiesExemption, AppError> {
        let exemption = sqlx::query_as::<_, SecuritiesExemption>(
            r#"
            UPDATE securities_exemptions 
            SET edgar_filing_id = $2, 
                filing_confirmation = $3,
                filing_date = NOW(),
                updated_at = NOW()
            WHERE id = $1
            RETURNING *
            "#,
        )
        .bind(id)
        .bind(edgar_filing_id)
        .bind(filing_confirmation)
        .fetch_one(&self.pool)
        .await?;

        Ok(exemption)
    }

    /// Update state filing status
    pub async fn update_state_filing_status(
        &self,
        id: Uuid,
        state_filing_status: serde_json::Value,
    ) -> Result<SecuritiesExemption, AppError> {
        let exemption = sqlx::query_as::<_, SecuritiesExemption>(
            r#"
            UPDATE securities_exemptions 
            SET state_filing_status = $2, updated_at = NOW()
            WHERE id = $1
            RETURNING *
            "#,
        )
        .bind(id)
        .bind(state_filing_status)
        .fetch_one(&self.pool)
        .await?;

        Ok(exemption)
    }

    /// Record an offering amount
    pub async fn record_offering_amount(
        &self,
        exemption_id: Uuid,
        investor_id: Uuid,
        amount: Decimal,
        transaction_date: DateTime<Utc>,
        transaction_id: Option<Uuid>,
    ) -> Result<Uuid, AppError> {
        let id: Uuid = sqlx::query_scalar(
            r#"
            INSERT INTO offering_amounts 
            (exemption_id, investor_id, amount, transaction_date, transaction_id)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING id
            "#,
        )
        .bind(exemption_id)
        .bind(investor_id)
        .bind(amount)
        .bind(transaction_date)
        .bind(transaction_id)
        .fetch_one(&self.pool)
        .await?;

        // Update current_offering_amount in securities_exemptions
        sqlx::query(
            r#"
            UPDATE securities_exemptions 
            SET current_offering_amount = (
                SELECT COALESCE(SUM(amount), 0) 
                FROM offering_amounts 
                WHERE exemption_id = $1
            ),
            updated_at = NOW()
            WHERE id = $1
            "#,
        )
        .bind(exemption_id)
        .execute(&self.pool)
        .await?;

        Ok(id)
    }

    /// Get total offering amount for an exemption
    pub async fn get_total_offering_amount(
        &self,
        exemption_id: Uuid,
    ) -> Result<Decimal, AppError> {
        let total: Option<Decimal> = sqlx::query_scalar(
            "SELECT COALESCE(SUM(amount), 0) FROM offering_amounts WHERE exemption_id = $1",
        )
        .bind(exemption_id)
        .fetch_one(&self.pool)
        .await?;

        Ok(total.unwrap_or(Decimal::ZERO))
    }

    /// Get offering amounts for an investor
    pub async fn get_investor_offering_amounts(
        &self,
        exemption_id: Uuid,
        investor_id: Uuid,
    ) -> Result<Vec<OfferingAmount>, AppError> {
        let amounts = sqlx::query_as::<_, OfferingAmount>(
            r#"
            SELECT * FROM offering_amounts 
            WHERE exemption_id = $1 AND investor_id = $2
            ORDER BY transaction_date DESC
            "#,
        )
        .bind(exemption_id)
        .bind(investor_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(amounts)
    }

    /// Check if exemption can accept investment amount
    pub async fn can_accept_investment(
        &self,
        exemption_id: Uuid,
        amount: Decimal,
    ) -> Result<bool, AppError> {
        let result: Option<bool> = sqlx::query_scalar(
            r#"
            SELECT 
                se.status = 'ACTIVE' AND 
                (se.current_offering_amount + $2) <= se.max_offering_amount
            FROM securities_exemptions se
            WHERE se.id = $1
            "#,
        )
        .bind(exemption_id)
        .bind(amount)
        .fetch_optional(&self.pool)
        .await?;

        Ok(result.unwrap_or(false))
    }

    /// Get all active exemptions
    pub async fn get_active_exemptions(&self) -> Result<Vec<SecuritiesExemption>, AppError> {
        let exemptions = sqlx::query_as::<_, SecuritiesExemption>(
            "SELECT * FROM securities_exemptions WHERE status = 'ACTIVE' ORDER BY created_at DESC",
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(exemptions)
    }

    /// Get exemptions approaching limit
    pub async fn get_exemptions_approaching_limit(
        &self,
        threshold_percentage: Decimal,
    ) -> Result<Vec<SecuritiesExemption>, AppError> {
        let exemptions = sqlx::query_as::<_, SecuritiesExemption>(
            r#"
            SELECT * FROM securities_exemptions 
            WHERE status = 'ACTIVE' 
            AND (current_offering_amount / max_offering_amount) >= $1
            ORDER BY (current_offering_amount / max_offering_amount) DESC
            "#,
        )
        .bind(threshold_percentage)
        .fetch_all(&self.pool)
        .await?;

        Ok(exemptions)
    }

    /// Get all exemptions for an asset
    pub async fn get_exemptions_by_asset(
        &self,
        asset_id: Uuid,
    ) -> Result<Vec<SecuritiesExemption>, AppError> {
        let exemptions = sqlx::query_as::<_, SecuritiesExemption>(
            "SELECT * FROM securities_exemptions WHERE asset_id = $1 ORDER BY created_at DESC",
        )
        .bind(asset_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(exemptions)
    }
}

/// Offering amount record
#[derive(Debug, Clone, sqlx::FromRow)]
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

#[cfg(test)]
mod tests {
    use super::*;

    // Tests would require database setup
    // Integration tests will be added separately
}
