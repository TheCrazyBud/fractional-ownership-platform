use crate::error::AppError;
use crate::models::payment::{CryptoPrices, Payment, PaymentChain, PaymentStatus};
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use sqlx::PgPool;
use uuid::Uuid;

/// Repository for payment-related database operations
#[derive(Clone)]
pub struct PaymentRepository {
    pool: PgPool,
}

impl PaymentRepository {
    /// Create a new payment repository
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Get the database pool
    pub fn get_pool(&self) -> &PgPool {
        &self.pool
    }

    /// Create a new payment
    pub async fn create(
        &self,
        payment_id: &str,
        user_id: Uuid,
        asset_id: Uuid,
        payment_chain: PaymentChain,
        payment_address: &str,
        amount_required: Decimal,
        usd_value: Decimal,
        price_snapshot: &CryptoPrices,
        expires_at: DateTime<Utc>,
        fraction_count: i32,
    ) -> Result<Payment, AppError> {
        let payment = sqlx::query_as::<_, Payment>(
            r#"
            INSERT INTO payments (
                payment_id, user_id, asset_id, payment_chain, payment_address,
                amount_required, usd_value, status, price_snapshot,
                created_at, updated_at, expires_at, fraction_count, fractions_locked
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)
            RETURNING *
            "#,
        )
        .bind(payment_id)
        .bind(user_id)
        .bind(asset_id)
        .bind(payment_chain.to_string())
        .bind(payment_address)
        .bind(amount_required)
        .bind(usd_value)
        .bind(PaymentStatus::Pending.to_string())
        .bind(serde_json::to_value(price_snapshot).unwrap())
        .bind(Utc::now())
        .bind(Utc::now())
        .bind(expires_at)
        .bind(fraction_count)
        .bind(false) // fractions_locked starts as false, will be set to true after creation
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(payment)
    }

