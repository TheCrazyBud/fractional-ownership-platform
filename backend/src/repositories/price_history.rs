use crate::error::AppError;
use crate::models::price_history::{
    CreatePriceHistory, PriceHistory, PriceHistoryQuery, PriceStatistics,
};
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use sqlx::{PgPool, QueryBuilder};
use tracing::{debug, info};
use uuid::Uuid;

/// Repository for price history database operations
/// 
/// Provides functions to store and retrieve oracle price queries for audit trail.
/// 
/// # Requirements
/// * Validates: Requirements 10.7 (Maintain price history for audit and dispute resolution)
pub struct PriceHistoryRepository {
    pool: PgPool,
}

impl PriceHistoryRepository {
    /// Create a new PriceHistoryRepository
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Store a single price query in the history
    ///
    /// # Arguments
    /// * `create_price` - Price history data to store
    ///
    /// # Returns
    /// * `Result<PriceHistory, AppError>` - Created price history record or error
    ///
    /// # Requirements
    /// * Validates: Requirements 10.7 (Store all oracle queries)
    pub async fn create(&self, create_price: CreatePriceHistory) -> Result<PriceHistory, AppError> {
        debug!(
            "Storing price history: {} from {} at ${}",
            create_price.currency_pair, create_price.source, create_price.price
        );

        let queried_at = create_price.queried_at.unwrap_or_else(Utc::now);

        let record = sqlx::query_as::<_, PriceHistory>(
            r#"
            INSERT INTO price_history (
                currency_pair,
                price,
                source,
                queried_at,
                aggregation_id,
                median_price,
                divergence_percentage,
                requires_manual_review,
                payment_id,
                metadata
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
            RETURNING *
            "#,
        )
        .bind(&create_price.currency_pair)
        .bind(&create_price.price)
        .bind(&create_price.source)
        .bind(&queried_at)
        .bind(&create_price.aggregation_id)
        .bind(&create_price.median_price)
        .bind(&create_price.divergence_percentage)
        .bind(&create_price.requires_manual_review)
        .bind(&create_price.payment_id)
        .bind(&create_price.metadata)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| {
            AppError::DatabaseError(format!("Failed to create price history record: {}", e))
        })?;

        info!(
            "Stored price history record: {} from {} at ${}",
            record.currency_pair, record.source, record.price
        );

        Ok(record)
    }

    /// Store multiple price queries in a single transaction (for aggregated queries)
    ///
    /// # Arguments
    /// * `prices` - Vector of price history data to store
    ///
    /// # Returns
    /// * `Result<Vec<PriceHistory>, AppError>` - Created price history records or error
    ///
    /// # Requirements
    /// * Validates: Requirements 10.7 (Store all oracle queries)
    pub async fn create_batch(
        &self,
        prices: Vec<CreatePriceHistory>,
    ) -> Result<Vec<PriceHistory>, AppError> {
        if prices.is_empty() {
            return Ok(Vec::new());
        }

        debug!("Storing batch of {} price history records", prices.len());

        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|e| AppError::DatabaseError(format!("Failed to begin transaction: {}", e)))?;

        let mut records = Vec::new();

        for create_price in prices {
            let queried_at = create_price.queried_at.unwrap_or_else(Utc::now);

            let record = sqlx::query_as::<_, PriceHistory>(
                r#"
                INSERT INTO price_history (
                    currency_pair,
                    price,
                    source,
                    queried_at,
                    aggregation_id,
                    median_price,
                    divergence_percentage,
                    requires_manual_review,
                    payment_id,
                    metadata
                )
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
                RETURNING *
                "#,
            )
            .bind(&create_price.currency_pair)
            .bind(&create_price.price)
            .bind(&create_price.source)
            .bind(&queried_at)
            .bind(&create_price.aggregation_id)
            .bind(&create_price.median_price)
            .bind(&create_price.divergence_percentage)
            .bind(&create_price.requires_manual_review)
            .bind(&create_price.payment_id)
            .bind(&create_price.metadata)
            .fetch_one(&mut *tx)
            .await
            .map_err(|e| {
                AppError::DatabaseError(format!("Failed to create price history record: {}", e))
            })?;

            records.push(record);
        }

        tx.commit()
            .await
            .map_err(|e| AppError::DatabaseError(format!("Failed to commit transaction: {}", e)))?;

        info!("Stored batch of {} price history records", records.len());

