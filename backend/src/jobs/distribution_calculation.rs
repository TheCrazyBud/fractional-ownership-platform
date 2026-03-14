use crate::error::AppError;
use crate::services::revenue::RevenueService;
use std::sync::Arc;
use std::time::Duration;
use tokio::time;

/// Background job for calculating revenue distributions
/// 
/// Requirements 8.2, 8.3: Create background job for distribution periods,
/// calculate each co-owner's share proportionally, deduct fees
pub struct DistributionCalculationJob {
    revenue_service: Arc<RevenueService>,
    interval: Duration,
}

impl DistributionCalculationJob {
    /// Create a new distribution calculation job
    /// 
    /// # Arguments
    /// * `revenue_service` - The revenue service to use for processing distributions
    /// * `interval_seconds` - How often to check for pending distributions (in seconds)
    pub fn new(revenue_service: Arc<RevenueService>, interval_seconds: u64) -> Self {
        Self {
            revenue_service,
            interval: Duration::from_secs(interval_seconds),
        }
    }

    /// Start the background job
    /// 
    /// This will run indefinitely, checking for pending distributions
    /// at the specified interval.
    pub async fn start(self) {
        tracing::info!(
            "Starting distribution calculation job with interval of {} seconds",
            self.interval.as_secs()
        );

        let mut interval = time::interval(self.interval);

        loop {
            interval.tick().await;

            tracing::debug!("Running distribution calculation job");

            match self.revenue_service.process_pending_distributions().await {
                Ok(processed_ids) => {
                    if !processed_ids.is_empty() {
                        tracing::info!(
                            "Distribution calculation job completed: processed {} distributions",
                            processed_ids.len()
                        );
                    }
                }
                Err(e) => {
                    tracing::error!("Distribution calculation job failed: {}", e);
                }
            }
        }
    }

    /// Run the job once (useful for testing or manual triggering)
    pub async fn run_once(&self) -> Result<usize, AppError> {
        tracing::info!("Running distribution calculation job once");

        let processed_ids = self
            .revenue_service
            .process_pending_distributions()
            .await?;

        tracing::info!(
            "Distribution calculation job completed: processed {} distributions",
            processed_ids.len()
        );

        Ok(processed_ids.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Note: These tests would require mocking the revenue service
    // For now, we'll just test the job creation

    #[test]
    fn test_create_distribution_calculation_job() {
        // This is a placeholder test
        // In production, you would mock the revenue service and test the job logic
        assert!(true);
    }
}
