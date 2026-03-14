use crate::error::AppError;
use crate::models::compliance::{ComplianceRecord, ComplianceRecordType};
use chrono::{DateTime, Utc};
use serde_json::Value as JsonValue;
use sqlx::{PgPool, Row};
use uuid::Uuid;

/// Repository for compliance record database operations
#[derive(Clone)]
pub struct ComplianceRepository {
    pool: PgPool,
}

impl ComplianceRepository {
    /// Create a new compliance repository
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Create a new compliance record
    pub async fn create(
        &self,
        user_id: Uuid,
        record_type: ComplianceRecordType,
        data: &JsonValue,
        expires_at: Option<DateTime<Utc>>,
    ) -> Result<ComplianceRecord, AppError> {
        let row = sqlx::query(
            r#"
            INSERT INTO compliance_records (user_id, record_type, data, created_at, expires_at)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING id, user_id, record_type, data, created_at, expires_at
            "#,
        )
        .bind(user_id)
        .bind(record_type.to_string())
        .bind(data)
        .bind(Utc::now())
        .bind(expires_at)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(ComplianceRecord {
            id: row.get("id"),
            user_id: row.get("user_id"),
            record_type: row.get("record_type"),
            data: row.get("data"),
            created_at: row.get("created_at"),
            expires_at: row.get("expires_at"),
        })
    }

    /// Find record by ID
    pub async fn find_by_id(&self, id: Uuid) -> Result<Option<ComplianceRecord>, AppError> {
        let record = sqlx::query_as::<_, ComplianceRecord>(
            r#"
            SELECT * FROM compliance_records WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(record)
    }

    /// Get records by user
    pub async fn get_by_user(&self, user_id: Uuid) -> Result<Vec<ComplianceRecord>, AppError> {
        let records = sqlx::query_as::<_, ComplianceRecord>(
            r#"
            SELECT * FROM compliance_records
            WHERE user_id = $1
            ORDER BY created_at DESC
            "#,
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(records)
    }

    /// Get records by user and type
    pub async fn get_by_user_and_type(
        &self,
        user_id: Uuid,
        record_type: ComplianceRecordType,
    ) -> Result<Vec<ComplianceRecord>, AppError> {
        let records = sqlx::query_as::<_, ComplianceRecord>(
            r#"
            SELECT * FROM compliance_records
            WHERE user_id = $1 AND record_type = $2
            ORDER BY created_at DESC
            "#,
        )
        .bind(user_id)
        .bind(record_type.to_string())
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(records)
    }

    /// Get latest record by user and type
    pub async fn get_latest_by_user_and_type(
        &self,
        user_id: Uuid,
        record_type: ComplianceRecordType,
    ) -> Result<Option<ComplianceRecord>, AppError> {
        let record = sqlx::query_as::<_, ComplianceRecord>(
            r#"
            SELECT * FROM compliance_records
            WHERE user_id = $1 AND record_type = $2
            ORDER BY created_at DESC
            LIMIT 1
            "#,
        )
        .bind(user_id)
        .bind(record_type.to_string())
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(record)
    }

    /// Get expired records
    pub async fn get_expired(&self) -> Result<Vec<ComplianceRecord>, AppError> {
        let records = sqlx::query_as::<_, ComplianceRecord>(
            r#"
            SELECT * FROM compliance_records
            WHERE expires_at IS NOT NULL AND expires_at <= $1
            ORDER BY expires_at ASC
            "#,
        )
        .bind(Utc::now())
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(records)
    }

    /// Get records that should be retained (within retention period)
    pub async fn get_retainable(&self) -> Result<Vec<ComplianceRecord>, AppError> {
        let kyc_aml_retention_date = Utc::now() - chrono::Duration::days(7 * 365);
        let audit_retention_date = Utc::now() - chrono::Duration::days(10 * 365);

        let records = sqlx::query_as::<_, ComplianceRecord>(
            r#"
            SELECT * FROM compliance_records
            WHERE (
                (record_type IN ('KYC_VERIFICATION', 'AML_SCREENING') AND created_at >= $1)
                OR (record_type = 'AUDIT_TRAIL' AND created_at >= $2)
                OR (record_type NOT IN ('KYC_VERIFICATION', 'AML_SCREENING', 'AUDIT_TRAIL') AND created_at >= $1)
            )
            ORDER BY created_at DESC
            "#,
        )
        .bind(kyc_aml_retention_date)
        .bind(audit_retention_date)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(records)
    }

    /// Delete old records (beyond retention period)
    pub async fn delete_old_records(&self) -> Result<u64, AppError> {
        let kyc_aml_retention_date = Utc::now() - chrono::Duration::days(7 * 365);
        let audit_retention_date = Utc::now() - chrono::Duration::days(10 * 365);

        let result = sqlx::query(
            r#"
            DELETE FROM compliance_records
            WHERE (
                (record_type IN ('KYC_VERIFICATION', 'AML_SCREENING') AND created_at < $1)
                OR (record_type = 'AUDIT_TRAIL' AND created_at < $2)
                OR (record_type NOT IN ('KYC_VERIFICATION', 'AML_SCREENING', 'AUDIT_TRAIL') AND created_at < $1)
            )
            "#,
        )
        .bind(kyc_aml_retention_date)
        .bind(audit_retention_date)
        .execute(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(result.rows_affected())
    }

    /// List all records with pagination
    pub async fn list(
        &self,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<ComplianceRecord>, AppError> {
        let records = sqlx::query_as::<_, ComplianceRecord>(
            r#"
            SELECT * FROM compliance_records
            ORDER BY created_at DESC
            LIMIT $1 OFFSET $2
            "#,
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(records)
    }

    /// Count records by type
    pub async fn count_by_type(&self, record_type: ComplianceRecordType) -> Result<i64, AppError> {
        let count: (i64,) = sqlx::query_as(
            r#"
            SELECT COUNT(*) FROM compliance_records
            WHERE record_type = $1
            "#,
        )
        .bind(record_type.to_string())
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(count.0)
    }
}
