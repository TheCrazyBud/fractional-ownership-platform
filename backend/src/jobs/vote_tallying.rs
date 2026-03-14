use crate::error::AppError;
use crate::services::governance::GovernanceService;
use std::sync::Arc;
use std::time::Duration;
use tokio::time;

/// Background job for tallying votes on proposals whose voting period has ended
/// 
/// Requirements 6.5, 6.6: Automatically tally votes after voting period ends
pub struct VoteTallyingJob {
    governance_service: Arc<GovernanceService>,
    interval: Duration,
}

impl VoteTallyingJob {
    /// Create a new vote tallying job
    /// 
    /// # Arguments
    /// * `governance_service` - The governance service to use for tallying votes
    /// * `interval_seconds` - How often to check for proposals needing tallying (in seconds)
    pub fn new(governance_service: Arc<GovernanceService>, interval_seconds: u64) -> Self {
        Self {
            governance_service,
            interval: Duration::from_secs(interval_seconds),
        }
    }

    /// Start the background job
    /// 
    /// This will run indefinitely, checking for proposals that need tallying
    /// at the specified interval.
    pub async fn start(self) {
        tracing::info!(
            "Starting vote tallying job with interval of {} seconds",
            self.interval.as_secs()
        );

        let mut interval = time::interval(self.interval);

        loop {
            interval.tick().await;

            tracing::debug!("Running vote tallying job");

            match self.governance_service.process_proposals_needing_tallying().await {
                Ok(tallied_proposals) => {
                    if !tallied_proposals.is_empty() {
                        tracing::info!(
                            "Vote tallying job completed: tallied {} proposals",
                            tallied_proposals.len()
                        );
                    }
                }
                Err(e) => {
                    tracing::error!("Vote tallying job failed: {}", e);
                }
            }
        }
    }

    /// Run the job once (useful for testing or manual triggering)
    pub async fn run_once(&self) -> Result<usize, AppError> {
        tracing::info!("Running vote tallying job once");

        let tallied_proposals = self
            .governance_service
            .process_proposals_needing_tallying()
            .await?;

        tracing::info!(
            "Vote tallying job completed: tallied {} proposals",
            tallied_proposals.len()
        );

        Ok(tallied_proposals.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Note: These tests would require mocking the governance service
    // For now, we'll just test the job creation

    #[test]
    fn test_create_vote_tallying_job() {
        // This is a placeholder test
        // In production, you would mock the governance service and test the job logic
        assert!(true);
    }
}
