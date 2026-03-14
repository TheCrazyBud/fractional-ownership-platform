use crate::error::AppError;
use crate::models::verification::{
    VerificationRequest, VerificationRequestStatus, VerificationType,
};
use chrono::Utc;
use sqlx::PgPool;
use uuid::Uuid;

/// Repository for verification request database operations
#[derive(Clone)]
pub struct VerificationRepository {
    pool: PgPool,
}

impl VerificationRepository {
    /// Create a new verification repository
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Create a new verification request
    pub async fn create(
        &self,
        asset_id: Uuid,
        request_type: VerificationType,
        provider: &str,
    ) -> Result<VerificationRequest, AppError> {
        let verification = sqlx::query_as::<_, VerificationRequest>(
            r#"
            INSERT INTO verification_requests (
                asset_id, request_type, status, provider,
                requested_at, created_at, updated_at
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            RETURNING *
            "#,
        )
        .bind(asset_id)
        .bind(request_type.to_string())
        .bind(VerificationRequestStatus::Pending.to_string())
        .bind(provider)
        .bind(Utc::now())
        .bind(Utc::now())
        .bind(Utc::now())
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(verification)
    }

    /// Find verification request by ID
    pub async fn find_by_id(&self, id: Uuid) -> Result<Option<VerificationRequest>, AppError> {
        let verification = sqlx::query_as::<_, VerificationRequest>(
            r#"
            SELECT * FROM verification_requests WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(verification)
    }

    /// Find all verification requests for an asset
    pub async fn find_by_asset_id(
        &self,
        asset_id: Uuid,
    ) -> Result<Vec<VerificationRequest>, AppError> {
        let verifications = sqlx::query_as::<_, VerificationRequest>(
            r#"
            SELECT * FROM verification_requests
            WHERE asset_id = $1
            ORDER BY requested_at DESC
            "#,
        )
        .bind(asset_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(verifications)
    }

    /// Find the latest verification request for an asset
    pub async fn find_latest_by_asset_id(
        &self,
        asset_id: Uuid,
    ) -> Result<Option<VerificationRequest>, AppError> {
        let verification = sqlx::query_as::<_, VerificationRequest>(
            r#"
            SELECT * FROM verification_requests
            WHERE asset_id = $1
            ORDER BY requested_at DESC
            LIMIT 1
            "#,
        )
        .bind(asset_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(verification)
    }

    /// Update verification request status
    pub async fn update_status(
        &self,
        id: Uuid,
        status: VerificationRequestStatus,
        provider_request_id: Option<&str>,
        verification_report_url: Option<&str>,
        rejection_reason: Option<&str>,
    ) -> Result<VerificationRequest, AppError> {
        let completed_at = if matches!(
            status,
            VerificationRequestStatus::Completed | VerificationRequestStatus::Rejected
        ) {
            Some(Utc::now())
        } else {
            None
        };

        let verification = sqlx::query_as::<_, VerificationRequest>(
            r#"
            UPDATE verification_requests
            SET status = $1,
                provider_request_id = COALESCE($2, provider_request_id),
                verification_report_url = COALESCE($3, verification_report_url),
                rejection_reason = COALESCE($4, rejection_reason),
                completed_at = COALESCE($5, completed_at),
                updated_at = $6
            WHERE id = $7
            RETURNING *
            "#,
        )
        .bind(status.to_string())
        .bind(provider_request_id)
        .bind(verification_report_url)
        .bind(rejection_reason)
        .bind(completed_at)
        .bind(Utc::now())
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(verification)
    }

    /// Find all pending verification requests
    pub async fn find_pending(&self) -> Result<Vec<VerificationRequest>, AppError> {
        let verifications = sqlx::query_as::<_, VerificationRequest>(
            r#"
            SELECT * FROM verification_requests
            WHERE status = $1
            ORDER BY requested_at ASC
            "#,
        )
        .bind(VerificationRequestStatus::Pending.to_string())
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(verifications)
    }

    /// Find all in-progress verification requests
    pub async fn find_in_progress(&self) -> Result<Vec<VerificationRequest>, AppError> {
        let verifications = sqlx::query_as::<_, VerificationRequest>(
            r#"
            SELECT * FROM verification_requests
            WHERE status IN ($1, $2)
            ORDER BY requested_at ASC
            "#,
        )
        .bind(VerificationRequestStatus::Submitted.to_string())
        .bind(VerificationRequestStatus::InProgress.to_string())
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(verifications)
    }

    /// Cancel a verification request
    pub async fn cancel(&self, id: Uuid) -> Result<VerificationRequest, AppError> {
        let verification = sqlx::query_as::<_, VerificationRequest>(
            r#"
            UPDATE verification_requests
            SET status = $1, updated_at = $2
            WHERE id = $3 AND status IN ($4, $5)
            RETURNING *
            "#,
        )
        .bind(VerificationRequestStatus::Cancelled.to_string())
        .bind(Utc::now())
        .bind(id)
        .bind(VerificationRequestStatus::Pending.to_string())
        .bind(VerificationRequestStatus::Submitted.to_string())
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(verification)
    }
}
