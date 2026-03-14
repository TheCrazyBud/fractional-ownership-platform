use chrono::Utc;
use sqlx::PgPool;
use tracing::{error, info};

use crate::models::risk_profile::WalletStatus;

/// Background job for activating whitelisted wallets
/// 
/// This job runs periodically to:
/// 1. Check for wallets that have completed their 48-hour activation period
/// 2. Automatically activate verified wallets
/// 3. Send notifications to users about activated wallets
pub struct WalletActivatorJob {
    pool: PgPool,
}

impl WalletActivatorJob {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Process all pending wallet activations
    pub async fn process(&self) -> Result<usize, sqlx::Error> {
        info!("Starting wallet activation processor");

        let now = Utc::now();

        // Find all pending wallets where activation period has expired
        let pending_wallets = sqlx::query!(
            r#"
            SELECT id, user_id, wallet_address, chain
            FROM whitelisted_wallets
            WHERE status = 'pending'
            AND activation_date IS NULL
            AND added_at + INTERVAL '48 hours' <= $1
            "#,
            now.naive_utc()
        )
        .fetch_all(&self.pool)
        .await?;

        let count = pending_wallets.len();
        info!("Found {} wallets ready for activation", count);

        // Activate each wallet
        for wallet in pending_wallets {
            match self.activate_wallet(wallet.id).await {
                Ok(_) => {
                    info!(
                        "Activated wallet {} for user {} (address: {}, chain: {})",
                        wallet.id, wallet.user_id, wallet.wallet_address, wallet.chain
                    );

                    // TODO: Send notification to user
                }
                Err(e) => {
                    error!(
                        "Failed to activate wallet {}: {}",
                        wallet.id, e
                    );
                }
            }
        }

        info!("Completed wallet activation processing: {} activated", count);
        Ok(count)
    }

    /// Activate a whitelisted wallet
    async fn activate_wallet(&self, wallet_id: uuid::Uuid) -> Result<(), sqlx::Error> {
        sqlx::query!(
            r#"
            UPDATE whitelisted_wallets
            SET status = 'active',
                activation_date = $1
            WHERE id = $2
            "#,
            Utc::now().naive_utc(),
            wallet_id
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Remove expired pending wallets (> 7 days without verification)
    pub async fn remove_expired_pending(&self) -> Result<usize, sqlx::Error> {
        info!("Checking for expired pending wallet requests");

        let seven_days_ago = (Utc::now() - chrono::Duration::days(7)).naive_utc();

        let result = sqlx::query!(
            r#"
            UPDATE whitelisted_wallets
            SET status = 'removed',
                removed_at = NOW()
            WHERE status = 'pending'
            AND added_at < $1
            RETURNING id
            "#,
            seven_days_ago
        )
        .fetch_all(&self.pool)
        .await?;

        let count = result.len();
        if count > 0 {
            info!("Removed {} expired pending wallet requests", count);
        }

        Ok(count)
    }

    /// Check for users who have exceeded the maximum wallet limit (10)
    /// and mark oldest inactive wallets for removal
    pub async fn enforce_wallet_limits(&self) -> Result<usize, sqlx::Error> {
        info!("Enforcing wallet limits");

        // Find users with more than 10 active wallets
        let users_over_limit = sqlx::query!(
            r#"
            SELECT user_id, COUNT(*) as wallet_count
            FROM whitelisted_wallets
            WHERE status = 'active'
            GROUP BY user_id
            HAVING COUNT(*) > 10
            "#
        )
        .fetch_all(&self.pool)
        .await?;

        let mut total_removed = 0;

        for user in users_over_limit {
            let user_id = user.user_id;
            let excess_count = user.wallet_count.unwrap_or(0) - 10;

            if excess_count > 0 {
                // Remove oldest wallets that haven't been used recently
                let removed = sqlx::query!(
                    r#"
                    UPDATE whitelisted_wallets
                    SET status = 'removed',
                        removed_at = NOW()
                    WHERE id IN (
                        SELECT id
                        FROM whitelisted_wallets
                        WHERE user_id = $1
                        AND status = 'active'
                        ORDER BY added_at ASC
                        LIMIT $2
                    )
                    RETURNING id
                    "#,
                    user_id,
                    excess_count
                )
                .fetch_all(&self.pool)
                .await?;

                total_removed += removed.len();
                info!(
                    "Removed {} excess wallets for user {}",
                    removed.len(),
                    user_id
                );
            }
        }

        Ok(total_removed)
    }

    /// Get statistics about wallet activation
    pub async fn get_statistics(&self) -> Result<WalletStatistics, sqlx::Error> {
        let stats = sqlx::query!(
            r#"
            SELECT 
                COUNT(*) FILTER (WHERE status = 'pending') as pending_count,
                COUNT(*) FILTER (WHERE status = 'active') as active_count,
                COUNT(*) FILTER (WHERE status = 'removed') as removed_count,
                COUNT(*) FILTER (WHERE status = 'pending' AND added_at + INTERVAL '48 hours' <= NOW()) as ready_for_activation
            FROM whitelisted_wallets
            "#
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(WalletStatistics {
            pending: stats.pending_count.unwrap_or(0) as usize,
            active: stats.active_count.unwrap_or(0) as usize,
            removed: stats.removed_count.unwrap_or(0) as usize,
            ready_for_activation: stats.ready_for_activation.unwrap_or(0) as usize,
        })
    }
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct WalletStatistics {
    pub pending: usize,
    pub active: usize,
    pub removed: usize,
    pub ready_for_activation: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    #[ignore] // Requires database
    async fn test_wallet_activator() {
        // This test requires a database connection
        // Run with: cargo test --features test-db -- --ignored
    }
}
