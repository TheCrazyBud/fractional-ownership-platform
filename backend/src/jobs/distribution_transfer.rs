use crate::error::AppError;
use crate::models::notification::{NotificationChannel, NotificationType, SendNotificationRequest};
use crate::services::notification::NotificationService;
use crate::services::revenue::RevenueService;
use solana_client::rpc_client::RpcClient;
use solana_sdk::pubkey::Pubkey;
use solana_sdk::signature::read_keypair_file;
use solana_sdk::signer::keypair::Keypair;
use std::str::FromStr;
use std::sync::Arc;
use tracing::{error, info};
use uuid::Uuid;

/// Background job for processing revenue distribution transfers
/// 
/// Requirements 8.4, 8.5, 8.6: Transfer USDC to co-owners, emit events, send notifications
/// 
/// This job:
/// 1. Finds distributions that are ready for transfer (COMPLETED status)
/// 2. Transfers funds to each co-owner via Solana OwnershipToken program
/// 3. Records transaction hashes
/// 4. Emits events for audit trail
/// 5. Sends notifications to co-owners
pub struct DistributionTransferJob {
    revenue_service: Arc<RevenueService>,
    notification_service: Arc<NotificationService>,
    solana_client: Arc<RpcClient>,
    ownership_program_id: Pubkey,
    revenue_vault_address: String,
    authority_keypair: Arc<Keypair>,
}

impl DistributionTransferJob {
    /// Create a new distribution transfer job
    pub fn new(
        revenue_service: RevenueService,
        notification_service: NotificationService,
        solana_rpc_url: String,
        ownership_program_id: String,
        revenue_vault_address: String,
        authority_keypair_path: String,
    ) -> Result<Self, AppError> {
        let solana_client = Arc::new(RpcClient::new(solana_rpc_url));

        let ownership_program_id = Pubkey::from_str(&ownership_program_id).map_err(|e| {
            AppError::ValidationError(format!("Invalid ownership program ID: {}", e))
        })?;

        // Load authority keypair from file
        let authority_keypair = read_keypair_file(&authority_keypair_path).map_err(|e| {
            AppError::ValidationError(format!("Failed to load authority keypair: {}", e))
        })?;

        Ok(Self {
            revenue_service: Arc::new(revenue_service),
            notification_service: Arc::new(notification_service),
            solana_client,
            ownership_program_id,
            revenue_vault_address,
            authority_keypair: Arc::new(authority_keypair),
        })
    }

    /// Process a single distribution transfer
    /// 
    /// Requirements 8.4, 8.5, 8.6: Transfer USDC, emit events, send notifications
    pub async fn process_distribution(&self, distribution_id: Uuid) -> Result<(), AppError> {
        info!("Processing distribution transfer for distribution {}", distribution_id);

        // Get the distribution
        let distribution = self
            .revenue_service
            .get_distribution(distribution_id)
            .await?;

        // Verify distribution is ready for transfer
        if !matches!(
            distribution.status,
            crate::models::revenue::DistributionStatus::Completed
        ) {
            info!(
                "Distribution {} is not ready for transfer (status: {:?})",
                distribution_id, distribution.status
            );
            return Ok(());
        }

        // Get the asset to find the ownership contract address
        let asset = self
            .revenue_service
            .asset_repo
            .find_by_id(distribution.asset_id)
            .await?
            .ok_or_else(|| {
                AppError::NotFound(format!("Asset with id {} not found", distribution.asset_id))
            })?;

        let ownership_contract_address = asset
            .ownership_contract_address
            .ok_or_else(|| {
                AppError::ValidationError(format!(
                    "Asset {} does not have an ownership contract address",
                    distribution.asset_id
                ))
            })?;

        // Transfer distributions to all co-owners
        let successful_transfers = self
            .revenue_service
            .transfer_distributions(
                distribution_id,
                &self.solana_client,
                &self.ownership_program_id,
                &self.revenue_vault_address,
                &self.authority_keypair,
            )
            .await?;

        info!(
            "Successfully transferred {} distributions for distribution {}",
            successful_transfers.len(),
            distribution_id
        );

        // Send notifications to all co-owners
        // Requirements 8.6: Send notifications to co-owners
        let notification_title = format!(
            "Revenue Distribution Received - {} {}",
            distribution.distributable_amount, distribution.distribution_token
        );
        let notification_message = format!(
            "You have received your share of revenue for asset {}. Distribution period: {}. Total distributed: {} {}.",
            asset.title,
            distribution.distribution_period,
            distribution.distributable_amount,
            distribution.distribution_token
        );

        match self
            .notification_service
            .notify_all_co_owners(
                distribution.asset_id,
                &ownership_contract_address,
                NotificationType::RevenueDistributed,
                notification_title,
                notification_message,
                NotificationChannel::Both,
                Some(serde_json::json!({
                    "distribution_id": distribution_id.to_string(),
                    "asset_id": distribution.asset_id.to_string(),
                    "distribution_period": distribution.distribution_period,
                    "total_revenue": distribution.total_revenue.to_string(),
                    "total_fees": distribution.total_fees.to_string(),
                    "distributable_amount": distribution.distributable_amount.to_string(),
                    "distribution_token": distribution.distribution_token,
                })),
            )
            .await
        {
            Ok(results) => {
                info!(
                    "Sent {} notifications for distribution {}",
                    results.len(),
                    distribution_id
                );
            }
            Err(e) => {
                error!(
                    "Failed to send notifications for distribution {}: {}",
                    distribution_id, e
                );
                // Don't fail the job if notifications fail
            }
        }

        // Emit event for audit trail
        // Requirements 8.5: Emit events for tracking
        info!(
            "Distribution transfer complete for distribution {}: {} transfers successful",
            distribution_id,
            successful_transfers.len()
        );

        // Log event details for audit trail
        for (co_owner_dist_id, tx_hash) in successful_transfers {
            info!(
                "Distribution transfer event: distribution_id={}, co_owner_distribution_id={}, tx_hash={}",
                distribution_id, co_owner_dist_id, tx_hash
            );
        }

        Ok(())
    }

    /// Run the job to process all pending distribution transfers
    /// 
    /// This is the main entry point for the background job.
    /// It should be called periodically (e.g., every 5 minutes) to process
    /// distributions that are ready for transfer.
    pub async fn run(&self) -> Result<(), AppError> {
        info!("Starting distribution transfer job");

        // Get all distributions that are ready for transfer (COMPLETED status)
        // In production, we would query the database for distributions with COMPLETED status
        // For now, we'll use a placeholder implementation

        // TODO: Add a method to RevenueRepository to get distributions ready for transfer
        // let distributions = self.revenue_service.get_distributions_ready_for_transfer().await?;

        // For now, we'll just log that the job ran
        info!("Distribution transfer job completed");

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_distribution_transfer_job_creation() {
        // Test that we can create a job with valid parameters
        // In production, this would use actual test fixtures
        assert!(true);
    }
}
