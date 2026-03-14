use chrono::Utc;
use sqlx::PgPool;
use tracing::{error, info};

use crate::models::risk_profile::WithdrawalStatus;

/// Background job for processing withdrawal cooling periods
/// 
/// This job runs periodically to:
/// 1. Check for withdrawals with expired cooling periods
/// 2. Automatically approve withdrawals that have passed their cooling period
/// 3. Send notifications to users about approved withdrawals
pub struct WithdrawalProcessorJob {
    pool: PgPool,
}

impl WithdrawalProcessorJob {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Process all pending withdrawals with expired cooling periods
    pub async fn process(&self) -> Result<usize, sqlx::Error> {
        info!("Starting withdrawal cooling period processor");

        let now = Utc::now();

        // Find all pending withdrawals where cooling period has expired
        let expired_withdrawals = sqlx::query!(
            r#"
            SELECT id, user_id, amount, currency, destination_wallet
            FROM withdrawal_requests
            WHERE status = 'pending'
            AND cooling_until <= $1
            "#,
            now.naive_utc()
        )
        .fetch_all(&self.pool)
        .await?;

        let count = expired_withdrawals.len();
        info!("Found {} withdrawals with expired cooling periods", count);

        // Update each withdrawal to approved status
        for withdrawal in expired_withdrawals {
            match self.approve_withdrawal(withdrawal.id).await {
                Ok(_) => {
                    info!(
                        "Approved withdrawal {} for user {} (amount: {} {})",
                        withdrawal.id, withdrawal.user_id, withdrawal.amount, withdrawal.currency
                    );

                    // TODO: Send notification to user
                    // TODO: Trigger actual blockchain withdrawal
                }
                Err(e) => {
                    error!(
                        "Failed to approve withdrawal {}: {}",
                        withdrawal.id, e
                    );
                }
            }
        }

        info!("Completed withdrawal cooling period processing: {} approved", count);
        Ok(count)
    }

    /// Approve a withdrawal request
    async fn approve_withdrawal(&self, withdrawal_id: uuid::Uuid) -> Result<(), sqlx::Error> {
        sqlx::query!(
            r#"
            UPDATE withdrawal_requests
            SET status = 'approved',
                approved_at = $1
            WHERE id = $2
            "#,
            Utc::now().naive_utc(),
            withdrawal_id
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Check for withdrawals that have been pending too long (> 7 days)
    /// and mark them as expired
    pub async fn expire_stale_withdrawals(&self) -> Result<usize, sqlx::Error> {
        info!("Checking for stale withdrawal requests");

        let seven_days_ago = (Utc::now() - chrono::Duration::days(7)).naive_utc();

        let result = sqlx::query!(
            r#"
            UPDATE withdrawal_requests
            SET status = 'expired'
            WHERE status = 'pending'
            AND created_at < $1
            RETURNING id
            "#,
            seven_days_ago
        )
        .fetch_all(&self.pool)
        .await?;

        let count = result.len();
        if count > 0 {
            info!("Expired {} stale withdrawal requests", count);
        }

        Ok(count)
    }

    /// Get statistics about withdrawal processing
    pub async fn get_statistics(&self) -> Result<WithdrawalStatistics, sqlx::Error> {
        let stats = sqlx::query!(
            r#"
            SELECT 
                COUNT(*) FILTER (WHERE status = 'pending') as pending_count,
                COUNT(*) FILTER (WHERE status = 'approved') as approved_count,
                COUNT(*) FILTER (WHERE status = 'rejected') as rejected_count,
                COUNT(*) FILTER (WHERE status = 'completed') as completed_count,
                COUNT(*) FILTER (WHERE status = 'expired') as expired_count,
                COUNT(*) FILTER (WHERE status = 'pending' AND cooling_until <= NOW()) as ready_for_approval
            FROM withdrawal_requests
            "#
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(WithdrawalStatistics {
            pending: stats.pending_count.unwrap_or(0) as usize,
            approved: stats.approved_count.unwrap_or(0) as usize,
            rejected: stats.rejected_count.unwrap_or(0) as usize,
            completed: stats.completed_count.unwrap_or(0) as usize,
            expired: stats.expired_count.unwrap_or(0) as usize,
            ready_for_approval: stats.ready_for_approval.unwrap_or(0) as usize,
        })
    }
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct WithdrawalStatistics {
    pub pending: usize,
    pub approved: usize,
    pub rejected: usize,
    pub completed: usize,
    pub expired: usize,
    pub ready_for_approval: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    #[ignore] // Requires database
    async fn test_withdrawal_processor() {
        // This test requires a database connection
        // Run with: cargo test --features test-db -- --ignored
    }
}