        Ok(records)
    }

    /// Retrieve price history records with optional filters
    ///
    /// # Arguments
    /// * `query` - Query parameters for filtering
    ///
    /// # Returns
    /// * `Result<Vec<PriceHistory>, AppError>` - Matching price history records or error
    ///
    /// # Requirements
    /// * Validates: Requirements 10.7 (Retrieval functions for audits)
    pub async fn find(&self, query: PriceHistoryQuery) -> Result<Vec<PriceHistory>, AppError> {
        debug!("Querying price history with filters: {:?}", query);

        let mut query_builder = QueryBuilder::new("SELECT * FROM price_history WHERE 1=1");

        if let Some(currency_pair) = &query.currency_pair {
            query_builder.push(" AND currency_pair = ");
            query_builder.push_bind(currency_pair);
        }

        if let Some(source) = &query.source {
            query_builder.push(" AND source = ");
            query_builder.push_bind(source);
        }

        if let Some(aggregation_id) = &query.aggregation_id {
            query_builder.push(" AND aggregation_id = ");
            query_builder.push_bind(aggregation_id);
        }

        if let Some(payment_id) = &query.payment_id {
            query_builder.push(" AND payment_id = ");
            query_builder.push_bind(payment_id);
        }

        if let Some(requires_manual_review) = query.requires_manual_review {
            query_builder.push(" AND requires_manual_review = ");
            query_builder.push_bind(requires_manual_review);
        }

        if let Some(start_date) = query.start_date {
            query_builder.push(" AND queried_at >= ");
            query_builder.push_bind(start_date);
        }

        if let Some(end_date) = query.end_date {
            query_builder.push(" AND queried_at <= ");
            query_builder.push_bind(end_date);
        }

        query_builder.push(" ORDER BY queried_at DESC");

        if let Some(limit) = query.limit {
            query_builder.push(" LIMIT ");
            query_builder.push_bind(limit);
        }

        if let Some(offset) = query.offset {
            query_builder.push(" OFFSET ");
            query_builder.push_bind(offset);
        }

        let records = query_builder
            .build_query_as::<PriceHistory>()
            .fetch_all(&self.pool)
            .await
            .map_err(|e| {
                AppError::DatabaseError(format!("Failed to query price history: {}", e))
            })?;

        debug!("Found {} price history records", records.len());

        Ok(records)
    }

    /// Get a single price history record by ID
    ///
    /// # Arguments
    /// * `id` - Price history record ID
    ///
    /// # Returns
    /// * `Result<Option<PriceHistory>, AppError>` - Price history record or None if not found
    pub async fn find_by_id(&self, id: Uuid) -> Result<Option<PriceHistory>, AppError> {
        debug!("Finding price history record by ID: {}", id);

        let record = sqlx::query_as::<_, PriceHistory>(
            "SELECT * FROM price_history WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| {
            AppError::DatabaseError(format!("Failed to find price history record: {}", e))
        })?;

        Ok(record)
    }

    /// Get all price records for a specific aggregation
    ///
    /// # Arguments
    /// * `aggregation_id` - Aggregation ID to filter by
    ///
    /// # Returns
    /// * `Result<Vec<PriceHistory>, AppError>` - Price history records for the aggregation
    ///
    /// # Requirements
    /// * Validates: Requirements 10.7 (Retrieval functions for audits)
    pub async fn find_by_aggregation(
        &self,
        aggregation_id: Uuid,
    ) -> Result<Vec<PriceHistory>, AppError> {
        debug!(
            "Finding price history records for aggregation: {}",
            aggregation_id
        );

        let records = sqlx::query_as::<_, PriceHistory>(
            "SELECT * FROM price_history WHERE aggregation_id = $1 ORDER BY queried_at DESC",
        )
        .bind(aggregation_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| {
            AppError::DatabaseError(format!("Failed to find price history records: {}", e))
        })?;

        debug!(
            "Found {} price history records for aggregation",
            records.len()
        );

        Ok(records)
    }

    /// Get all price records for a specific payment
    ///
    /// # Arguments
    /// * `payment_id` - Payment ID to filter by
    ///
    /// # Returns
    /// * `Result<Vec<PriceHistory>, AppError>` - Price history records for the payment
    ///
    /// # Requirements
    /// * Validates: Requirements 10.7 (Retrieval functions for audits)
    pub async fn find_by_payment(
        &self,
        payment_id: &str,
    ) -> Result<Vec<PriceHistory>, AppError> {
        debug!("Finding price history records for payment: {}", payment_id);

        let records = sqlx::query_as::<_, PriceHistory>(
            "SELECT * FROM price_history WHERE payment_id = $1 ORDER BY queried_at DESC",
        )
        .bind(payment_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| {
            AppError::DatabaseError(format!("Failed to find price history records: {}", e))
        })?;

        debug!(
            "Found {} price history records for payment",
            records.len()
        );

        Ok(records)
    }

    /// Get price records requiring manual review
    ///
    /// # Arguments
    /// * `limit` - Maximum number of records to return
    ///
    /// # Returns
    /// * `Result<Vec<PriceHistory>, AppError>` - Price history records requiring review
    ///
    /// # Requirements
    /// * Validates: Requirements 10.4 (Flag for manual review when divergence > 5%)
    pub async fn find_requiring_review(
        &self,
        limit: Option<i64>,
    ) -> Result<Vec<PriceHistory>, AppError> {
        debug!("Finding price history records requiring manual review");

        let limit = limit.unwrap_or(100);

        let records = sqlx::query_as::<_, PriceHistory>(
            r#"
            SELECT * FROM price_history 
            WHERE requires_manual_review = true 
            ORDER BY queried_at DESC 
            LIMIT $1
            "#,
        )
        .bind(limit)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| {
            AppError::DatabaseError(format!("Failed to find price history records: {}", e))
        })?;

        debug!(
            "Found {} price history records requiring review",
            records.len()
        );

        Ok(records)
    }

    /// Get price statistics for a currency pair over a time period
    ///
    /// # Arguments
    /// * `currency_pair` - Currency pair to analyze
    /// * `start_date` - Start of the period
    /// * `end_date` - End of the period
    ///
    /// # Returns
    /// * `Result<Option<PriceStatistics>, AppError>` - Price statistics or None if no data
    ///
    /// # Requirements
    /// * Validates: Requirements 10.7 (Retrieval functions for audits)
    pub async fn get_statistics(
        &self,
        currency_pair: &str,
        start_date: DateTime<Utc>,
        end_date: DateTime<Utc>,
    ) -> Result<Option<PriceStatistics>, AppError> {
        debug!(
            "Calculating price statistics for {} from {} to {}",
            currency_pair, start_date, end_date
        );

        #[derive(sqlx::FromRow)]
        struct StatsRow {
            avg_price: Decimal,
            min_price: Decimal,
            max_price: Decimal,
            count: i64,
        }

        let result = sqlx::query_as::<_, StatsRow>(
            r#"
            SELECT 
                AVG(price) as avg_price,
                MIN(price) as min_price,
                MAX(price) as max_price,
                COUNT(*) as count
            FROM price_history
            WHERE currency_pair = $1
              AND queried_at >= $2
              AND queried_at <= $3
            "#,
        )
        .bind(currency_pair)
        .bind(start_date)
        .bind(end_date)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| {
            AppError::DatabaseError(format!("Failed to calculate price statistics: {}", e))
        })?;

        if let Some(row) = result {
            if row.count == 0 {
                return Ok(None);
            }

            Ok(Some(PriceStatistics {
                currency_pair: currency_pair.to_string(),
                average_price: row.avg_price,
                min_price: row.min_price,
                max_price: row.max_price,
                query_count: row.count,
                period_start: start_date,
                period_end: end_date,
            }))
        } else {
            Ok(None)
        }
    }

    /// Get the most recent price for a currency pair from a specific source
    ///
    /// # Arguments
    /// * `currency_pair` - Currency pair to query
    /// * `source` - Oracle source to filter by
    ///
    /// # Returns
    /// * `Result<Option<PriceHistory>, AppError>` - Most recent price record or None
    pub async fn get_latest_price(
        &self,
        currency_pair: &str,
        source: Option<&str>,
    ) -> Result<Option<PriceHistory>, AppError> {
        debug!(
            "Getting latest price for {} from source: {:?}",
            currency_pair, source
        );

        let record = if let Some(src) = source {
            sqlx::query_as::<_, PriceHistory>(
                r#"
                SELECT * FROM price_history 
                WHERE currency_pair = $1 AND source = $2
                ORDER BY queried_at DESC 
                LIMIT 1
                "#,
            )
            .bind(currency_pair)
            .bind(src)
            .fetch_optional(&self.pool)
            .await
        } else {
            sqlx::query_as::<_, PriceHistory>(
                r#"
                SELECT * FROM price_history 
                WHERE currency_pair = $1
                ORDER BY queried_at DESC 
                LIMIT 1
                "#,
            )
            .bind(currency_pair)
            .fetch_optional(&self.pool)
            .await
        }
        .map_err(|e| {
            AppError::DatabaseError(format!("Failed to get latest price: {}", e))
        })?;

        Ok(record)
    }

    /// Delete old price history records (for data retention policies)
    ///
    /// # Arguments
    /// * `before_date` - Delete records older than this date
    ///
    /// # Returns
    /// * `Result<u64, AppError>` - Number of records deleted
    pub async fn delete_old_records(
        &self,
        before_date: DateTime<Utc>,
    ) -> Result<u64, AppError> {
        debug!("Deleting price history records older than {}", before_date);

        let result = sqlx::query("DELETE FROM price_history WHERE queried_at < $1")
            .bind(before_date)
            .execute(&self.pool)
            .await
            .map_err(|e| {
                AppError::DatabaseError(format!("Failed to delete old price history records: {}", e))
            })?;

        let deleted_count = result.rows_affected();
        info!("Deleted {} old price history records", deleted_count);

        Ok(deleted_count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    // Note: These tests require a test database connection
    // Run with: cargo test --features test-db

    #[tokio::test]
    #[ignore] // Requires database connection
    async fn test_create_price_history() {
        // This test would require a test database setup
        // Implementation would create a test record and verify it was stored
    }

    #[tokio::test]
    #[ignore] // Requires database connection
    async fn test_create_batch() {
        // Test batch insertion of multiple price records
    }

    #[tokio::test]
    #[ignore] // Requires database connection
    async fn test_find_with_filters() {
        // Test querying with various filters
    }

    #[tokio::test]
    #[ignore] // Requires database connection
    async fn test_find_by_aggregation() {
        // Test retrieving all prices for an aggregation
    }

    #[tokio::test]
    #[ignore] // Requires database connection
    async fn test_get_statistics() {
        // Test calculating price statistics
    }
}
