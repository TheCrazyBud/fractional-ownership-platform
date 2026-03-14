use crate::error::AppError;
use crate::models::revenue::{CoOwnerDistribution, CoOwnerDistributionStatus, DistributionStatus, RevenueDistribution};
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use sqlx::PgPool;
use uuid::Uuid;

/// Repository for revenue distribution database operations
#[derive(Clone)]
pub struct RevenueRepository {
    pool: PgPool,
}

impl RevenueRepository {
    /// Create a new revenue repository
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Create a new revenue distribution
    pub async fn create(
        &self,
        asset_id: Uuid,
        distribution_period: &str,
        total_revenue: Decimal,
        total_fees: Decimal,
        distributable_amount: Decimal,
        distribution_token: &str,
    ) -> Result<RevenueDistribution, AppError> {
        let distribution = sqlx::query_as::<_, RevenueDistribution>(
            r#"
            INSERT INTO revenue_distributions (
                asset_id, distribution_period, total_revenue, total_fees,
                distributable_amount, distribution_token, status, created_at
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            RETURNING *
            "#,
        )
        .bind(asset_id)
        .bind(distribution_period)
        .bind(total_revenue)
        .bind(total_fees)
        .bind(distributable_amount)
        .bind(distribution_token)
        .bind(DistributionStatus::Pending.to_string())
        .bind(Utc::now())
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(distribution)
    }

    /// Find distribution by ID
    pub async fn find_by_id(&self, id: Uuid) -> Result<Option<RevenueDistribution>, AppError> {
        let distribution = sqlx::query_as::<_, RevenueDistribution>(
            r#"
            SELECT * FROM revenue_distributions WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(distribution)
    }

    /// Get distributions by asset
    pub async fn get_by_asset(&self, asset_id: Uuid) -> Result<Vec<RevenueDistribution>, AppError> {
        let distributions = sqlx::query_as::<_, RevenueDistribution>(
            r#"
            SELECT * FROM revenue_distributions
            WHERE asset_id = $1
            ORDER BY created_at DESC
            "#,
        )
        .bind(asset_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(distributions)
    }

    /// Get pending distributions
    pub async fn get_pending(&self) -> Result<Vec<RevenueDistribution>, AppError> {
        let distributions = sqlx::query_as::<_, RevenueDistribution>(
            r#"
            SELECT * FROM revenue_distributions
            WHERE status = 'PENDING'
            ORDER BY created_at ASC
            "#,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(distributions)
    }

    /// Update distribution status
    pub async fn update_status(
        &self,
        id: Uuid,
        status: DistributionStatus,
    ) -> Result<RevenueDistribution, AppError> {
        let distribution = sqlx::query_as::<_, RevenueDistribution>(
            r#"
            UPDATE revenue_distributions
            SET status = $1
            WHERE id = $2
            RETURNING *
            "#,
        )
        .bind(status.to_string())
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(distribution)
    }

    /// Mark distribution as completed
    pub async fn mark_completed(&self, id: Uuid) -> Result<RevenueDistribution, AppError> {
        let distribution = sqlx::query_as::<_, RevenueDistribution>(
            r#"
            UPDATE revenue_distributions
            SET status = $1, distributed_at = $2
            WHERE id = $3
            RETURNING *
            "#,
        )
        .bind(DistributionStatus::Completed.to_string())
        .bind(Utc::now())
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(distribution)
    }

    /// Get total revenue for an asset
    pub async fn get_total_revenue(&self, asset_id: Uuid) -> Result<Decimal, AppError> {
        let total: (Option<Decimal>,) = sqlx::query_as(
            r#"
            SELECT SUM(total_revenue) FROM revenue_distributions
            WHERE asset_id = $1 AND status = 'COMPLETED'
            "#,
        )
        .bind(asset_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(total.0.unwrap_or(Decimal::ZERO))
    }

    /// Get total distributed amount for an asset
    pub async fn get_total_distributed(&self, asset_id: Uuid) -> Result<Decimal, AppError> {
        let total: (Option<Decimal>,) = sqlx::query_as(
            r#"
            SELECT SUM(distributable_amount) FROM revenue_distributions
            WHERE asset_id = $1 AND status = 'COMPLETED'
            "#,
        )
        .bind(asset_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(total.0.unwrap_or(Decimal::ZERO))
    }

    /// List all distributions with pagination
    pub async fn list(
        &self,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<RevenueDistribution>, AppError> {
        let distributions = sqlx::query_as::<_, RevenueDistribution>(
            r#"
            SELECT * FROM revenue_distributions
            ORDER BY created_at DESC
            LIMIT $1 OFFSET $2
            "#,
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(distributions)
    }

    /// Create co-owner distribution records
    /// Requirements 8.2, 8.3: Store calculated distribution amounts for each co-owner
    pub async fn create_co_owner_distributions(
        &self,
        distribution_id: Uuid,
        distributions: Vec<(String, Decimal, Decimal)>, // (owner_address, ownership_percentage, amount)
    ) -> Result<Vec<CoOwnerDistribution>, AppError> {
        let mut created_distributions = Vec::new();

        for (owner_address, ownership_percentage, amount) in distributions {
            let co_owner_dist = sqlx::query_as::<_, CoOwnerDistribution>(
                r#"
                INSERT INTO co_owner_distributions (
                    distribution_id, owner_address, ownership_percentage,
                    distribution_amount, status, created_at, updated_at
                )
                VALUES ($1, $2, $3, $4, $5, $6, $7)
                RETURNING *
                "#,
            )
            .bind(distribution_id)
            .bind(&owner_address)
            .bind(ownership_percentage)
            .bind(amount)
            .bind(CoOwnerDistributionStatus::Pending.to_string())
            .bind(Utc::now())
            .bind(Utc::now())
            .fetch_one(&self.pool)
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;

            created_distributions.push(co_owner_dist);
        }

        Ok(created_distributions)
    }

    /// Get co-owner distributions for a revenue distribution
    pub async fn get_co_owner_distributions(
        &self,
        distribution_id: Uuid,
    ) -> Result<Vec<CoOwnerDistribution>, AppError> {
        let distributions = sqlx::query_as::<_, CoOwnerDistribution>(
            r#"
            SELECT * FROM co_owner_distributions
            WHERE distribution_id = $1
            ORDER BY distribution_amount DESC
            "#,
        )
        .bind(distribution_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(distributions)
    }

    /// Get co-owner distributions for an owner
    pub async fn get_owner_distributions(
        &self,
        owner_address: &str,
    ) -> Result<Vec<CoOwnerDistribution>, AppError> {
        let distributions = sqlx::query_as::<_, CoOwnerDistribution>(
            r#"
            SELECT * FROM co_owner_distributions
            WHERE owner_address = $1
            ORDER BY created_at DESC
            "#,
        )
        .bind(owner_address)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(distributions)
    }

    /// Update co-owner distribution status
    pub async fn update_co_owner_distribution_status(
        &self,
        id: Uuid,
        status: CoOwnerDistributionStatus,
        tx_hash: Option<String>,
    ) -> Result<CoOwnerDistribution, AppError> {
        let transferred_at = if matches!(status, CoOwnerDistributionStatus::Completed) {
            Some(Utc::now())
        } else {
            None
        };

        let distribution = sqlx::query_as::<_, CoOwnerDistribution>(
            r#"
            UPDATE co_owner_distributions
            SET status = $1, tx_hash = $2, transferred_at = $3, updated_at = $4
            WHERE id = $5
            RETURNING *
            "#,
        )
        .bind(status.to_string())
        .bind(tx_hash)
        .bind(transferred_at)
        .bind(Utc::now())
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(distribution)
    }

    /// Get co-owner distribution by ID
    pub async fn get_co_owner_distribution_by_id(
        &self,
        id: Uuid,
    ) -> Result<Option<CoOwnerDistribution>, AppError> {
        let distribution = sqlx::query_as::<_, CoOwnerDistribution>(
            r#"
            SELECT * FROM co_owner_distributions
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(distribution)
    }

    /// Get cumulative income for a co-owner across all assets
    /// 
    /// Requirements 16.5: Track cumulative income per asset
    /// 
    /// Returns the total amount received from completed distributions
    pub async fn get_cumulative_income_all_assets(
        &self,
        owner_address: &str,
    ) -> Result<Decimal, AppError> {
        let total: (Option<Decimal>,) = sqlx::query_as(
            r#"
            SELECT SUM(distribution_amount) 
            FROM co_owner_distributions
            WHERE owner_address = $1 AND status = 'COMPLETED'
            "#,
        )
        .bind(owner_address)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(total.0.unwrap_or(Decimal::ZERO))
    }

    /// Get cumulative income for a co-owner for a specific asset
    /// 
    /// Requirements 16.5: Track cumulative income per asset
    /// 
    /// Returns the total amount received from completed distributions for the asset
    pub async fn get_cumulative_income_by_asset(
        &self,
        owner_address: &str,
        asset_id: Uuid,
    ) -> Result<Decimal, AppError> {
        let total: (Option<Decimal>,) = sqlx::query_as(
            r#"
            SELECT SUM(cod.distribution_amount)
            FROM co_owner_distributions cod
            JOIN revenue_distributions rd ON cod.distribution_id = rd.id
            WHERE cod.owner_address = $1 
              AND rd.asset_id = $2 
              AND cod.status = 'COMPLETED'
            "#,
        )
        .bind(owner_address)
        .bind(asset_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(total.0.unwrap_or(Decimal::ZERO))
    }

    /// Get income tracking details for a co-owner by asset
    /// 
    /// Requirements 16.5: Track cumulative income per asset
    /// 
    /// Returns a list of (asset_id, cumulative_income) tuples
    pub async fn get_income_by_assets(
        &self,
        owner_address: &str,
    ) -> Result<Vec<(Uuid, Decimal)>, AppError> {
        let results = sqlx::query_as::<_, (Uuid, Option<Decimal>)>(
            r#"
            SELECT rd.asset_id, SUM(cod.distribution_amount) as total_income
            FROM co_owner_distributions cod
            JOIN revenue_distributions rd ON cod.distribution_id = rd.id
            WHERE cod.owner_address = $1 AND cod.status = 'COMPLETED'
            GROUP BY rd.asset_id
            ORDER BY total_income DESC
            "#,
        )
        .bind(owner_address)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        // Convert Option<Decimal> to Decimal, defaulting to ZERO
        let income_by_asset = results
            .into_iter()
            .map(|(asset_id, income)| (asset_id, income.unwrap_or(Decimal::ZERO)))
            .collect();

        Ok(income_by_asset)
    }

    /// Get detailed income history for a co-owner
    /// 
    /// Requirements 16.5: Track cumulative income per asset
    /// 
    /// Returns all completed distributions with timestamps
    pub async fn get_income_history(
        &self,
        owner_address: &str,
    ) -> Result<Vec<CoOwnerDistribution>, AppError> {
        let distributions = sqlx::query_as::<_, CoOwnerDistribution>(
            r#"
            SELECT * FROM co_owner_distributions
            WHERE owner_address = $1 AND status = 'COMPLETED'
            ORDER BY transferred_at DESC
            "#,
        )
        .bind(owner_address)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(distributions)
    }

    /// Get detailed income history for a co-owner for a specific asset
    /// 
    /// Requirements 16.5: Track cumulative income per asset
    /// 
    /// Returns all completed distributions for the asset with timestamps
    pub async fn get_income_history_by_asset(
        &self,
        owner_address: &str,
        asset_id: Uuid,
    ) -> Result<Vec<CoOwnerDistribution>, AppError> {
        let distributions = sqlx::query_as::<_, CoOwnerDistribution>(
            r#"
            SELECT cod.* 
            FROM co_owner_distributions cod
            JOIN revenue_distributions rd ON cod.distribution_id = rd.id
            WHERE cod.owner_address = $1 
              AND rd.asset_id = $2 
              AND cod.status = 'COMPLETED'
            ORDER BY cod.transferred_at DESC
            "#,
        )
        .bind(owner_address)
        .bind(asset_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(distributions)
    }
}
