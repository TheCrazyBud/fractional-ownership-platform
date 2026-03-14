use crate::error::AppError;
use crate::models::accredited_investor::{AccreditedInvestorVerification, VerificationStatus};
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use std::collections::HashMap;
use uuid::Uuid;

pub struct AccreditedInvestorRepository {
    pool: PgPool,
}

impl AccreditedInvestorRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Create a new accredited investor verification
    pub async fn create(
        &self,
        user_id: Uuid,
        verification_method: &str,
        verification_provider: Option<&str>,
        verification_data: serde_json::Value,
    ) -> Result<AccreditedInvestorVerification, AppError> {
        let verification = sqlx::query_as::<_, AccreditedInvestorVerification>(
            r#"
            INSERT INTO accredited_investor_verifications 
            (user_id, verification_method, verification_provider, verification_data, status)
            VALUES ($1, $2, $3, $4, 'PENDING')
            RETURNING *
            "#,
        )
        .bind(user_id)
        .bind(verification_method)
        .bind(verification_provider)
        .bind(verification_data)
        .fetch_one(&self.pool)
        .await?;

        Ok(verification)
    }

    /// Get verification by ID
    pub async fn get_by_id(
        &self,
        id: Uuid,
    ) -> Result<Option<AccreditedInvestorVerification>, AppError> {
        let verification = sqlx::query_as::<_, AccreditedInvestorVerification>(
            "SELECT * FROM accredited_investor_verifications WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(verification)
    }

    /// Get all verifications for a user
    pub async fn get_by_user_id(
        &self,
        user_id: Uuid,
    ) -> Result<Vec<AccreditedInvestorVerification>, AppError> {
        let verifications = sqlx::query_as::<_, AccreditedInvestorVerification>(
            "SELECT * FROM accredited_investor_verifications WHERE user_id = $1 ORDER BY created_at DESC",
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(verifications)
    }

    /// Get active verification for a user
    pub async fn get_active_verification(
        &self,
        user_id: Uuid,
    ) -> Result<Option<AccreditedInvestorVerification>, AppError> {
        let verification = sqlx::query_as::<_, AccreditedInvestorVerification>(
            r#"
            SELECT * FROM accredited_investor_verifications 
            WHERE user_id = $1 
            AND status = 'APPROVED'
            AND (expires_at IS NULL OR expires_at > NOW())
            ORDER BY verified_at DESC
            LIMIT 1
            "#,
        )
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(verification)
    }

    /// Update verification status
    pub async fn update_status(
        &self,
        id: Uuid,
        status: &str,
        verified_at: Option<DateTime<Utc>>,
        expires_at: Option<DateTime<Utc>>,
    ) -> Result<AccreditedInvestorVerification, AppError> {
        let verification = sqlx::query_as::<_, AccreditedInvestorVerification>(
            r#"
            UPDATE accredited_investor_verifications 
            SET status = $2, verified_at = $3, expires_at = $4, updated_at = NOW()
            WHERE id = $1
            RETURNING *
            "#,
        )
        .bind(id)
        .bind(status)
        .bind(verified_at)
        .bind(expires_at)
        .fetch_one(&self.pool)
        .await?;

        Ok(verification)
    }

    /// Check if user is accredited
    pub async fn is_user_accredited(&self, user_id: Uuid) -> Result<bool, AppError> {
        let result = sqlx::query_scalar::<_, bool>(
            r#"
            SELECT EXISTS(
                SELECT 1 FROM accredited_investor_verifications 
                WHERE user_id = $1 
                AND status = 'APPROVED'
                AND (expires_at IS NULL OR expires_at > NOW())
            )
            "#,
        )
        .bind(user_id)
        .fetch_one(&self.pool)
        .await?;

        Ok(result)
    }

    /// Get pending verifications
    pub async fn get_pending_verifications(
        &self,
    ) -> Result<Vec<AccreditedInvestorVerification>, AppError> {
        let verifications = sqlx::query_as::<_, AccreditedInvestorVerification>(
            "SELECT * FROM accredited_investor_verifications WHERE status = 'PENDING' ORDER BY created_at ASC",
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(verifications)
    }

    /// Mark expired verifications
    pub async fn mark_expired_verifications(&self) -> Result<u64, AppError> {
        let result = sqlx::query(
            r#"
            UPDATE accredited_investor_verifications 
            SET status = 'EXPIRED', updated_at = NOW()
            WHERE status = 'APPROVED' 
            AND expires_at IS NOT NULL 
            AND expires_at <= NOW()
            "#,
        )
        .execute(&self.pool)
        .await?;

        Ok(result.rows_affected())
    }

    /// Update user accredited status
    pub async fn update_user_accredited_status(
        &self,
        user_id: Uuid,
        is_accredited: bool,
        verified_at: Option<DateTime<Utc>>,
        expires_at: Option<DateTime<Utc>>,
    ) -> Result<(), AppError> {
        sqlx::query(
            r#"
            UPDATE users 
            SET is_accredited_investor = $2, 
                accredited_verified_at = $3, 
                accredited_expires_at = $4,
                investor_type = CASE WHEN $2 THEN 'ACCREDITED' ELSE 'RETAIL' END
            WHERE id = $1
            "#,
        )
        .bind(user_id)
        .bind(is_accredited)
        .bind(verified_at)
        .bind(expires_at)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Update third-party verification ID
    pub async fn update_third_party_verification(
        &self,
        id: Uuid,
        third_party_verification_id: &str,
        third_party_response: Option<serde_json::Value>,
    ) -> Result<(), AppError> {
        sqlx::query(
            r#"
            UPDATE accredited_investor_verifications 
            SET third_party_verification_id = $2,
                third_party_response = $3,
                updated_at = NOW()
            WHERE id = $1
            "#,
        )
        .bind(id)
        .bind(third_party_verification_id)
        .bind(third_party_response)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Update third-party response
    pub async fn update_third_party_response(
        &self,
        id: Uuid,
        third_party_response: serde_json::Value,
    ) -> Result<(), AppError> {
        sqlx::query(
            r#"
            UPDATE accredited_investor_verifications 
            SET third_party_response = $2,
                updated_at = NOW()
            WHERE id = $1
            "#,
        )
        .bind(id)
        .bind(third_party_response)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Update rejection reason
    pub async fn update_rejection_reason(
        &self,
        id: Uuid,
        rejection_reason: &str,
    ) -> Result<(), AppError> {
        sqlx::query(
            r#"
            UPDATE accredited_investor_verifications 
            SET rejection_reason = $2,
                updated_at = NOW()
            WHERE id = $1
            "#,
        )
        .bind(id)
        .bind(rejection_reason)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Get expired verifications
    pub async fn get_expired_verifications(
        &self,
    ) -> Result<Vec<AccreditedInvestorVerification>, AppError> {
        let verifications = sqlx::query_as::<_, AccreditedInvestorVerification>(
            r#"
            SELECT * FROM accredited_investor_verifications 
            WHERE status = 'APPROVED' 
            AND expires_at IS NOT NULL 
            AND expires_at <= NOW()
            ORDER BY expires_at ASC
            "#,
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(verifications)
    }

    /// Get verifications expiring soon
    pub async fn get_verifications_expiring_soon(
        &self,
        days_before: i64,
    ) -> Result<Vec<AccreditedInvestorVerification>, AppError> {
        let verifications = sqlx::query_as::<_, AccreditedInvestorVerification>(
            r#"
            SELECT * FROM accredited_investor_verifications 
            WHERE status = 'APPROVED' 
            AND expires_at IS NOT NULL 
            AND expires_at > NOW()
            AND expires_at <= NOW() + INTERVAL '1 day' * $1
            ORDER BY expires_at ASC
            "#,
        )
        .bind(days_before)
        .fetch_all(&self.pool)
        .await?;

        Ok(verifications)
    }

    /// Record expiration check
    pub async fn record_expiration_check(
        &self,
        verification_id: Uuid,
        was_expired: bool,
        action_taken: &str,
    ) -> Result<(), AppError> {
        sqlx::query(
            r#"
            INSERT INTO verification_expiration_checks 
            (verification_id, check_date, was_expired, action_taken)
            VALUES ($1, NOW(), $2, $3)
            "#,
        )
        .bind(verification_id)
        .bind(was_expired)
        .bind(action_taken)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Check accreditation status for multiple users
    pub async fn check_accreditation_status_bulk(
        &self,
        user_ids: Vec<Uuid>,
    ) -> Result<HashMap<Uuid, bool>, AppError> {
        let rows = sqlx::query_as::<_, (Uuid, bool)>(
            r#"
            SELECT u.id, 
                   EXISTS(
                       SELECT 1 FROM accredited_investor_verifications 
                       WHERE user_id = u.id 
                       AND status = 'APPROVED'
                       AND (expires_at IS NULL OR expires_at > NOW())
                   ) as is_accredited
            FROM users u
            WHERE u.id = ANY($1)
            "#,
        )
        .bind(&user_ids)
        .fetch_all(&self.pool)
        .await?;

        let mut result = HashMap::new();
        for (user_id, is_accredited) in rows {
            result.insert(user_id, is_accredited);
        }

        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Tests would require database setup
    // For now, we'll add integration tests later
}
