use crate::error::AppError;
use crate::models::market::{MarketOrder, OrderStatus};
use sqlx::PgPool;
use uuid::Uuid;

/// Repository for market order database operations
/// Requirements: 5.1, 5.2
pub struct MarketRepository {
    pool: PgPool,
}

impl MarketRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Create a new market order
    pub async fn create_order(
        &self,
        order_id: i64,
        seller_address: &str,
        asset_id: Uuid,
        mint: &str,
        escrow_account: &str,
        amount: i64,
        price_per_token: i64,
        payment_token: &str,
        on_chain_order_address: &str,
    ) -> Result<MarketOrder, AppError> {
        let order = sqlx::query_as::<_, MarketOrder>(
            r#"
            INSERT INTO market_orders (
                order_id,
                seller_address,
                asset_id,
                mint,
                escrow_account,
                amount,
                price_per_token,
                payment_token,
                status,
                on_chain_order_address
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
            RETURNING *
            "#,
        )
        .bind(order_id)
        .bind(seller_address)
        .bind(asset_id)
        .bind(mint)
        .bind(escrow_account)
        .bind(amount)
        .bind(price_per_token)
        .bind(payment_token)
        .bind(OrderStatus::Active)
        .bind(on_chain_order_address)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(order)
    }

    /// Get order by ID
    pub async fn get_order(&self, id: Uuid) -> Result<Option<MarketOrder>, AppError> {
        let order = sqlx::query_as::<_, MarketOrder>(
            r#"
            SELECT * FROM market_orders
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(order)
    }

    /// Get order by on-chain address
    pub async fn get_order_by_on_chain_address(
        &self,
        on_chain_address: &str,
    ) -> Result<Option<MarketOrder>, AppError> {
        let order = sqlx::query_as::<_, MarketOrder>(
            r#"
            SELECT * FROM market_orders
            WHERE on_chain_order_address = $1
            "#,
        )
        .bind(on_chain_address)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(order)
    }

    /// Get next order ID for a seller
    pub async fn get_next_order_id(&self, seller_address: &str) -> Result<i64, AppError> {
        let result: Option<(i64,)> = sqlx::query_as(
            r#"
            SELECT COALESCE(MAX(order_id), 0) + 1
            FROM market_orders
            WHERE seller_address = $1
            "#,
        )
        .bind(seller_address)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(result.map(|(id,)| id).unwrap_or(1))
    }

    /// Get active orders for an asset
    pub async fn get_active_orders_for_asset(
        &self,
        asset_id: Uuid,
    ) -> Result<Vec<MarketOrder>, AppError> {
        let orders = sqlx::query_as::<_, MarketOrder>(
            r#"
            SELECT * FROM market_orders
            WHERE asset_id = $1 AND status = $2
            ORDER BY created_at DESC
            "#,
        )
        .bind(asset_id)
        .bind(OrderStatus::Active)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(orders)
    }

    /// Get orders by seller
    pub async fn get_orders_by_seller(
        &self,
        seller_address: &str,
    ) -> Result<Vec<MarketOrder>, AppError> {
        let orders = sqlx::query_as::<_, MarketOrder>(
            r#"
            SELECT * FROM market_orders
            WHERE seller_address = $1
            ORDER BY created_at DESC
            "#,
        )
        .bind(seller_address)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(orders)
    }

    /// Update order status
    pub async fn update_order_status(
        &self,
        id: Uuid,
        status: OrderStatus,
    ) -> Result<MarketOrder, AppError> {
        let order = sqlx::query_as::<_, MarketOrder>(
            r#"
            UPDATE market_orders
            SET status = $1,
                updated_at = NOW(),
                filled_at = CASE WHEN $1 = 'FILLED' THEN NOW() ELSE filled_at END,
                cancelled_at = CASE WHEN $1 = 'CANCELLED' THEN NOW() ELSE cancelled_at END
            WHERE id = $2
            RETURNING *
            "#,
        )
        .bind(status)
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(order)
    }
}
