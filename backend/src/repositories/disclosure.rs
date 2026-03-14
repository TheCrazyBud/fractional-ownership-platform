use crate::error::AppError;
use crate::models::disclosure::*;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

pub struct DisclosureRepository {
    pool: PgPool,
}

impl DisclosureRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create_disclosure(
        &self,
        asset_id: Uuid,
        exemption_id: Uuid,
        document_type: DocumentType,
        filing_period: Option<String>,
        document_data: serde_json::Value,
        due_date: Option<DateTime<Utc>>,
    ) -> Result<DisclosureDocument, AppError> {
        let doc = sqlx::query_as::<_, DisclosureDocument>(
            r#"
            INSERT INTO disclosure_documents (
                asset_id, exemption_id, document_type, filing_period,
                document_data, status, due_date
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            RETURNING *
            "#,
        )
        .bind(asset_id)
        .bind(exemption_id)
        .bind(document_type)
        .bind(filing_period)
        .bind(document_data)
        .bind(DisclosureStatus::Draft)
        .bind(due_date)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(doc)
    }

    pub async fn get_disclosure(&self, id: Uuid) -> Result<DisclosureDocument, AppError> {
        let doc = sqlx::query_as::<_, DisclosureDocument>(
            "SELECT * FROM disclosure_documents WHERE id = $1",
        )
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(doc)
    }

    pub async fn update_disclosure_status(
        &self,
        id: Uuid,
        status: DisclosureStatus,
        edgar_filing_id: Option<String>,
        filing_date: Option<DateTime<Utc>>,
    ) -> Result<DisclosureDocument, AppError> {
        let doc = sqlx::query_as::<_, DisclosureDocument>(
            r#"
            UPDATE disclosure_documents
            SET status = $2, edgar_filing_id = $3, filing_date = $4, updated_at = NOW()
            WHERE id = $1
            RETURNING *
            "#,
        )
        .bind(id)
        .bind(status)
        .bind(edgar_filing_id)
        .bind(filing_date)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(doc)
    }

    pub async fn update_ipfs_hash(
        &self,
        id: Uuid,
        ipfs_hash: String,
    ) -> Result<DisclosureDocument, AppError> {
        let doc = sqlx::query_as::<_, DisclosureDocument>(
            r#"
            UPDATE disclosure_documents
            SET ipfs_hash = $2, updated_at = NOW()
            WHERE id = $1
            RETURNING *
            "#,
        )
        .bind(id)
        .bind(ipfs_hash)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(doc)
    }

    pub async fn get_disclosures_by_asset(
        &self,
        asset_id: Uuid,
    ) -> Result<Vec<DisclosureDocument>, AppError> {
        let docs = sqlx::query_as::<_, DisclosureDocument>(
            "SELECT * FROM disclosure_documents WHERE asset_id = $1 ORDER BY created_at DESC",
        )
        .bind(asset_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(docs)
    }

    pub async fn get_upcoming_deadlines(
        &self,
        days_ahead: i64,
    ) -> Result<Vec<DisclosureDocument>, AppError> {
        let docs = sqlx::query_as::<_, DisclosureDocument>(
            r#"
            SELECT * FROM disclosure_documents
            WHERE due_date IS NOT NULL
              AND due_date <= NOW() + INTERVAL '1 day' * $1
              AND status IN ('DRAFT', 'PENDING_REVIEW')
            ORDER BY due_date ASC
            "#,
        )
        .bind(days_ahead)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(docs)
    }

    pub async fn create_material_event(
        &self,
        asset_id: Uuid,
        event_type: MaterialEventType,
        event_description: String,
        event_date: DateTime<Utc>,
        disclosure_required: bool,
    ) -> Result<MaterialEvent, AppError> {
        let event = sqlx::query_as::<_, MaterialEvent>(
            r#"
            INSERT INTO material_events (
                asset_id, event_type, event_description, event_date, disclosure_required
            )
            VALUES ($1, $2, $3, $4, $5)
            RETURNING *
            "#,
        )
        .bind(asset_id)
        .bind(event_type)
        .bind(event_description)
        .bind(event_date)
        .bind(disclosure_required)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(event)
    }

    pub async fn get_material_event(&self, id: Uuid) -> Result<MaterialEvent, AppError> {
        let event = sqlx::query_as::<_, MaterialEvent>(
            "SELECT * FROM material_events WHERE id = $1",
        )
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(event)
    }

    pub async fn link_disclosure_to_event(
        &self,
        event_id: Uuid,
        disclosure_id: Uuid,
    ) -> Result<MaterialEvent, AppError> {
        let event = sqlx::query_as::<_, MaterialEvent>(
            r#"
            UPDATE material_events
            SET disclosure_document_id = $2
            WHERE id = $1
            RETURNING *
            "#,
        )
        .bind(event_id)
        .bind(disclosure_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(event)
    }

    pub async fn get_material_events_by_asset(
        &self,
        asset_id: Uuid,
    ) -> Result<Vec<MaterialEvent>, AppError> {
        let events = sqlx::query_as::<_, MaterialEvent>(
            "SELECT * FROM material_events WHERE asset_id = $1 ORDER BY event_date DESC",
        )
        .bind(asset_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(events)
    }

    pub async fn get_pending_material_event_disclosures(
        &self,
    ) -> Result<Vec<MaterialEvent>, AppError> {
        let events = sqlx::query_as::<_, MaterialEvent>(
            r#"
            SELECT * FROM material_events
            WHERE disclosure_required = TRUE
              AND disclosure_document_id IS NULL
            ORDER BY event_date ASC
            "#,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(events)
    }
}
