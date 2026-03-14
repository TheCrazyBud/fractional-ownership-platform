use crate::error::AppError;
use crate::models::ownership::OwnershipRecord;
use chrono::Utc;
use rust_decimal::Decimal;
use sqlx::PgPool;
use uuid::Uuid;

/// Repository for ownership record database operations
#[derive(Clone)]
pub struct OwnershipRepository {
    pool: PgPool,
}

impl OwnershipRepository {
    /// Create a new ownership repository
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Create or update ownership record
    pub async fn upsert(
        &self,
        asset_id: Uuid,
        owner_address: &str,
        fraction_count: i32,
        ownership_percentage: Decimal,
    ) -> Result<OwnershipRecord, AppError> {
        let record = sqlx::query_as::<_, OwnershipRecord>(
            r#"
            INSERT INTO ownership_records (asset_id, owner_address, fraction_count, ownership_percentage, acquired_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6)
            ON CONFLICT (asset_id, owner_address)
            DO UPDATE SET
                fraction_count = ownership_records.fraction_count + EXCLUDED.fraction_count,
                ownership_percentage = ownership_records.ownership_percentage + EXCLUDED.ownership_percentage,
                updated_at = EXCLUDED.updated_at
            RETURNING *
            "#,
        )
        .bind(asset_id)
        .bind(owner_address)
        .bind(fraction_count)
        .bind(ownership_percentage)
        .bind(Utc::now())
        .bind(Utc::now())
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(record)
    }

    /// Find ownership record
    pub async fn find(
        &self,
        asset_id: Uuid,
        owner_address: &str,
    ) -> Result<Option<OwnershipRecord>, AppError> {
        let record = sqlx::query_as::<_, OwnershipRecord>(
            r#"
            SELECT * FROM ownership_records
            WHERE asset_id = $1 AND owner_address = $2
            "#,
        )
        .bind(asset_id)
        .bind(owner_address)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(record)
    }

