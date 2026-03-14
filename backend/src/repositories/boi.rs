// BOI Repository
// Database operations for Beneficial Ownership Information

use crate::error::AppError;
use crate::models::boi::{
    BeneficialOwner, BOIReport, BOIReportStatus, BOIReportType, CreateBeneficialOwnerRequest,
};
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use sqlx::PgPool;
use uuid::Uuid;

pub struct BOIRepository {
    pool: PgPool,
}

impl BOIRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Create a new beneficial owner record
    pub async fn create_beneficial_owner(
        &self,
        request: CreateBeneficialOwnerRequest,
    ) -> Result<BeneficialOwner, AppError> {
        let owner = sqlx::query_as::<_, BeneficialOwner>(
            r#"
            INSERT INTO beneficial_owners (
                spv_id, user_id, ownership_percentage, has_substantial_control,
                control_description, full_name, date_of_birth,
                address_line1, address_line2, city, state, postal_code, country,
                id_type, id_number, id_issuing_jurisdiction, id_document_url
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17)
            RETURNING *
            "#,
        )
        .bind(request.spv_id)
        .bind(request.user_id)
        .bind(request.ownership_percentage)
        .bind(request.has_substantial_control)
        .bind(request.control_description)
        .bind(request.full_name)
        .bind(request.date_of_birth)
        .bind(request.address_line1)
        .bind(request.address_line2)
        .bind(request.city)
        .bind(request.state)
        .bind(request.postal_code)
        .bind(request.country)
        .bind(request.id_type)
        .bind(request.id_number)
        .bind(request.id_issuing_jurisdiction)
        .bind(request.id_document_url)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(owner)
    }

    /// Get beneficial owners for an SPV
    pub async fn get_beneficial_owners_by_spv(
        &self,
        spv_id: Uuid,
    ) -> Result<Vec<BeneficialOwner>, AppError> {
        let owners = sqlx::query_as::<_, BeneficialOwner>(
            r#"
            SELECT * FROM beneficial_owners
            WHERE spv_id = $1
            ORDER BY ownership_percentage DESC, created_at ASC
            "#,
        )
        .bind(spv_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(owners)
    }

    /// Get beneficial owner by ID
    pub async fn get_beneficial_owner_by_id(
        &self,
        id: Uuid,
    ) -> Result<Option<BeneficialOwner>, AppError> {
        let owner = sqlx::query_as::<_, BeneficialOwner>(
            r#"
            SELECT * FROM beneficial_owners
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(owner)
    }

    /// Update beneficial owner
    pub async fn update_beneficial_owner(
        &self,
        id: Uuid,
        ownership_percentage: Decimal,
        has_substantial_control: bool,
        control_description: Option<String>,
    ) -> Result<BeneficialOwner, AppError> {
        let owner = sqlx::query_as::<_, BeneficialOwner>(
            r#"
            UPDATE beneficial_owners
            SET ownership_percentage = $2,
                has_substantial_control = $3,
                control_description = $4,
                updated_at = NOW()
            WHERE id = $1
            RETURNING *
            "#,
        )
        .bind(id)
        .bind(ownership_percentage)
        .bind(has_substantial_control)
        .bind(control_description)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(owner)
    }

    /// Delete beneficial owner
    pub async fn delete_beneficial_owner(&self, id: Uuid) -> Result<(), AppError> {
        sqlx::query(
            r#"
            DELETE FROM beneficial_owners
            WHERE id = $1
            "#,
        )
        .bind(id)
        .execute(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(())
    }

    /// Create a new BOI report
    pub async fn create_boi_report(
        &self,
        spv_id: Uuid,
        report_type: BOIReportType,
        report_data: serde_json::Value,
    ) -> Result<BOIReport, AppError> {
        let report = sqlx::query_as::<_, BOIReport>(
            r#"
            INSERT INTO boi_reports (spv_id, report_type, report_data, status)
            VALUES ($1, $2, $3, $4)
            RETURNING *
            "#,
        )
        .bind(spv_id)
        .bind(report_type.as_str())
        .bind(report_data)
        .bind(BOIReportStatus::Draft.as_str())
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(report)
    }

    /// Get BOI report by ID
    pub async fn get_boi_report_by_id(&self, id: Uuid) -> Result<Option<BOIReport>, AppError> {
        let report = sqlx::query_as::<_, BOIReport>(
            r#"
            SELECT * FROM boi_reports
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(report)
    }

    /// Get BOI reports for an SPV
    pub async fn get_boi_reports_by_spv(&self, spv_id: Uuid) -> Result<Vec<BOIReport>, AppError> {
        let reports = sqlx::query_as::<_, BOIReport>(
            r#"
            SELECT * FROM boi_reports
            WHERE spv_id = $1
            ORDER BY created_at DESC
            "#,
        )
        .bind(spv_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(reports)
    }

    /// Get latest BOI report for an SPV
    pub async fn get_latest_boi_report(
        &self,
        spv_id: Uuid,
    ) -> Result<Option<BOIReport>, AppError> {
        let report = sqlx::query_as::<_, BOIReport>(
            r#"
            SELECT * FROM boi_reports
            WHERE spv_id = $1
            ORDER BY created_at DESC
            LIMIT 1
            "#,
        )
        .bind(spv_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(report)
    }

    /// Update BOI report status
    pub async fn update_boi_report_status(
        &self,
        id: Uuid,
        status: BOIReportStatus,
        filing_date: Option<DateTime<Utc>>,
        fincen_id: Option<String>,
        confirmation_number: Option<String>,
        submission_response: Option<serde_json::Value>,
    ) -> Result<BOIReport, AppError> {
        let report = sqlx::query_as::<_, BOIReport>(
            r#"
            UPDATE boi_reports
            SET status = $2,
                filing_date = $3,
                fincen_id = $4,
                confirmation_number = $5,
                submission_response = $6,
                updated_at = NOW()
            WHERE id = $1
            RETURNING *
            "#,
        )
        .bind(id)
        .bind(status.as_str())
        .bind(filing_date)
        .bind(fincen_id)
        .bind(confirmation_number)
        .bind(submission_response)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(report)
    }

    /// Get pending BOI reports (DRAFT or SUBMITTED status)
    pub async fn get_pending_boi_reports(&self) -> Result<Vec<BOIReport>, AppError> {
        let reports = sqlx::query_as::<_, BOIReport>(
            r#"
            SELECT * FROM boi_reports
            WHERE status IN ('DRAFT', 'SUBMITTED')
            ORDER BY created_at ASC
            "#,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(reports)
    }

    /// Check if SPV has any BOI reports
    pub async fn has_boi_reports(&self, spv_id: Uuid) -> Result<bool, AppError> {
        let count: (i64,) = sqlx::query_as(
            r#"
            SELECT COUNT(*) FROM boi_reports
            WHERE spv_id = $1
            "#,
        )
        .bind(spv_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(count.0 > 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    // Note: These tests require a test database
    // Run with: cargo test --features test-db

    #[tokio::test]
    #[ignore] // Requires test database
    async fn test_create_beneficial_owner() {
        // Test implementation would go here
    }

    #[tokio::test]
    #[ignore] // Requires test database
    async fn test_get_beneficial_owners_by_spv() {
        // Test implementation would go here
    }

    #[tokio::test]
    #[ignore] // Requires test database
    async fn test_create_boi_report() {
        // Test implementation would go here
    }
}
