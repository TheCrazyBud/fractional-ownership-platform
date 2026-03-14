use crate::error::AppError;
use crate::models::asset::{Asset, AssetFilters, AssetType, VerificationStatus};
use chrono::Utc;
use rust_decimal::Decimal;
use sqlx::PgPool;
use uuid::Uuid;

/// Repository for asset-related database operations
#[derive(Clone)]
pub struct AssetRepository {
    pool: PgPool,
}

impl AssetRepository {
    /// Create a new asset repository
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Create a new asset
    pub async fn create(
        &self,
        asset_type: AssetType,
        title: &str,
        description: Option<&str>,
        valuation: Decimal,
        location_country: Option<&str>,
        location_state: Option<&str>,
        location_city: Option<&str>,
        fraction_count: i32,
    ) -> Result<Asset, AppError> {
        let asset = sqlx::query_as::<_, Asset>(
            r#"
            INSERT INTO assets (
                asset_type, title, description, valuation,
                location_country, location_state, location_city,
                fraction_count, available_fractions, verification_status,
                created_at, updated_at
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
            RETURNING *
            "#,
        )
        .bind(asset_type.to_string())
        .bind(title)
        .bind(description)
        .bind(valuation)
        .bind(location_country)
        .bind(location_state)
        .bind(location_city)
        .bind(fraction_count)
        .bind(fraction_count) // Initially all fractions are available
        .bind(VerificationStatus::Pending.to_string())
        .bind(Utc::now())
        .bind(Utc::now())
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(asset)
    }

    /// Find asset by ID
    pub async fn find_by_id(&self, id: Uuid) -> Result<Option<Asset>, AppError> {
        let asset = sqlx::query_as::<_, Asset>(
            r#"
            SELECT * FROM assets WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(asset)
    }

    /// Update asset
    pub async fn update(
        &self,
        id: Uuid,
        title: Option<&str>,
        description: Option<&str>,
        valuation: Option<Decimal>,
        verification_status: Option<VerificationStatus>,
        ownership_contract_address: Option<&str>,
        ownership_chain: Option<&str>,
        spv_entity_id: Option<&str>,
    ) -> Result<Asset, AppError> {
        // Build dynamic query based on provided fields
        let mut query = String::from("UPDATE assets SET updated_at = $1");
        let mut param_count = 2;
        
        if title.is_some() {
            query.push_str(&format!(", title = ${}", param_count));
            param_count += 1;
        }
        if description.is_some() {
            query.push_str(&format!(", description = ${}", param_count));
            param_count += 1;
        }
        if valuation.is_some() {
            query.push_str(&format!(", valuation = ${}", param_count));
            param_count += 1;
        }
        if verification_status.is_some() {
            query.push_str(&format!(", verification_status = ${}", param_count));
            param_count += 1;
        }
        if ownership_contract_address.is_some() {
            query.push_str(&format!(", ownership_contract_address = ${}", param_count));
            param_count += 1;
        }
        if ownership_chain.is_some() {
            query.push_str(&format!(", ownership_chain = ${}", param_count));
            param_count += 1;
        }
        if spv_entity_id.is_some() {
            query.push_str(&format!(", spv_entity_id = ${}", param_count));
            param_count += 1;
        }
        
        query.push_str(&format!(" WHERE id = ${} RETURNING *", param_count));

        let mut query_builder = sqlx::query_as::<_, Asset>(&query)
            .bind(Utc::now())
            .bind(id);

        if let Some(t) = title {
            query_builder = query_builder.bind(t);
        }
        if let Some(d) = description {
            query_builder = query_builder.bind(d);
        }
        if let Some(v) = valuation {
            query_builder = query_builder.bind(v);
        }
        if let Some(vs) = verification_status {
            query_builder = query_builder.bind(vs.to_string());
        }
        if let Some(oca) = ownership_contract_address {
            query_builder = query_builder.bind(oca);
        }
        if let Some(oc) = ownership_chain {
            query_builder = query_builder.bind(oc);
        }
        if let Some(spv) = spv_entity_id {
            query_builder = query_builder.bind(spv);
        }

        let asset = query_builder
            .fetch_one(&self.pool)
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(asset)
    }

    /// Update available fractions
    pub async fn update_available_fractions(
        &self,
        id: Uuid,
        available_fractions: i32,
    ) -> Result<Asset, AppError> {
        let asset = sqlx::query_as::<_, Asset>(
            r#"
            UPDATE assets
            SET available_fractions = $1, updated_at = $2
            WHERE id = $3
            RETURNING *
            "#,
        )
        .bind(available_fractions)
        .bind(Utc::now())
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(asset)
    }

    /// Decrease available fractions (for purchases)
    pub async fn decrease_available_fractions(
        &self,
        id: Uuid,
        count: i32,
    ) -> Result<Asset, AppError> {
        let asset = sqlx::query_as::<_, Asset>(
            r#"
            UPDATE assets
            SET available_fractions = available_fractions - $1, updated_at = $2
            WHERE id = $3 AND available_fractions >= $1
            RETURNING *
            "#,
        )
        .bind(count)
        .bind(Utc::now())
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(asset)
    }

    /// Search assets with filters and full-text search
    /// 
    /// Supports:
    /// - Filtering by asset type, verification status, valuation range, location
    /// - Full-text search on title and description using PostgreSQL
    /// - Pagination with limit and offset
    /// - Sorting by various fields (created_at, valuation, title, etc.)
    /// 
    /// Requirements: Asset discovery
    pub async fn search(&self, filters: AssetFilters) -> Result<Vec<Asset>, AppError> {
        use crate::models::asset::{AssetSortField, SortOrder};
        
        let mut query = String::from("SELECT * FROM assets WHERE 1=1");
        let mut bind_params: Vec<String> = Vec::new();
        let mut param_count = 1;

        // Filter by asset type
        if let Some(asset_type) = &filters.asset_type {
            bind_params.push(asset_type.to_string());
            query.push_str(&format!(" AND asset_type = ${}", param_count));
            param_count += 1;
        }

        // Filter by verification status
        if let Some(status) = &filters.verification_status {
            bind_params.push(status.to_string());
            query.push_str(&format!(" AND verification_status = ${}", param_count));
            param_count += 1;
        }

        // Filter by minimum valuation
        if let Some(min_val) = filters.min_valuation {
            bind_params.push(min_val.to_string());
            query.push_str(&format!(" AND valuation >= ${}", param_count));
            param_count += 1;
        }

        // Filter by maximum valuation
        if let Some(max_val) = filters.max_valuation {
            bind_params.push(max_val.to_string());
            query.push_str(&format!(" AND valuation <= ${}", param_count));
            param_count += 1;
        }

        // Filter by location country
        if let Some(country) = &filters.location_country {
            bind_params.push(country.clone());
            query.push_str(&format!(" AND location_country = ${}", param_count));
            param_count += 1;
        }

        // Filter by location state
        if let Some(state) = &filters.location_state {
            bind_params.push(state.clone());
            query.push_str(&format!(" AND location_state = ${}", param_count));
            param_count += 1;
        }

        // Filter by location city
        if let Some(city) = &filters.location_city {
            bind_params.push(city.clone());
            query.push_str(&format!(" AND location_city = ${}", param_count));
            param_count += 1;
        }

        // Filter by available fractions
        if filters.has_available_fractions == Some(true) {
            query.push_str(" AND available_fractions > 0");
        }

        // Filter by published status
        if filters.published_only == Some(true) {
            query.push_str(" AND published = true");
        }

        // Full-text search on title and description
        // Using PostgreSQL's ILIKE for case-insensitive pattern matching
        // For production, consider using PostgreSQL full-text search (tsvector/tsquery)
        if let Some(search_query) = &filters.search_query {
            if !search_query.trim().is_empty() {
                let search_pattern = format!("%{}%", search_query.trim());
                bind_params.push(search_pattern.clone());
                query.push_str(&format!(
                    " AND (title ILIKE ${} OR description ILIKE ${})",
                    param_count, param_count
                ));
                param_count += 1;
            }
        }

        // Sorting
        let sort_field = filters.sort_by.unwrap_or(AssetSortField::CreatedAt);
        let sort_order = filters.sort_order.unwrap_or(SortOrder::Desc);
        query.push_str(&format!(
            " ORDER BY {} {}",
            sort_field.as_sql_column(),
            sort_order.as_sql()
        ));

        // Pagination
        let limit = filters.limit.unwrap_or(20);
        let offset = filters.offset.unwrap_or(0);
        
        bind_params.push(limit.to_string());
        query.push_str(&format!(" LIMIT ${}", param_count));
        param_count += 1;
        
        bind_params.push(offset.to_string());
        query.push_str(&format!(" OFFSET ${}", param_count));

        // Build and execute query
        let mut query_builder = sqlx::query_as::<_, Asset>(&query);
        
        for param in bind_params {
            query_builder = query_builder.bind(param);
        }

        let assets = query_builder
            .fetch_all(&self.pool)
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(assets)
    }

    /// Count assets matching the given filters
    /// 
    /// Used for pagination to determine total number of results
    pub async fn count_filtered(&self, filters: &AssetFilters) -> Result<i64, AppError> {
        let mut query = String::from("SELECT COUNT(*) FROM assets WHERE 1=1");
        let mut bind_params: Vec<String> = Vec::new();
        let mut param_count = 1;

        // Apply same filters as search (excluding pagination and sorting)
        if let Some(asset_type) = &filters.asset_type {
            bind_params.push(asset_type.to_string());
            query.push_str(&format!(" AND asset_type = ${}", param_count));
            param_count += 1;
        }

        if let Some(status) = &filters.verification_status {
            bind_params.push(status.to_string());
            query.push_str(&format!(" AND verification_status = ${}", param_count));
            param_count += 1;
        }

        if let Some(min_val) = filters.min_valuation {
            bind_params.push(min_val.to_string());
            query.push_str(&format!(" AND valuation >= ${}", param_count));
            param_count += 1;
        }

        if let Some(max_val) = filters.max_valuation {
            bind_params.push(max_val.to_string());
            query.push_str(&format!(" AND valuation <= ${}", param_count));
            param_count += 1;
        }

        if let Some(country) = &filters.location_country {
            bind_params.push(country.clone());
            query.push_str(&format!(" AND location_country = ${}", param_count));
            param_count += 1;
        }

        if let Some(state) = &filters.location_state {
            bind_params.push(state.clone());
            query.push_str(&format!(" AND location_state = ${}", param_count));
            param_count += 1;
        }

        if let Some(city) = &filters.location_city {
            bind_params.push(city.clone());
            query.push_str(&format!(" AND location_city = ${}", param_count));
            param_count += 1;
        }

        if filters.has_available_fractions == Some(true) {
            query.push_str(" AND available_fractions > 0");
        }

        if filters.published_only == Some(true) {
            query.push_str(" AND published = true");
        }

        if let Some(search_query) = &filters.search_query {
            if !search_query.trim().is_empty() {
                let search_pattern = format!("%{}%", search_query.trim());
                bind_params.push(search_pattern.clone());
                query.push_str(&format!(
                    " AND (title ILIKE ${} OR description ILIKE ${})",
                    param_count, param_count
                ));
                param_count += 1;
            }
        }

        // Build and execute query
        let mut query_builder = sqlx::query_as::<_, (i64,)>(&query);
        
        for param in bind_params {
            query_builder = query_builder.bind(param);
        }

        let (count,) = query_builder
            .fetch_one(&self.pool)
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(count)
    }

    /// List all assets with pagination
    pub async fn list(
        &self,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Asset>, AppError> {
        let assets = sqlx::query_as::<_, Asset>(
            r#"
            SELECT * FROM assets
            ORDER BY created_at DESC
            LIMIT $1 OFFSET $2
            "#,
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(assets)
    }

    /// Count total assets
    pub async fn count(&self) -> Result<i64, AppError> {
        let count: (i64,) = sqlx::query_as(
            r#"
            SELECT COUNT(*) FROM assets
            "#,
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(count.0)
    }

    /// Delete asset
    pub async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        sqlx::query(
            r#"
            DELETE FROM assets WHERE id = $1
            "#,
        )
        .bind(id)
        .execute(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(())
    }

    /// Set listing fee amount for an asset
    /// 
    /// Requirements 1.6: Store calculated listing fee
    pub async fn set_listing_fee(
        &self,
        id: Uuid,
        fee_amount: Decimal,
    ) -> Result<Asset, AppError> {
        let asset = sqlx::query_as::<_, Asset>(
            r#"
            UPDATE assets
            SET listing_fee_amount = $1, updated_at = $2
            WHERE id = $3
            RETURNING *
            "#,
        )
        .bind(fee_amount)
        .bind(Utc::now())
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(asset)
    }

    /// Mark listing fee as paid
    /// 
    /// Requirements 1.7: Record listing fee payment
    pub async fn mark_listing_fee_paid(
        &self,
        id: Uuid,
    ) -> Result<Asset, AppError> {
        let asset = sqlx::query_as::<_, Asset>(
            r#"
            UPDATE assets
            SET listing_fee_paid = true, listing_fee_paid_at = $1, updated_at = $2
            WHERE id = $3
            RETURNING *
            "#,
        )
        .bind(Utc::now())
        .bind(Utc::now())
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(asset)
    }

    /// Publish asset to marketplace
    /// 
    /// Requirements 1.7: Publish listing after payment confirmation
    pub async fn publish_asset(
        &self,
        id: Uuid,
    ) -> Result<Asset, AppError> {
        let asset = sqlx::query_as::<_, Asset>(
            r#"
            UPDATE assets
            SET published = true, published_at = $1, updated_at = $2
            WHERE id = $3
            RETURNING *
            "#,
        )
        .bind(Utc::now())
        .bind(Utc::now())
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(asset)
    }

    /// Get assets awaiting listing fee payment
    pub async fn get_awaiting_fee_payment(&self) -> Result<Vec<Asset>, AppError> {
        let assets = sqlx::query_as::<_, Asset>(
            r#"
            SELECT * FROM assets
            WHERE listing_fee_paid = false
            AND listing_fee_amount IS NOT NULL
            ORDER BY created_at ASC
            "#,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(assets)
    }

    /// Get published assets
    pub async fn get_published(&self, limit: i64, offset: i64) -> Result<Vec<Asset>, AppError> {
        let assets = sqlx::query_as::<_, Asset>(
            r#"
            SELECT * FROM assets
            WHERE published = true
            ORDER BY published_at DESC
            LIMIT $1 OFFSET $2
            "#,
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(assets)
    }

    /// Check if fractions are available for purchase (not locked)
    /// 
    /// This method checks if the requested number of fractions can be purchased
    /// by verifying that enough fractions are available and not currently locked
    /// by other pending payments.
    /// 
    /// # Arguments
    /// * `asset_id` - The asset ID
    /// * `fraction_count` - Number of fractions to check
    /// 
    /// # Returns
    /// * `Result<bool, AppError>` - True if fractions are available, false otherwise
    /// 
    /// # Requirements
    /// * Validates: Requirements 3.9 (Check lock status before generating payment address)
    /// 
    /// # Property
    /// * **Property 17: Double-Spend Prevention** - Checks that fractions are not
    ///   locked by other pending payments before allowing purchase
    pub async fn check_fractions_available(
        &self,
        asset_id: Uuid,
        fraction_count: i32,
    ) -> Result<bool, AppError> {
        // Get the asset to check available fractions
        let asset = self
            .find_by_id(asset_id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Asset {} not found", asset_id)))?;

        // Check if requested fractions exceed available fractions
        if fraction_count > asset.available_fractions {
            return Ok(false);
        }

        // Count currently locked fractions for this asset
        let locked_count: (i64,) = sqlx::query_as(
            r#"
            SELECT COALESCE(SUM(fraction_count), 0)
            FROM payments
            WHERE asset_id = $1
            AND fractions_locked = true
            AND status IN ('PENDING', 'DETECTED', 'CONFIRMING')
            "#,
        )
        .bind(asset_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        let locked_fractions = locked_count.0 as i32;

        // Calculate truly available fractions (available - locked)
        let truly_available = asset.available_fractions - locked_fractions;

        Ok(fraction_count <= truly_available)
    }

    /// Get count of locked fractions for an asset
    /// 
    /// Returns the total number of fractions currently locked by pending payments.
    /// 
    /// # Arguments
    /// * `asset_id` - The asset ID
    /// 
    /// # Returns
    /// * `Result<i32, AppError>` - Number of locked fractions or error
    pub async fn get_locked_fractions_count(
        &self,
        asset_id: Uuid,
    ) -> Result<i32, AppError> {
        let locked_count: (i64,) = sqlx::query_as(
            r#"
            SELECT COALESCE(SUM(fraction_count), 0)
            FROM payments
            WHERE asset_id = $1
            AND fractions_locked = true
            AND status IN ('PENDING', 'DETECTED', 'CONFIRMING')
            "#,
        )
        .bind(asset_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(locked_count.0 as i32)
    }

    /// Get asset by ID (alias for find_by_id that returns error if not found)
    pub async fn get_asset(&self, id: Uuid) -> Result<Asset, AppError> {
        self.find_by_id(id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Asset with id {} not found", id)))
    }
}
