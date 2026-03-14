// SAR Repository
// Database operations for suspicious activity reports

use crate::error::AppError;
use crate::models::sar::{SARFiling, SuspiciousActivity};
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use sqlx::PgPool;
use uuid::Uuid;

/// SAR Repository for database operations
pub struct SARRepository {
    pool: PgPool,
}

impl SARRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Create a new suspicious activity record
    pub async fn create_suspicious_activity(
        &self,
        user_id: Option<Uuid>,
        activity_type: &str,
        detection_rule: &str,
        transaction_ids: Option<serde_json::Value>,
        amount: Option<Decimal>,
        description: &str,
        risk_score: i32,
    ) -> Result<SuspiciousActivity, AppError> {
        let activity = sqlx::query_as::<_, SuspiciousActivity>(
            r#"
            INSERT INTO suspicious_activities (
                user_id, activity_type, detection_rule, transaction_ids,
                amount, description, risk_score, status, detected_at
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, 'DETECTED', NOW())
            RETURNING *
            "#,
        )
        .bind(user_id)
        .bind(activity_type)
        .bind(detection_rule)
        .bind(transaction_ids)
        .bind(amount)
        .bind(description)
        .bind(risk_score)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(format!("Failed to create suspicious activity: {}", e)))?;

        Ok(activity)
    }

    /// Get suspicious activity by ID
    pub async fn get_suspicious_activity(
        &self,
        activity_id: Uuid,
    ) -> Result<SuspiciousActivity, AppError> {
        let activity = sqlx::query_as::<_, SuspiciousActivity>(
            "SELECT * FROM suspicious_activities WHERE id = $1",
        )
        .bind(activity_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(format!("Failed to fetch suspicious activity: {}", e)))?
        .ok_or_else(|| AppError::NotFound("Suspicious activity not found".to_string()))?;

        Ok(activity)
    }

    /// Get all pending suspicious activities (DETECTED or UNDER_REVIEW status)
    pub async fn get_pending_activities(&self) -> Result<Vec<SuspiciousActivity>, AppError> {
        let activities = sqlx::query_as::<_, SuspiciousActivity>(
            r#"
            SELECT * FROM suspicious_activities
            WHERE status IN ('DETECTED', 'UNDER_REVIEW')
            ORDER BY detected_at DESC
            "#,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(format!("Failed to fetch pending activities: {}", e)))?;

        Ok(activities)
    }

    /// Get suspicious activities by user
    pub async fn get_activities_by_user(
        &self,
        user_id: Uuid,
    ) -> Result<Vec<SuspiciousActivity>, AppError> {
        let activities = sqlx::query_as::<_, SuspiciousActivity>(
            "SELECT * FROM suspicious_activities WHERE user_id = $1 ORDER BY detected_at DESC",
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(format!("Failed to fetch user activities: {}", e)))?;

        Ok(activities)
    }

    /// Update suspicious activity status
    pub async fn update_activity_status(
        &self,
        activity_id: Uuid,
        status: &str,
        reviewer_id: Option<Uuid>,
        review_notes: Option<&str>,
    ) -> Result<SuspiciousActivity, AppError> {
        let activity = sqlx::query_as::<_, SuspiciousActivity>(
            r#"
            UPDATE suspicious_activities
            SET status = $1, reviewer_id = $2, review_notes = $3, reviewed_at = NOW()
            WHERE id = $4
            RETURNING *
            "#,
        )
        .bind(status)
        .bind(reviewer_id)
        .bind(review_notes)
        .bind(activity_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(format!("Failed to update activity status: {}", e)))?;

        Ok(activity)
    }

    /// Create a new SAR filing
    pub async fn create_sar_filing(
        &self,
        suspicious_activity_id: Uuid,
        sar_data: serde_json::Value,
    ) -> Result<SARFiling, AppError> {
        let filing = sqlx::query_as::<_, SARFiling>(
            r#"
            INSERT INTO sar_filings (suspicious_activity_id, sar_data, status)
            VALUES ($1, $2, 'DRAFT')
            RETURNING *
            "#,
        )
        .bind(suspicious_activity_id)
        .bind(sar_data)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(format!("Failed to create SAR filing: {}", e)))?;

        Ok(filing)
    }

    /// Get SAR filing by ID
    pub async fn get_sar_filing(&self, filing_id: Uuid) -> Result<SARFiling, AppError> {
        let filing = sqlx::query_as::<_, SARFiling>("SELECT * FROM sar_filings WHERE id = $1")
            .bind(filing_id)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| AppError::DatabaseError(format!("Failed to fetch SAR filing: {}", e)))?
            .ok_or_else(|| AppError::NotFound("SAR filing not found".to_string()))?;

        Ok(filing)
    }

    /// Get SAR filing by suspicious activity ID
    pub async fn get_sar_filing_by_activity(
        &self,
        activity_id: Uuid,
    ) -> Result<Option<SARFiling>, AppError> {
        let filing = sqlx::query_as::<_, SARFiling>(
            "SELECT * FROM sar_filings WHERE suspicious_activity_id = $1",
        )
        .bind(activity_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(format!("Failed to fetch SAR filing: {}", e)))?;

        Ok(filing)
    }

    /// Update SAR filing with submission details
    pub async fn update_sar_filing_submission(
        &self,
        filing_id: Uuid,
        sar_number: Option<&str>,
        fincen_confirmation: Option<&str>,
        status: &str,
        submission_response: Option<serde_json::Value>,
    ) -> Result<SARFiling, AppError> {
        let filing = sqlx::query_as::<_, SARFiling>(
            r#"
            UPDATE sar_filings
            SET sar_number = $1, fincen_confirmation = $2, status = $3,
                submission_response = $4, filing_date = NOW(), updated_at = NOW()
            WHERE id = $5
            RETURNING *
            "#,
        )
        .bind(sar_number)
        .bind(fincen_confirmation)
        .bind(status)
        .bind(submission_response)
        .bind(filing_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(format!("Failed to update SAR filing: {}", e)))?;

        Ok(filing)
    }

    /// Get recent activities for detection (last 30 days)
    pub async fn get_recent_activities_for_detection(
        &self,
        days: i64,
    ) -> Result<Vec<SuspiciousActivity>, AppError> {
        let activities = sqlx::query_as::<_, SuspiciousActivity>(
            r#"
            SELECT * FROM suspicious_activities
            WHERE detected_at >= NOW() - INTERVAL '1 day' * $1
            ORDER BY detected_at DESC
            "#,
        )
        .bind(days)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(format!("Failed to fetch recent activities: {}", e)))?;

        Ok(activities)
    }

    /// Get activities by status
    pub async fn get_activities_by_status(
        &self,
        status: &str,
    ) -> Result<Vec<SuspiciousActivity>, AppError> {
        let activities = sqlx::query_as::<_, SuspiciousActivity>(
            "SELECT * FROM suspicious_activities WHERE status = $1 ORDER BY detected_at DESC",
        )
        .bind(status)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(format!("Failed to fetch activities by status: {}", e)))?;

        Ok(activities)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Note: These tests require a test database connection
    // They are marked as ignored and should be run with `cargo test -- --ignored`

    #[tokio::test]
    #[ignore]
    async fn test_create_suspicious_activity() {
        // Test implementation would go here with test database
    }

    #[tokio::test]
    #[ignore]
    async fn test_get_pending_activities() {
        // Test implementation would go here with test database
    }

    #[tokio::test]
    #[ignore]
    async fn test_update_activity_status() {
        // Test implementation would go here with test database
    }
}
