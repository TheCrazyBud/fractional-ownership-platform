use crate::error::AppError;
use crate::models::spv::{Spv, SpvEntityType, SpvStatus};
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

/// Repository for SPV-related database operations
#[derive(Clone)]
pub struct SpvRepository {
    pool: PgPool,
}

impl SpvRepository {
    /// Create a new SPV repository
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Create a new SPV entity
    pub async fn create(
        &self,
        asset_id: Uuid,
        entity_name: &str,
        entity_type: SpvEntityType,
        jurisdiction: &str,
        legal_address: Option<&str>,
    ) -> Result<Spv, AppError> {
        let spv = sqlx::query_as::<_, Spv>(
            r#"
            INSERT INTO spvs (
                asset_id, entity_name, entity_type, jurisdiction,
                legal_address, status, created_at, updated_at
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            RETURNING *
            "#,
        )
        .bind(asset_id)
        .bind(entity_name)
        .bind(entity_type.to_string())
        .bind(jurisdiction)
        .bind(legal_address)
        .bind(SpvStatus::Pending.to_string())
        .bind(Utc::now())
        .bind(Utc::now())
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(spv)
    }

    /// Find SPV by ID
    pub async fn find_by_id(&self, id: Uuid) -> Result<Option<Spv>, AppError> {
        let spv = sqlx::query_as::<_, Spv>(
            r#"
            SELECT * FROM spvs WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(spv)
    }

    /// Get SPV by ID (alias for find_by_id that returns error if not found)
    pub async fn get_spv_by_id(&self, id: Uuid) -> Result<Spv, AppError> {
        self.find_by_id(id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("SPV with id {} not found", id)))
    }

    /// Find SPV by asset ID
    pub async fn find_by_asset_id(&self, asset_id: Uuid) -> Result<Option<Spv>, AppError> {
        let spv = sqlx::query_as::<_, Spv>(
            r#"
            SELECT * FROM spvs WHERE asset_id = $1
            ORDER BY created_at DESC
            LIMIT 1
            "#,
        )
        .bind(asset_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(spv)
    }

    /// Update SPV entity
    pub async fn update(
        &self,
        id: Uuid,
        entity_name: Option<&str>,
        registration_number: Option<&str>,
        legal_address: Option<&str>,
        formation_date: Option<DateTime<Utc>>,
        status: Option<SpvStatus>,
        provider_id: Option<&str>,
        provider_reference: Option<&str>,
    ) -> Result<Spv, AppError> {
        // Build dynamic query based on provided fields
        let mut query = String::from("UPDATE spvs SET updated_at = $1");
        let mut param_count = 2;

        if entity_name.is_some() {
            query.push_str(&format!(", entity_name = ${}", param_count));
            param_count += 1;
        }
        if registration_number.is_some() {
            query.push_str(&format!(", registration_number = ${}", param_count));
            param_count += 1;
        }
        if legal_address.is_some() {
            query.push_str(&format!(", legal_address = ${}", param_count));
            param_count += 1;
        }
        if formation_date.is_some() {
            query.push_str(&format!(", formation_date = ${}", param_count));
            param_count += 1;
        }
        if status.is_some() {
            query.push_str(&format!(", status = ${}", param_count));
            param_count += 1;
        }
        if provider_id.is_some() {
            query.push_str(&format!(", provider_id = ${}", param_count));
            param_count += 1;
        }
        if provider_reference.is_some() {
            query.push_str(&format!(", provider_reference = ${}", param_count));
            param_count += 1;
        }

        query.push_str(&format!(" WHERE id = ${} RETURNING *", param_count));

        let mut query_builder = sqlx::query_as::<_, Spv>(&query)
            .bind(Utc::now())
            .bind(id);

        if let Some(name) = entity_name {
            query_builder = query_builder.bind(name);
        }
        if let Some(reg_num) = registration_number {
            query_builder = query_builder.bind(reg_num);
        }
        if let Some(addr) = legal_address {
            query_builder = query_builder.bind(addr);
        }
        if let Some(date) = formation_date {
            query_builder = query_builder.bind(date);
        }
        if let Some(st) = status {
            query_builder = query_builder.bind(st.to_string());
        }
        if let Some(pid) = provider_id {
            query_builder = query_builder.bind(pid);
        }
        if let Some(pref) = provider_reference {
            query_builder = query_builder.bind(pref);
        }

        let spv = query_builder
            .fetch_one(&self.pool)
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(spv)
    }

    /// List all SPVs with pagination
    pub async fn list(&self, limit: i64, offset: i64) -> Result<Vec<Spv>, AppError> {
        let spvs = sqlx::query_as::<_, Spv>(
            r#"
            SELECT * FROM spvs
            ORDER BY created_at DESC
            LIMIT $1 OFFSET $2
            "#,
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(spvs)
    }

    /// List SPVs by status
    pub async fn list_by_status(&self, status: SpvStatus) -> Result<Vec<Spv>, AppError> {
        let spvs = sqlx::query_as::<_, Spv>(
            r#"
            SELECT * FROM spvs
            WHERE status = $1
            ORDER BY created_at DESC
            "#,
        )
        .bind(status.to_string())
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(spvs)
    }

    /// Delete SPV
    pub async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        sqlx::query(
            r#"
            DELETE FROM spvs WHERE id = $1
            "#,
        )
        .bind(id)
        .execute(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(())
    }
}
