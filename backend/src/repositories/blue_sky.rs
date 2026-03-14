use crate::error::AppError;
use crate::models::blue_sky::{StateExemptionRule, StateRegistration};
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use sqlx::PgPool;
use uuid::Uuid;

pub struct BlueSkyRepository {
    pool: PgPool,
}

impl BlueSkyRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    // State Registrations
    pub async fn create_state_registration(
        &self,
        asset_id: Uuid,
        exemption_id: Uuid,
        state_code: &str,
        registration_type: &str,
    ) -> Result<StateRegistration, AppError> {
        let registration = sqlx::query_as::<_, StateRegistration>(
            r#"
            INSERT INTO state_registrations 
            (asset_id, exemption_id, state_code, registration_type, status)
            VALUES ($1, $2, $3, $4, 'REQUIRED')
            RETURNING *
            "#,
        )
        .bind(asset_id)
        .bind(exemption_id)
        .bind(state_code)
        .bind(registration_type)
        .fetch_one(&self.pool)
        .await?;

        Ok(registration)
    }

    pub async fn get_state_registration(&self, id: Uuid) -> Result<StateRegistration, AppError> {
        let registration = sqlx::query_as::<_, StateRegistration>(
            r#"
            SELECT * FROM state_registrations WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_one(&self.pool)
        .await?;

        Ok(registration)
    }

    pub async fn get_asset_registrations(
        &self,
        asset_id: Uuid,
    ) -> Result<Vec<StateRegistration>, AppError> {
        let registrations = sqlx::query_as::<_, StateRegistration>(
            r#"
            SELECT * FROM state_registrations 
            WHERE asset_id = $1
            ORDER BY state_code
            "#,
        )
        .bind(asset_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(registrations)
    }

    pub async fn get_registrations_by_status(
        &self,
        status: &str,
    ) -> Result<Vec<StateRegistration>, AppError> {
        let registrations = sqlx::query_as::<_, StateRegistration>(
            r#"
            SELECT * FROM state_registrations 
            WHERE status = $1
            ORDER BY created_at
            "#,
        )
        .bind(status)
        .fetch_all(&self.pool)
        .await?;

        Ok(registrations)
    }

    pub async fn get_expiring_registrations(
        &self,
        days_ahead: i64,
    ) -> Result<Vec<StateRegistration>, AppError> {
        let registrations = sqlx::query_as::<_, StateRegistration>(
            r#"
            SELECT * FROM state_registrations 
            WHERE expiration_date IS NOT NULL
            AND expiration_date <= NOW() + INTERVAL '1 day' * $1
            AND status = 'APPROVED'
            ORDER BY expiration_date
            "#,
        )
        .bind(days_ahead)
        .fetch_all(&self.pool)
        .await?;

        Ok(registrations)
    }

    pub async fn update_registration_filed(
        &self,
        id: Uuid,
        confirmation_number: &str,
        filing_data: serde_json::Value,
    ) -> Result<StateRegistration, AppError> {
        let registration = sqlx::query_as::<_, StateRegistration>(
            r#"
            UPDATE state_registrations 
            SET status = 'FILED',
                filing_date = NOW(),
                confirmation_number = $1,
                filing_data = $2,
                updated_at = NOW()
            WHERE id = $3
            RETURNING *
            "#,
        )
        .bind(confirmation_number)
        .bind(filing_data)
        .bind(id)
        .fetch_one(&self.pool)
        .await?;

        Ok(registration)
    }

    pub async fn update_registration_approved(
        &self,
        id: Uuid,
        expiration_date: Option<DateTime<Utc>>,
    ) -> Result<StateRegistration, AppError> {
        let registration = sqlx::query_as::<_, StateRegistration>(
            r#"
            UPDATE state_registrations 
            SET status = 'APPROVED',
                expiration_date = $1,
                updated_at = NOW()
            WHERE id = $2
            RETURNING *
            "#,
        )
        .bind(expiration_date)
        .bind(id)
        .fetch_one(&self.pool)
        .await?;

        Ok(registration)
    }

    pub async fn update_registration_expired(
        &self,
        id: Uuid,
    ) -> Result<StateRegistration, AppError> {
        let registration = sqlx::query_as::<_, StateRegistration>(
            r#"
            UPDATE state_registrations 
            SET status = 'EXPIRED',
                updated_at = NOW()
            WHERE id = $1
            RETURNING *
            "#,
        )
        .bind(id)
        .fetch_one(&self.pool)
        .await?;

        Ok(registration)
    }

    // State Exemption Rules
    pub async fn get_state_rule(
        &self,
        state_code: &str,
        exemption_type: &str,
    ) -> Result<Option<StateExemptionRule>, AppError> {
        let rule = sqlx::query_as::<_, StateExemptionRule>(
            r#"
            SELECT * FROM state_exemption_rules 
            WHERE state_code = $1 AND exemption_type = $2
            "#,
        )
        .bind(state_code)
        .bind(exemption_type)
        .fetch_optional(&self.pool)
        .await?;

        Ok(rule)
    }

    pub async fn get_all_state_rules(
        &self,
        state_code: &str,
    ) -> Result<Vec<StateExemptionRule>, AppError> {
        let rules = sqlx::query_as::<_, StateExemptionRule>(
            r#"
            SELECT * FROM state_exemption_rules 
            WHERE state_code = $1
            ORDER BY exemption_type
            "#,
        )
        .bind(state_code)
        .fetch_all(&self.pool)
        .await?;

        Ok(rules)
    }

    pub async fn upsert_state_rule(
        &self,
        state_code: &str,
        exemption_type: &str,
        requires_filing: bool,
        filing_fee: Option<Decimal>,
        filing_requirements: Option<serde_json::Value>,
        investor_limits: Option<serde_json::Value>,
    ) -> Result<StateExemptionRule, AppError> {
        let rule = sqlx::query_as::<_, StateExemptionRule>(
            r#"
            INSERT INTO state_exemption_rules 
            (state_code, exemption_type, requires_filing, filing_fee, filing_requirements, investor_limits)
            VALUES ($1, $2, $3, $4, $5, $6)
            ON CONFLICT (state_code, exemption_type) 
            DO UPDATE SET 
                requires_filing = EXCLUDED.requires_filing,
                filing_fee = EXCLUDED.filing_fee,
                filing_requirements = EXCLUDED.filing_requirements,
                investor_limits = EXCLUDED.investor_limits,
                updated_at = NOW()
            RETURNING *
            "#,
        )
        .bind(state_code)
        .bind(exemption_type)
        .bind(requires_filing)
        .bind(filing_fee)
        .bind(filing_requirements)
        .bind(investor_limits)
        .fetch_one(&self.pool)
        .await?;

        Ok(rule)
    }

    pub async fn get_all_states_with_rules(&self) -> Result<Vec<String>, AppError> {
        let states = sqlx::query_scalar::<_, String>(
            r#"
            SELECT DISTINCT state_code FROM state_exemption_rules
            ORDER BY state_code
            "#,
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(states)
    }
}