    /// Find payment by ID
    pub async fn find_by_id(&self, id: Uuid) -> Result<Option<Payment>, AppError> {
        let payment = sqlx::query_as::<_, Payment>(
            r#"
            SELECT * FROM payments WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(payment)
    }

    /// Find payment by payment_id
    pub async fn find_by_payment_id(&self, payment_id: &str) -> Result<Option<Payment>, AppError> {
        let payment = sqlx::query_as::<_, Payment>(
            r#"
            SELECT * FROM payments WHERE payment_id = $1
            "#,
        )
        .bind(payment_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(payment)
    }

    /// Find payment by transaction hash
    pub async fn find_by_tx_hash(&self, tx_hash: &str) -> Result<Option<Payment>, AppError> {
        let payment = sqlx::query_as::<_, Payment>(
            r#"
            SELECT * FROM payments WHERE tx_hash = $1
            "#,
        )
        .bind(tx_hash)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(payment)
    }

    /// Update payment status
    pub async fn update_status(
        &self,
        id: Uuid,
        status: PaymentStatus,
    ) -> Result<Payment, AppError> {
        let payment = sqlx::query_as::<_, Payment>(
            r#"
            UPDATE payments
            SET status = $1, updated_at = $2
            WHERE id = $3
            RETURNING *
            "#,
        )
        .bind(status.to_string())
        .bind(Utc::now())
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(payment)
    }

    /// Update payment with transaction details
    pub async fn update_transaction(
        &self,
        id: Uuid,
        tx_hash: &str,
        amount_paid: Decimal,
        confirmations: i32,
    ) -> Result<Payment, AppError> {
        let payment = sqlx::query_as::<_, Payment>(
            r#"
            UPDATE payments
            SET tx_hash = $1, amount_paid = $2, confirmations = $3,
                status = $4, updated_at = $5
            WHERE id = $6
            RETURNING *
            "#,
        )
        .bind(tx_hash)
        .bind(amount_paid)
        .bind(confirmations)
        .bind(PaymentStatus::Detected.to_string())
        .bind(Utc::now())
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(payment)
    }

    /// Update payment confirmations
    pub async fn update_confirmations(
        &self,
        id: Uuid,
        confirmations: i32,
        finality_reached: bool,
    ) -> Result<Payment, AppError> {
        let status = if finality_reached {
            PaymentStatus::Confirmed
        } else {
            PaymentStatus::Confirming
        };

        let payment = sqlx::query_as::<_, Payment>(
            r#"
            UPDATE payments
            SET confirmations = $1, finality_reached = $2, status = $3, updated_at = $4
            WHERE id = $5
            RETURNING *
            "#,
        )
        .bind(confirmations)
        .bind(finality_reached)
        .bind(status.to_string())
        .bind(Utc::now())
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(payment)
    }

    /// Get payments by user
    pub async fn get_by_user(&self, user_id: Uuid) -> Result<Vec<Payment>, AppError> {
        let payments = sqlx::query_as::<_, Payment>(
            r#"
            SELECT * FROM payments
            WHERE user_id = $1
            ORDER BY created_at DESC
            "#,
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(payments)
    }

    /// Get payments by asset
    pub async fn get_by_asset(&self, asset_id: Uuid) -> Result<Vec<Payment>, AppError> {
        let payments = sqlx::query_as::<_, Payment>(
            r#"
            SELECT * FROM payments
            WHERE asset_id = $1
            ORDER BY created_at DESC
            "#,
        )
        .bind(asset_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(payments)
    }

    /// Get pending payments (for monitoring)
    pub async fn get_pending(&self) -> Result<Vec<Payment>, AppError> {
        let payments = sqlx::query_as::<_, Payment>(
            r#"
            SELECT * FROM payments
            WHERE status IN ('PENDING', 'DETECTED', 'CONFIRMING')
            AND expires_at > $1
            ORDER BY created_at ASC
            "#,
        )
        .bind(Utc::now())
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(payments)
    }

    /// Get expired payments
    pub async fn get_expired(&self) -> Result<Vec<Payment>, AppError> {
        let payments = sqlx::query_as::<_, Payment>(
            r#"
            SELECT * FROM payments
            WHERE status = 'PENDING'
            AND expires_at <= $1
            "#,
        )
        .bind(Utc::now())
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(payments)
    }

    /// List all payments with pagination
    pub async fn list(
        &self,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Payment>, AppError> {
        let payments = sqlx::query_as::<_, Payment>(
            r#"
            SELECT * FROM payments
            ORDER BY created_at DESC
            LIMIT $1 OFFSET $2
            "#,
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(payments)
    }

    /// Update payment price snapshot
    /// 
    /// This method updates the price snapshot for a payment. This is useful
    /// when storing the price snapshot after payment creation.
    /// 
    /// # Arguments
    /// * `id` - Payment ID
    /// * `price_snapshot` - Price snapshot JSON value
    /// 
    /// # Returns
    /// * `Result<Payment, AppError>` - Updated payment or error
    pub async fn update_price_snapshot(
        &self,
        id: Uuid,
        price_snapshot: sqlx::types::JsonValue,
    ) -> Result<Payment, AppError> {
        let payment = sqlx::query_as::<_, Payment>(
            r#"
            UPDATE payments
            SET price_snapshot = $1, updated_at = $2
            WHERE id = $3
            RETURNING *
            "#,
        )
        .bind(price_snapshot)
        .bind(Utc::now())
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(payment)
    }

    /// Get payments by status
    /// 
    /// Retrieves all payments with a specific status. This is useful for
    /// processing payments in bulk (e.g., all confirmed payments for token transfer).
    /// 
    /// # Arguments
    /// * `status` - Payment status to filter by
    /// 
    /// # Returns
    /// * `Result<Vec<Payment>, AppError>` - List of payments or error
    pub async fn get_by_status(
        &self,
        status: PaymentStatus,
    ) -> Result<Vec<Payment>, AppError> {
        let payments = sqlx::query_as::<_, Payment>(
            r#"
            SELECT * FROM payments
            WHERE status = $1
            ORDER BY created_at ASC
            "#,
        )
        .bind(status.to_string())
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(payments)
    }

    /// Lock fractions for a payment
    /// 
    /// Marks fractions as locked for this payment to prevent double-spending.
    /// This should be called when creating a payment to reserve the fractions
    /// during the payment processing period.
    /// 
    /// # Arguments
    /// * `id` - Payment ID
    /// * `fraction_count` - Number of fractions to lock
    /// 
    /// # Returns
    /// * `Result<Payment, AppError>` - Updated payment or error
    /// 
    /// # Requirements
    /// * Validates: Requirements 3.9 (Lock fractions during payment processing)
    /// 
    /// # Property
    /// * **Property 17: Double-Spend Prevention** - Locks fractions to prevent
    ///   multiple users from purchasing the same fractions simultaneously
    pub async fn lock_fractions(
        &self,
        id: Uuid,
        fraction_count: i32,
    ) -> Result<Payment, AppError> {
        let payment = sqlx::query_as::<_, Payment>(
            r#"
            UPDATE payments
            SET fraction_count = $1, fractions_locked = true, updated_at = $2
            WHERE id = $3
            RETURNING *
            "#,
        )
        .bind(fraction_count)
        .bind(Utc::now())
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(payment)
    }

    /// Release locked fractions for a payment
    /// 
    /// Releases the lock on fractions when payment is completed, expired, or failed.
    /// This makes the fractions available for other purchases.
    /// 
    /// # Arguments
    /// * `id` - Payment ID
    /// 
    /// # Returns
    /// * `Result<Payment, AppError>` - Updated payment or error
    /// 
    /// # Requirements
    /// * Validates: Requirements 3.9 (Release lock on payment completion or expiration)
    /// 
    /// # Property
    /// * **Property 17: Double-Spend Prevention** - Releases locked fractions when
    ///   payment is no longer in progress
    pub async fn release_fractions(
        &self,
        id: Uuid,
    ) -> Result<Payment, AppError> {
        let payment = sqlx::query_as::<_, Payment>(
            r#"
            UPDATE payments
            SET fractions_locked = false, lock_released_at = $1, updated_at = $2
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

        Ok(payment)
    }

    /// Get locked payments for an asset
    /// 
    /// Returns all payments that currently have fractions locked for a specific asset.
    /// This is useful for debugging and monitoring the locking mechanism.
    /// 
    /// # Arguments
    /// * `asset_id` - Asset ID
    /// 
    /// # Returns
    /// * `Result<Vec<Payment>, AppError>` - List of payments with locked fractions
    pub async fn get_locked_payments(
        &self,
        asset_id: Uuid,
    ) -> Result<Vec<Payment>, AppError> {
        let payments = sqlx::query_as::<_, Payment>(
            r#"
            SELECT * FROM payments
            WHERE asset_id = $1
            AND fractions_locked = true
            AND status IN ('PENDING', 'DETECTED', 'CONFIRMING')
            ORDER BY created_at ASC
            "#,
        )
        .bind(asset_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(payments)
    }
}
