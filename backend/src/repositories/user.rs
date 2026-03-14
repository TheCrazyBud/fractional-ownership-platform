use crate::error::AppError;
use crate::models::user::{User, WalletAddress};
use chrono::Utc;
use sqlx::PgPool;
use uuid::Uuid;

/// Repository for user-related database operations
#[derive(Clone)]
pub struct UserRepository {
    pool: PgPool,
}

impl UserRepository {
    /// Create a new user repository
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Create a new user
    pub async fn create(
        &self,
        email: &str,
        kyc_status: &str,
    ) -> Result<User, AppError> {
        let user = sqlx::query_as::<_, User>(
            r#"
            INSERT INTO users (email, kyc_status, created_at, updated_at)
            VALUES ($1, $2, $3, $4)
            RETURNING *
            "#,
        )
        .bind(email)
        .bind(kyc_status)
        .bind(Utc::now())
        .bind(Utc::now())
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(user)
    }

    /// Find user by ID
    pub async fn find_by_id(&self, id: Uuid) -> Result<Option<User>, AppError> {
        let user = sqlx::query_as::<_, User>(
            r#"
            SELECT * FROM users WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(user)
    }

    /// Get user by ID (alias for find_by_id that returns error if not found)
    pub async fn get_user(&self, id: Uuid) -> Result<User, AppError> {
        self.find_by_id(id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("User with id {} not found", id)))
    }

    /// Find user by email
    pub async fn find_by_email(&self, email: &str) -> Result<Option<User>, AppError> {
        let user = sqlx::query_as::<_, User>(
            r#"
            SELECT * FROM users WHERE email = $1
            "#,
        )
        .bind(email)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(user)
    }

    /// Update user KYC status
    pub async fn update_kyc_status(
        &self,
        id: Uuid,
        kyc_status: &str,
    ) -> Result<User, AppError> {
        let user = sqlx::query_as::<_, User>(
            r#"
            UPDATE users
            SET kyc_status = $1, updated_at = $2
            WHERE id = $3
            RETURNING *
            "#,
        )
        .bind(kyc_status)
        .bind(Utc::now())
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(user)
    }

    /// Update user jurisdiction
    pub async fn update_jurisdiction(
        &self,
        id: Uuid,
        country: Option<String>,
        state: Option<String>,
    ) -> Result<User, AppError> {
        let user = sqlx::query_as::<_, User>(
            r#"
            UPDATE users
            SET jurisdiction_country = $1, jurisdiction_state = $2, updated_at = $3
            WHERE id = $4
            RETURNING *
            "#,
        )
        .bind(country)
        .bind(state)
        .bind(Utc::now())
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(user)
    }

    /// Update last login time
    pub async fn update_last_login(&self, id: Uuid) -> Result<(), AppError> {
        sqlx::query(
            r#"
            UPDATE users
            SET last_login_at = $1
            WHERE id = $2
            "#,
        )
        .bind(Utc::now())
        .bind(id)
        .execute(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(())
    }

    /// Add wallet address to user
    pub async fn add_wallet_address(
        &self,
        user_id: Uuid,
        address: &str,
        chain: &str,
        verified: bool,
    ) -> Result<WalletAddress, AppError> {
        let wallet = sqlx::query_as::<_, WalletAddress>(
            r#"
            INSERT INTO wallet_addresses (user_id, address, chain, verified, added_at)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING *
            "#,
        )
        .bind(user_id)
        .bind(address)
        .bind(chain)
        .bind(verified)
        .bind(Utc::now())
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(wallet)
    }

    /// Get user's wallet addresses
    pub async fn get_wallet_addresses(
        &self,
        user_id: Uuid,
    ) -> Result<Vec<WalletAddress>, AppError> {
        let wallets = sqlx::query_as::<_, WalletAddress>(
            r#"
            SELECT * FROM wallet_addresses WHERE user_id = $1
            ORDER BY added_at DESC
            "#,
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(wallets)
    }

    /// Find wallet address
    pub async fn find_wallet_address(
        &self,
        address: &str,
        chain: &str,
    ) -> Result<Option<WalletAddress>, AppError> {
        let wallet = sqlx::query_as::<_, WalletAddress>(
            r#"
            SELECT * FROM wallet_addresses WHERE address = $1 AND chain = $2
            "#,
        )
        .bind(address)
        .bind(chain)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(wallet)
    }

    /// Find user by wallet address
    pub async fn find_by_wallet_address(
        &self,
        address: &str,
    ) -> Result<Option<User>, AppError> {
        let user = sqlx::query_as::<_, User>(
            r#"
            SELECT u.* FROM users u
            INNER JOIN wallet_addresses wa ON u.id = wa.user_id
            WHERE wa.address = $1
            LIMIT 1
            "#,
        )
        .bind(address)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(user)
    }

    /// Verify wallet address
    pub async fn verify_wallet_address(
        &self,
        address: &str,
        chain: &str,
    ) -> Result<WalletAddress, AppError> {
        let wallet = sqlx::query_as::<_, WalletAddress>(
            r#"
            UPDATE wallet_addresses
            SET verified = true
            WHERE address = $1 AND chain = $2
            RETURNING *
            "#,
        )
        .bind(address)
        .bind(chain)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(wallet)
    }

    /// Remove wallet address
    pub async fn remove_wallet_address(&self, wallet_id: Uuid) -> Result<(), AppError> {
        sqlx::query(
            r#"
            DELETE FROM wallet_addresses WHERE id = $1
            "#,
        )
        .bind(wallet_id)
        .execute(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(())
    }

    /// List all users with pagination
    pub async fn list(
        &self,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<User>, AppError> {
        let users = sqlx::query_as::<_, User>(
            r#"
            SELECT * FROM users
            ORDER BY created_at DESC
            LIMIT $1 OFFSET $2
            "#,
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(users)
    }

    /// Count total users
    pub async fn count(&self) -> Result<i64, AppError> {
        let count: (i64,) = sqlx::query_as(
            r#"
            SELECT COUNT(*) FROM users
            "#,
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(count.0)
    }

    /// Get database pool reference
    /// 
    /// This is used internally by the service layer for complex queries
    /// that need to join multiple tables.
    pub fn get_pool(&self) -> &PgPool {
        &self.pool
    }
}