    /// Get all ownership records for an asset
    pub async fn get_by_asset(&self, asset_id: Uuid) -> Result<Vec<OwnershipRecord>, AppError> {
        let records = sqlx::query_as::<_, OwnershipRecord>(
            r#"
            SELECT * FROM ownership_records
            WHERE asset_id = $1
            ORDER BY ownership_percentage DESC
            "#,
        )
        .bind(asset_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(records)
    }

    /// Get ownership records by asset (alias for get_by_asset)
    pub async fn get_ownership_by_asset(&self, asset_id: Uuid) -> Result<Vec<OwnershipRecord>, AppError> {
        self.get_by_asset(asset_id).await
    }

    /// Get all ownership records for an owner
    pub async fn get_by_owner(&self, owner_address: &str) -> Result<Vec<OwnershipRecord>, AppError> {
        let records = sqlx::query_as::<_, OwnershipRecord>(
            r#"
            SELECT * FROM ownership_records
            WHERE owner_address = $1
            ORDER BY acquired_at DESC
            "#,
        )
        .bind(owner_address)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(records)
    }

    /// Update ownership record
    pub async fn update(
        &self,
        asset_id: Uuid,
        owner_address: &str,
        fraction_count: i32,
        ownership_percentage: Decimal,
    ) -> Result<OwnershipRecord, AppError> {
        let record = sqlx::query_as::<_, OwnershipRecord>(
            r#"
            UPDATE ownership_records
            SET fraction_count = $1, ownership_percentage = $2, updated_at = $3
            WHERE asset_id = $4 AND owner_address = $5
            RETURNING *
            "#,
        )
        .bind(fraction_count)
        .bind(ownership_percentage)
        .bind(Utc::now())
        .bind(asset_id)
        .bind(owner_address)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(record)
    }

    /// Transfer ownership (decrease from one owner, increase to another)
    pub async fn transfer(
        &self,
        asset_id: Uuid,
        from_address: &str,
        to_address: &str,
        fraction_count: i32,
        ownership_percentage: Decimal,
    ) -> Result<(), AppError> {
        let mut tx = self.pool.begin().await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        // Decrease from sender
        sqlx::query(
            r#"
            UPDATE ownership_records
            SET fraction_count = fraction_count - $1,
                ownership_percentage = ownership_percentage - $2,
                updated_at = $3
            WHERE asset_id = $4 AND owner_address = $5
            "#,
        )
        .bind(fraction_count)
        .bind(ownership_percentage)
        .bind(Utc::now())
        .bind(asset_id)
        .bind(from_address)
        .execute(&mut *tx)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        // Increase to receiver (or create new record)
        sqlx::query(
            r#"
            INSERT INTO ownership_records (asset_id, owner_address, fraction_count, ownership_percentage, acquired_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6)
            ON CONFLICT (asset_id, owner_address)
            DO UPDATE SET
                fraction_count = ownership_records.fraction_count + EXCLUDED.fraction_count,
                ownership_percentage = ownership_records.ownership_percentage + EXCLUDED.ownership_percentage,
                updated_at = EXCLUDED.updated_at
            "#,
        )
        .bind(asset_id)
        .bind(to_address)
        .bind(fraction_count)
        .bind(ownership_percentage)
        .bind(Utc::now())
        .bind(Utc::now())
        .execute(&mut *tx)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        tx.commit().await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(())
    }

    /// Delete ownership record (when ownership goes to zero)
    pub async fn delete(
        &self,
        asset_id: Uuid,
        owner_address: &str,
    ) -> Result<(), AppError> {
        sqlx::query(
            r#"
            DELETE FROM ownership_records
            WHERE asset_id = $1 AND owner_address = $2
            "#,
        )
        .bind(asset_id)
        .bind(owner_address)
        .execute(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(())
    }

    /// Count co-owners for an asset
    pub async fn count_owners(&self, asset_id: Uuid) -> Result<i64, AppError> {
        let count: (i64,) = sqlx::query_as(
            r#"
            SELECT COUNT(*) FROM ownership_records
            WHERE asset_id = $1
            "#,
        )
        .bind(asset_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(count.0)
    }

    /// Recalculate ownership percentages for all co-owners of an asset
    /// This should be called after any ownership transfer to ensure percentages are accurate
    /// Requirements: 5.8 - DAO membership updates
    pub async fn recalculate_percentages(&self, asset_id: Uuid, total_fractions: i32) -> Result<(), AppError> {
        // Update all ownership records for this asset
        // Calculate percentage as (fraction_count / total_fractions) * 100
        sqlx::query(
            r#"
            UPDATE ownership_records
            SET ownership_percentage = (fraction_count::DECIMAL / $2::DECIMAL) * 100,
                updated_at = $3
            WHERE asset_id = $1
            "#,
        )
        .bind(asset_id)
        .bind(total_fractions)
        .bind(Utc::now())
        .execute(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(())
    }

    /// Update ownership after a trade (atomic operation)
    /// This transfers ownership from seller to buyer and recalculates percentages
    /// Requirements: 5.8 - DAO membership updates
    pub async fn update_after_trade(
        &self,
        asset_id: Uuid,
        seller_address: &str,
        buyer_address: &str,
        amount: i32,
        total_fractions: i32,
    ) -> Result<(), AppError> {
        // Start a transaction to ensure atomicity
        let mut tx = self.pool.begin().await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        // 1. Decrease seller's ownership
        let seller_result = sqlx::query_as::<_, OwnershipRecord>(
            r#"
            UPDATE ownership_records
            SET fraction_count = fraction_count - $1,
                updated_at = $2
            WHERE asset_id = $3 AND owner_address = $4
            RETURNING *
            "#,
        )
        .bind(amount)
        .bind(Utc::now())
        .bind(asset_id)
        .bind(seller_address)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| AppError::DatabaseError(format!("Failed to update seller ownership: {}", e)))?;

        // If seller's ownership goes to zero, delete the record
        if seller_result.fraction_count <= 0 {
            sqlx::query(
                r#"
                DELETE FROM ownership_records
                WHERE asset_id = $1 AND owner_address = $2
                "#,
            )
            .bind(asset_id)
            .bind(seller_address)
            .execute(&mut *tx)
            .await
            .map_err(|e| AppError::DatabaseError(format!("Failed to delete seller record: {}", e)))?;
        }

        // 2. Increase buyer's ownership (or create new record)
        sqlx::query(
            r#"
            INSERT INTO ownership_records (asset_id, owner_address, fraction_count, ownership_percentage, acquired_at, updated_at)
            VALUES ($1, $2, $3, 0, $4, $5)
            ON CONFLICT (asset_id, owner_address)
            DO UPDATE SET
                fraction_count = ownership_records.fraction_count + EXCLUDED.fraction_count,
                updated_at = EXCLUDED.updated_at
            "#,
        )
        .bind(asset_id)
        .bind(buyer_address)
        .bind(amount)
        .bind(Utc::now())
        .bind(Utc::now())
        .execute(&mut *tx)
        .await
        .map_err(|e| AppError::DatabaseError(format!("Failed to update buyer ownership: {}", e)))?;

        // 3. Recalculate ownership percentages for all co-owners
        sqlx::query(
            r#"
            UPDATE ownership_records
            SET ownership_percentage = (fraction_count::DECIMAL / $2::DECIMAL) * 100,
                updated_at = $3
            WHERE asset_id = $1
            "#,
        )
        .bind(asset_id)
        .bind(total_fractions)
        .bind(Utc::now())
        .execute(&mut *tx)
        .await
        .map_err(|e| AppError::DatabaseError(format!("Failed to recalculate percentages: {}", e)))?;

        // Commit the transaction
        tx.commit().await
            .map_err(|e| AppError::DatabaseError(format!("Failed to commit transaction: {}", e)))?;

        Ok(())
    }

    /// Get voting power for a co-owner (based on ownership percentage)
    /// Requirements: 5.8 - DAO membership updates (voting power calculation)
    pub async fn get_voting_power(
        &self,
        asset_id: Uuid,
        owner_address: &str,
    ) -> Result<Decimal, AppError> {
        let record = self.find(asset_id, owner_address).await?;
        
        match record {
            Some(r) => Ok(r.ownership_percentage),
            None => Ok(Decimal::ZERO),
        }
    }

    /// Get all co-owners with their voting power for an asset
    /// Requirements: 5.8 - DAO membership updates
    pub async fn get_dao_members(
        &self,
        asset_id: Uuid,
    ) -> Result<Vec<(String, Decimal)>, AppError> {
        let records = sqlx::query_as::<_, (String, Decimal)>(
            r#"
            SELECT owner_address, ownership_percentage
            FROM ownership_records
            WHERE asset_id = $1
            ORDER BY ownership_percentage DESC
            "#,
        )
        .bind(asset_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(records)
    }
}
