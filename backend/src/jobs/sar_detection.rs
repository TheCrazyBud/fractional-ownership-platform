// SAR Detection Background Job
// Runs periodically to detect suspicious activity in recent transactions

use crate::error::AppError;
use crate::models::sar::Transaction;
use crate::repositories::payment::PaymentRepository;
use crate::services::sar_filing::SARFilingService;
use chrono::{Duration, Utc};
use std::sync::Arc;
use tracing::{error, info, warn};

/// Background job to detect suspicious activity
/// 
/// This job runs periodically (hourly) to:
/// 1. Fetch recent confirmed payments (last 24 hours)
/// 2. Convert payments to transactions for SAR detection
/// 3. Apply SAR detection rules
/// 4. Create suspicious activity alerts for compliance review
/// 
/// Requirements:
/// - Requirement 9.1: Detect suspicious activity
/// - Requirement 9.5: Generate alerts for compliance review
pub struct SARDetectionJob {
    payment_repo: Arc<PaymentRepository>,
    sar_service: Arc<SARFilingService>,
}

impl SARDetectionJob {
    pub fn new(
        payment_repo: Arc<PaymentRepository>,
        sar_service: Arc<SARFilingService>,
    ) -> Self {
        Self {
            payment_repo,
            sar_service,
        }
    }

    /// Detect suspicious activity in recent transactions
    /// 
    /// This method fetches recent confirmed payments and applies SAR detection rules.
    /// 
    /// # Returns
    /// * `Result<usize, AppError>` - Number of suspicious activities detected or error
    pub async fn detect_suspicious_activity(&self) -> Result<usize, AppError> {
        info!("Running SAR detection job");

        // Get recent confirmed payments (last 24 hours)
        let recent_payments = self.get_recent_confirmed_payments(24).await?;

        info!("Analyzing {} recent payments for suspicious activity", recent_payments.len());

        // Convert payments to transactions for SAR detection
        let transactions: Vec<Transaction> = recent_payments
            .iter()
            .map(|payment| Transaction {
                id: payment.id,
                user_id: payment.user_id,
                amount: payment.usd_value,
                timestamp: payment.created_at,
                transaction_type: "INVESTMENT".to_string(),
                source_jurisdiction: None, // TODO: Get from user profile
                destination_jurisdiction: None,
            })
            .collect();

        // Run SAR detection
        let detected_activities = self
            .sar_service
            .detect_suspicious_activity(transactions)
            .await?;

        let detection_count = detected_activities.len();

        if detection_count > 0 {
            warn!(
                "SAR detection job completed: {} suspicious activities detected",
                detection_count
            );
        } else {
            info!("SAR detection job completed: no suspicious activities detected");
        }

        Ok(detection_count)
    }

    /// Get recent confirmed payments for SAR detection
    /// 
    /// # Arguments
    /// * `hours` - Number of hours to look back
    /// 
    /// # Returns
    /// * `Result<Vec<Payment>, AppError>` - List of recent confirmed payments
    async fn get_recent_confirmed_payments(
        &self,
        hours: i64,
    ) -> Result<Vec<crate::models::payment::Payment>, AppError> {
        let cutoff_time = Utc::now() - Duration::hours(hours);

        // Get all confirmed payments
        let all_confirmed = self
            .payment_repo
            .get_by_status(crate::models::payment::PaymentStatus::Confirmed)
            .await?;

        // Filter to only recent payments
        let recent_payments: Vec<_> = all_confirmed
            .into_iter()
            .filter(|p| p.created_at >= cutoff_time)
            .collect();

        Ok(recent_payments)
    }

    /// Run the job (called by scheduler)
    /// 
    /// This method is the entry point for the background job scheduler.
    /// It runs the SAR detection and handles any errors.
    pub async fn run(&self) -> Result<(), AppError> {
        match self.detect_suspicious_activity().await {
            Ok(count) => {
                info!("SAR detection job completed successfully: {} activities detected", count);
                Ok(())
            }
            Err(e) => {
                error!("SAR detection job failed: {}", e);
                Err(e)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    #[ignore] // Requires database
    async fn test_detect_suspicious_activity() {
        // This test would require a test database with confirmed payments
        // For now, it's marked as ignored
    }

    #[tokio::test]
    #[ignore] // Requires database
    async fn test_get_recent_confirmed_payments() {
        // This test would require a test database with payments
        // For now, it's marked as ignored
    }
}
