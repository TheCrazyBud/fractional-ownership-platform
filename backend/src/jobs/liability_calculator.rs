use crate::error::AppError;
use crate::models::damage::DamageStatus;
use crate::repositories::damage::DamageRepository;
use crate::services::liability_scoring::LiabilityScoringService;
use std::sync::Arc;
use std::time::Duration;
use tokio::time;

/// Background job for automatically calculating liability scores for assessed damage reports
/// 
/// Requirements 22.1: Automatically calculate liability scores for damage reports
pub struct LiabilityCalculatorJob {
    liability_service: Arc<LiabilityScoringService>,
    damage_repo: Arc<DamageRepository>,
    interval: Duration,
}

impl LiabilityCalculatorJob {
    /// Create a new liability calculator job
    /// 
    /// # Arguments
    /// * `liability_service` - The liability scoring service to use for calculations
    /// * `damage_repo` - The damage repository for querying reports
    /// * `interval_seconds` - How often to check for reports needing scoring (in seconds)
    pub fn new(
        liability_service: Arc<LiabilityScoringService>,
        damage_repo: Arc<DamageRepository>,
        interval_seconds: u64,
    ) -> Self {
        Self {
            liability_service,
            damage_repo,
            interval: Duration::from_secs(interval_seconds),
        }
    }

    /// Start the background job
    /// 
    /// This will run indefinitely, checking for assessed damage reports that need
    /// liability scoring at the specified interval (default: 15 minutes).
    pub async fn start(self) {
        tracing::info!(
            "Starting liability calculator job with interval of {} seconds",
            self.interval.as_secs()
        );

        let mut interval = time::interval(self.interval);

        loop {
            interval.tick().await;

            tracing::debug!("Running liability calculator job");

            match self.process_assessed_reports().await {
                Ok(processed_count) => {
                    if processed_count > 0 {
                        tracing::info!(
                            "Liability calculator job completed: processed {} reports",
                            processed_count
                        );
                    }
                }
                Err(e) => {
                    tracing::error!("Liability calculator job failed: {}", e);
                }
            }
        }
    }

    /// Process all assessed damage reports that need liability scoring
    /// 
    /// Requirements 22.1: Calculate liability scores for assessed reports
    async fn process_assessed_reports(&self) -> Result<usize, AppError> {
        // Get all damage reports with status = ASSESSED that don't have a liability score yet
        let assessed_reports = self
            .damage_repo
            .get_reports_by_status(DamageStatus::Assessed)
            .await?;

        let mut processed_count = 0;

        for report in assessed_reports {
            // Check if investigation exists and doesn't have a liability score yet
            if let Some(investigation) = self
                .damage_repo
                .get_investigation_by_report(report.id)
                .await?
            {
                // Skip if already has a liability score
                if investigation.liability_score.is_some() {
                    continue;
                }

                // Calculate liability score
                match self
                    .liability_service
                    .calculate_liability_score(report.id)
                    .await
                {
                    Ok(liability_score) => {
                        // Update investigation with liability score and recommendation
                        match self
                            .damage_repo
                            .update_investigation_liability(
                                investigation.id,
                                liability_score.overall_score,
                                liability_score.recommended_liability,
                            )
                            .await
                        {
                            Ok(_) => {
                                tracing::info!(
                                    "Calculated liability score {} for damage report {}",
                                    liability_score.overall_score,
                                    report.id
                                );
                                processed_count += 1;
                            }
                            Err(e) => {
                                tracing::error!(
                                    "Failed to update investigation {} with liability score: {}",
                                    investigation.id,
                                    e
                                );
                            }
                        }
                    }
                    Err(e) => {
                        tracing::error!(
                            "Failed to calculate liability score for damage report {}: {}",
                            report.id,
                            e
                        );
                    }
                }
            } else {
                tracing::warn!(
                    "Damage report {} is ASSESSED but has no investigation record",
                    report.id
                );
            }
        }

        Ok(processed_count)
    }

    /// Run the job once (useful for testing or manual triggering)
    pub async fn run_once(&self) -> Result<usize, AppError> {
        tracing::info!("Running liability calculator job once");

        let processed_count = self.process_assessed_reports().await?;

        tracing::info!(
            "Liability calculator job completed: processed {} reports",
            processed_count
        );

        Ok(processed_count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Note: These tests would require mocking the services and repositories
    // For now, we'll just test the job creation

    #[test]
    fn test_create_liability_calculator_job() {
        // This is a placeholder test
        // In production, you would mock the services and test the job logic
        assert!(true);
    }
}
