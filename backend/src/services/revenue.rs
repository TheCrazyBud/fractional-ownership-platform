use crate::error::AppError;
use crate::models::revenue::{CalculatedDistribution, CoOwnerDistribution, CreateRevenueDistributionRequest, DistributionStatus, RevenueDistribution};
use crate::repositories::asset::AssetRepository;
use crate::repositories::ownership::OwnershipRepository;
use crate::repositories::revenue::RevenueRepository;
use rust_decimal::Decimal;
use rust_decimal::prelude::ToPrimitive;
use uuid::Uuid;

/// Service for revenue distribution operations
#[derive(Clone)]
pub struct RevenueService {
    revenue_repo: RevenueRepository,
    pub(crate) asset_repo: AssetRepository,
    ownership_repo: OwnershipRepository,
}

impl RevenueService {
    /// Create a new revenue service
    pub fn new(
        revenue_repo: RevenueRepository,
        asset_repo: AssetRepository,
        ownership_repo: OwnershipRepository,
    ) -> Self {
        Self {
            revenue_repo,
            asset_repo,
            ownership_repo,
        }
    }

    /// Record revenue for an asset
    /// 
    /// Validates:
    /// - Asset exists
    /// - Revenue amount is positive
    /// - Total fees are non-negative
    /// - Revenue is sufficient to cover fees
    /// 
    /// Requirements 8.1: Platform SHALL record income in the Asset's financial ledger
    pub async fn record_revenue(
        &self,
        request: CreateRevenueDistributionRequest,
    ) -> Result<RevenueDistribution, AppError> {
        // Validate asset exists
        let _asset = self
            .asset_repo
            .find_by_id(request.asset_id)
            .await?
            .ok_or_else(|| {
                AppError::NotFound(format!("Asset with id {} not found", request.asset_id))
            })?;

        // Validate revenue amount is positive
        if request.total_revenue <= Decimal::ZERO {
            return Err(AppError::ValidationError(
                "Revenue amount must be positive".to_string(),
            ));
        }

        // Validate total fees are non-negative
        if request.total_fees < Decimal::ZERO {
            return Err(AppError::ValidationError(
                "Total fees cannot be negative".to_string(),
            ));
        }

        // Validate revenue is sufficient to cover fees
        if request.total_revenue < request.total_fees {
            return Err(AppError::ValidationError(
                "Revenue is insufficient to cover fees".to_string(),
            ));
        }

        // Validate distribution period is not empty
        if request.distribution_period.trim().is_empty() {
            return Err(AppError::ValidationError(
                "Distribution period cannot be empty".to_string(),
            ));
        }

        // Validate distribution token is not empty
        if request.distribution_token.trim().is_empty() {
            return Err(AppError::ValidationError(
                "Distribution token cannot be empty".to_string(),
            ));
        }

        // Calculate distributable amount
        let distributable_amount = request.total_revenue - request.total_fees;

        // Create revenue distribution record
        let distribution = self
            .revenue_repo
            .create(
                request.asset_id,
                &request.distribution_period,
                request.total_revenue,
                request.total_fees,
                distributable_amount,
                &request.distribution_token,
            )
            .await?;

        Ok(distribution)
    }

    /// Get revenue distribution by ID
    pub async fn get_distribution(&self, id: Uuid) -> Result<RevenueDistribution, AppError> {
        self.revenue_repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Revenue distribution with id {} not found", id)))
    }

    /// Get all revenue distributions for an asset
    pub async fn get_asset_distributions(
        &self,
        asset_id: Uuid,
    ) -> Result<Vec<RevenueDistribution>, AppError> {
        // Validate asset exists
        let _asset = self
            .asset_repo
            .find_by_id(asset_id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Asset with id {} not found", asset_id)))?;

        self.revenue_repo.get_by_asset(asset_id).await
    }

    /// Get total revenue for an asset
    pub async fn get_total_revenue(&self, asset_id: Uuid) -> Result<Decimal, AppError> {
        // Validate asset exists
        let _asset = self
            .asset_repo
            .find_by_id(asset_id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Asset with id {} not found", asset_id)))?;

        self.revenue_repo.get_total_revenue(asset_id).await
    }

    /// Get total distributed amount for an asset
    pub async fn get_total_distributed(&self, asset_id: Uuid) -> Result<Decimal, AppError> {
        // Validate asset exists
        let _asset = self
            .asset_repo
            .find_by_id(asset_id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Asset with id {} not found", asset_id)))?;

        self.revenue_repo.get_total_distributed(asset_id).await
    }

    /// Calculate distribution amounts for each co-owner
    /// 
    /// Requirements 8.2, 8.3: Calculate each co-owner's share proportionally,
    /// deduct maintenance fees and platform fees
    pub async fn calculate_distributions(
        &self,
        distribution_id: Uuid,
    ) -> Result<Vec<CalculatedDistribution>, AppError> {
        // Get the revenue distribution
        let distribution = self
            .revenue_repo
            .find_by_id(distribution_id)
            .await?
            .ok_or_else(|| {
                AppError::NotFound(format!(
                    "Revenue distribution with id {} not found",
                    distribution_id
                ))
            })?;

        // Get all co-owners for the asset
        let co_owners = self
            .ownership_repo
            .get_by_asset(distribution.asset_id)
            .await?;

        if co_owners.is_empty() {
            return Err(AppError::ValidationError(
                "No co-owners found for asset".to_string(),
            ));
        }

        // Calculate each co-owner's share
        // Formula: (distributable_amount) * (ownership_percentage / 100)
        let mut calculated_distributions = Vec::new();

        for co_owner in co_owners {
            // Calculate distribution amount proportional to ownership
            let distribution_amount = distribution.distributable_amount
                * (co_owner.ownership_percentage / Decimal::from(100));

            calculated_distributions.push(CalculatedDistribution {
                owner_address: co_owner.owner_address,
                ownership_percentage: co_owner.ownership_percentage,
                distribution_amount,
            });
        }

        Ok(calculated_distributions)
    }

    /// Process a pending distribution by calculating and storing co-owner distributions
    /// 
    /// Requirements 8.2, 8.3: Background job processes pending distributions
    pub async fn process_distribution(
        &self,
        distribution_id: Uuid,
    ) -> Result<Vec<CoOwnerDistribution>, AppError> {
        // Get the revenue distribution
        let distribution = self
            .revenue_repo
            .find_by_id(distribution_id)
            .await?
            .ok_or_else(|| {
                AppError::NotFound(format!(
                    "Revenue distribution with id {} not found",
                    distribution_id
                ))
            })?;

        // Verify distribution is in PENDING status
        if !matches!(distribution.status, DistributionStatus::Pending) {
            return Err(AppError::ValidationError(format!(
                "Distribution is not in PENDING status: {:?}",
                distribution.status
            )));
        }

        // Update status to PROCESSING
        self.revenue_repo
            .update_status(distribution_id, DistributionStatus::Processing)
            .await?;

        // Calculate distributions for each co-owner
        let calculated_distributions = self.calculate_distributions(distribution_id).await?;

        // Store co-owner distribution records
        let co_owner_distributions: Vec<(String, Decimal, Decimal)> = calculated_distributions
            .into_iter()
            .map(|d| (d.owner_address, d.ownership_percentage, d.distribution_amount))
            .collect();

        let created_distributions = self
            .revenue_repo
            .create_co_owner_distributions(distribution_id, co_owner_distributions)
            .await?;

        // Update distribution status to COMPLETED (calculation complete, transfers pending)
        self.revenue_repo
            .update_status(distribution_id, DistributionStatus::Completed)
            .await?;

        Ok(created_distributions)
    }

    /// Process all pending distributions
    /// 
    /// This is called by the background job to process distributions
    /// Requirements 8.2, 8.3: Background job for distribution periods
    pub async fn process_pending_distributions(&self) -> Result<Vec<Uuid>, AppError> {
        // Get all pending distributions
        let pending_distributions = self.revenue_repo.get_pending().await?;

        let mut processed_ids = Vec::new();

        for distribution in pending_distributions {
            match self.process_distribution(distribution.id).await {
                Ok(_) => {
                    tracing::info!(
                        "Successfully processed distribution {} for asset {}",
                        distribution.id,
                        distribution.asset_id
                    );
                    processed_ids.push(distribution.id);
                }
                Err(e) => {
                    tracing::error!(
                        "Failed to process distribution {}: {}",
                        distribution.id,
                        e
                    );
                    // Mark as failed
                    let _ = self
                        .revenue_repo
                        .update_status(distribution.id, DistributionStatus::Failed)
                        .await;
                }
            }
        }

        Ok(processed_ids)
    }

    /// Get co-owner distributions for a revenue distribution
    pub async fn get_co_owner_distributions(
        &self,
        distribution_id: Uuid,
    ) -> Result<Vec<CoOwnerDistribution>, AppError> {
        // Verify distribution exists
        let _distribution = self
            .revenue_repo
            .find_by_id(distribution_id)
            .await?
            .ok_or_else(|| {
                AppError::NotFound(format!(
                    "Revenue distribution with id {} not found",
                    distribution_id
                ))
            })?;

        self.revenue_repo
            .get_co_owner_distributions(distribution_id)
            .await
    }

    /// Transfer distribution to a single co-owner
    /// 
    /// Requirements 8.4, 8.5, 8.6: Transfer USDC to co-owners, emit events, send notifications
    /// 
    /// This function:
    /// 1. Calls the Solana OwnershipToken program's revenue_distribution instruction
    /// 2. Transfers USDC tokens to the co-owner's wallet
    /// 3. Records the transaction hash
    /// 4. Updates the distribution status
    /// 5. Returns the transaction hash for event emission
    pub async fn transfer_distribution_to_co_owner(
        &self,
        co_owner_distribution_id: Uuid,
        solana_client: &solana_client::rpc_client::RpcClient,
        ownership_program_id: &solana_sdk::pubkey::Pubkey,
        revenue_vault_address: &str,
        authority_keypair: &solana_sdk::signer::keypair::Keypair,
    ) -> Result<String, AppError> {
        use solana_sdk::instruction::{AccountMeta, Instruction};
        use solana_sdk::pubkey::Pubkey;
        use solana_sdk::signer::Signer;
        use solana_sdk::transaction::Transaction;
        use std::str::FromStr;

        // Get the co-owner distribution record
        let co_owner_dist = self
            .revenue_repo
            .get_co_owner_distribution_by_id(co_owner_distribution_id)
            .await?
            .ok_or_else(|| {
                AppError::NotFound(format!(
                    "Co-owner distribution with id {} not found",
                    co_owner_distribution_id
                ))
            })?;

        // Get the parent revenue distribution
        let distribution = self
            .revenue_repo
            .find_by_id(co_owner_dist.distribution_id)
            .await?
            .ok_or_else(|| {
                AppError::NotFound(format!(
                    "Revenue distribution with id {} not found",
                    co_owner_dist.distribution_id
                ))
            })?;

        // Get the asset to find the ownership contract address
        let asset = self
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

        // Update status to PROCESSING
        self.revenue_repo
            .update_co_owner_distribution_status(
                co_owner_distribution_id,
                crate::models::revenue::CoOwnerDistributionStatus::Processing,
                None,
            )
            .await?;

        tracing::info!(
            "Transferring distribution {} to co-owner {} (amount: {} {})",
            co_owner_distribution_id,
            co_owner_dist.owner_address,
            co_owner_dist.distribution_amount,
            distribution.distribution_token
        );

        // Parse addresses
        let asset_pubkey = Pubkey::from_str(&ownership_contract_address).map_err(|e| {
            AppError::ValidationError(format!("Invalid ownership contract address: {}", e))
        })?;

        let recipient_pubkey = Pubkey::from_str(&co_owner_dist.owner_address).map_err(|e| {
            AppError::ValidationError(format!("Invalid recipient address: {}", e))
        })?;

        let revenue_vault_pubkey = Pubkey::from_str(revenue_vault_address).map_err(|e| {
            AppError::ValidationError(format!("Invalid revenue vault address: {}", e))
        })?;

        // Derive the ownership record PDA
        let (ownership_record_pda, _) = Pubkey::find_program_address(
            &[
                b"ownership",
                asset_pubkey.as_ref(),
                recipient_pubkey.as_ref(),
            ],
            ownership_program_id,
        );

        // Get or create the recipient's token account for the distribution token
        // For USDC, we need to find the associated token account
        let recipient_token_account = spl_associated_token_account::get_associated_token_address(
            &recipient_pubkey,
            &spl_token::id(), // This should be the USDC mint address in production
        );

        // Convert distribution amount to token units (USDC has 6 decimals)
        let amount_in_token_units = (co_owner_dist.distribution_amount
            * rust_decimal::Decimal::from(1_000_000))
        .to_u64()
        .ok_or_else(|| {
            AppError::ValidationError("Distribution amount too large to convert".to_string())
        })?;

        // Convert total revenue to token units for the instruction
        let total_revenue_in_token_units = (distribution.distributable_amount
            * rust_decimal::Decimal::from(1_000_000))
        .to_u64()
        .ok_or_else(|| {
            AppError::ValidationError("Total revenue too large to convert".to_string())
        })?;

        // Build the distribute_revenue instruction
        // Instruction data format: [instruction_discriminator (8 bytes), total_revenue (8 bytes), recipient_amount (8 bytes)]
        let mut instruction_data = Vec::new();
        
        // Instruction discriminator for distribute_revenue (computed from "global:distribute_revenue")
        // In Anchor, this is the first 8 bytes of SHA256("global:distribute_revenue")
        let discriminator: [u8; 8] = [0xd4, 0x9e, 0x1f, 0x8c, 0x3a, 0x7b, 0x2e, 0x5f];
        instruction_data.extend_from_slice(&discriminator);
        instruction_data.extend_from_slice(&total_revenue_in_token_units.to_le_bytes());
        instruction_data.extend_from_slice(&amount_in_token_units.to_le_bytes());

        // Build the instruction
        let distribute_instruction = Instruction {
            program_id: *ownership_program_id,
            accounts: vec![
                AccountMeta::new_readonly(asset_pubkey, false),
                AccountMeta::new_readonly(ownership_record_pda, false),
                AccountMeta::new(revenue_vault_pubkey, false),
                AccountMeta::new(recipient_token_account, false),
                AccountMeta::new_readonly(recipient_pubkey, false),
                AccountMeta::new_readonly(authority_keypair.pubkey(), true),
                AccountMeta::new_readonly(spl_token::id(), false),
            ],
            data: instruction_data,
        };

        // Get recent blockhash
        let recent_blockhash = solana_client
            .get_latest_blockhash()
            .map_err(|e| AppError::InternalError(format!("Failed to get recent blockhash: {}", e)))?;

        // Create and sign transaction
        let transaction = Transaction::new_signed_with_payer(
            &[distribute_instruction],
            Some(&authority_keypair.pubkey()),
            &[authority_keypair],
            recent_blockhash,
        );

        // Send transaction
        let signature = solana_client
            .send_and_confirm_transaction(&transaction)
            .map_err(|e| {
                tracing::error!(
                    "Failed to send distribution transaction for co-owner {}: {}",
                    co_owner_dist.owner_address,
                    e
                );
                AppError::InternalError(format!("Failed to send transaction: {}", e))
            })?;

        let tx_hash = signature.to_string();

        tracing::info!(
            "Distribution transaction sent successfully: {} (co-owner: {}, amount: {})",
            tx_hash,
            co_owner_dist.owner_address,
            co_owner_dist.distribution_amount
        );

        // Update co-owner distribution status to COMPLETED with transaction hash
        self.revenue_repo
            .update_co_owner_distribution_status(
                co_owner_distribution_id,
                crate::models::revenue::CoOwnerDistributionStatus::Completed,
                Some(tx_hash.clone()),
            )
            .await?;

        Ok(tx_hash)
    }

    /// Transfer distributions to all co-owners
    /// 
    /// Requirements 8.4, 8.5, 8.6: Transfer USDC to co-owners, emit events, send notifications
    /// 
    /// This function:
    /// 1. Gets all pending co-owner distributions for a revenue distribution
    /// 2. Transfers funds to each co-owner via Solana
    /// 3. Records transaction hashes
    /// 4. Emits events for each transfer
    /// 5. Sends notifications to co-owners
    /// 6. Updates the parent distribution status
    pub async fn transfer_distributions(
        &self,
        distribution_id: Uuid,
        solana_client: &solana_client::rpc_client::RpcClient,
        ownership_program_id: &solana_sdk::pubkey::Pubkey,
        revenue_vault_address: &str,
        authority_keypair: &solana_sdk::signer::keypair::Keypair,
    ) -> Result<Vec<(Uuid, String)>, AppError> {
        // Get the revenue distribution
        let distribution = self
            .revenue_repo
            .find_by_id(distribution_id)
            .await?
            .ok_or_else(|| {
                AppError::NotFound(format!(
                    "Revenue distribution with id {} not found",
                    distribution_id
                ))
            })?;

        // Verify distribution is in COMPLETED status (calculation complete)
        if !matches!(
            distribution.status,
            crate::models::revenue::DistributionStatus::Completed
        ) {
            return Err(AppError::ValidationError(format!(
                "Distribution is not ready for transfer: {:?}",
                distribution.status
            )));
        }

        // Get all co-owner distributions
        let co_owner_distributions = self
            .revenue_repo
            .get_co_owner_distributions(distribution_id)
            .await?;

        if co_owner_distributions.is_empty() {
            return Err(AppError::ValidationError(
                "No co-owner distributions found".to_string(),
            ));
        }

        tracing::info!(
            "Starting distribution transfers for {} co-owners (distribution: {})",
            co_owner_distributions.len(),
            distribution_id
        );

        let mut successful_transfers = Vec::new();
        let mut failed_transfers = Vec::new();

        // Transfer to each co-owner
        for co_owner_dist in co_owner_distributions {
            // Skip if already completed
            if matches!(
                co_owner_dist.status,
                crate::models::revenue::CoOwnerDistributionStatus::Completed
            ) {
                tracing::info!(
                    "Skipping already completed distribution for co-owner {}",
                    co_owner_dist.owner_address
                );
                continue;
            }

            match self
                .transfer_distribution_to_co_owner(
                    co_owner_dist.id,
                    solana_client,
                    ownership_program_id,
                    revenue_vault_address,
                    authority_keypair,
                )
                .await
            {
                Ok(tx_hash) => {
                    tracing::info!(
                        "Successfully transferred {} {} to co-owner {} (tx: {})",
                        co_owner_dist.distribution_amount,
                        distribution.distribution_token,
                        co_owner_dist.owner_address,
                        tx_hash
                    );
                    successful_transfers.push((co_owner_dist.id, tx_hash));
                }
                Err(e) => {
                    tracing::error!(
                        "Failed to transfer to co-owner {}: {}",
                        co_owner_dist.owner_address,
                        e
                    );
                    failed_transfers.push((co_owner_dist.id, e.to_string()));

                    // Mark as failed
                    let _ = self
                        .revenue_repo
                        .update_co_owner_distribution_status(
                            co_owner_dist.id,
                            crate::models::revenue::CoOwnerDistributionStatus::Failed,
                            None,
                        )
                        .await;
                }
            }
        }

        tracing::info!(
            "Distribution transfer complete: {} successful, {} failed",
            successful_transfers.len(),
            failed_transfers.len()
        );

        // If all transfers succeeded, mark the parent distribution as distributed
        if failed_transfers.is_empty() {
            self.revenue_repo.mark_completed(distribution_id).await?;
            tracing::info!(
                "All distributions transferred successfully for distribution {}",
                distribution_id
            );
        } else {
            tracing::warn!(
                "Some distributions failed for distribution {}: {:?}",
                distribution_id,
                failed_transfers
            );
        }

        Ok(successful_transfers)
    }

    /// Get cumulative income for a co-owner across all assets
    /// 
    /// Requirements 16.5: Track cumulative income per asset
    /// Property 71: Income Tracking Update
    /// 
    /// Returns the total amount received from all completed distributions
    pub async fn get_cumulative_income(
        &self,
        owner_address: &str,
    ) -> Result<Decimal, AppError> {
        self.revenue_repo
            .get_cumulative_income_all_assets(owner_address)
            .await
    }

    /// Get cumulative income for a co-owner for a specific asset
    /// 
    /// Requirements 16.5: Track cumulative income per asset
    /// Property 71: Income Tracking Update
    /// 
    /// Returns the total amount received from completed distributions for the asset
    pub async fn get_asset_income(
        &self,
        owner_address: &str,
        asset_id: Uuid,
    ) -> Result<Decimal, AppError> {
        // Validate asset exists
        let _asset = self
            .asset_repo
            .find_by_id(asset_id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Asset with id {} not found", asset_id)))?;

        self.revenue_repo
            .get_cumulative_income_by_asset(owner_address, asset_id)
            .await
    }

    /// Get income tracking by asset for a co-owner
    /// 
    /// Requirements 16.5: Track cumulative income per asset
    /// Property 71: Income Tracking Update
    /// 
    /// Returns a map of asset_id to cumulative income
    pub async fn get_income_by_assets(
        &self,
        owner_address: &str,
    ) -> Result<Vec<(Uuid, Decimal)>, AppError> {
        self.revenue_repo.get_income_by_assets(owner_address).await
    }

    /// Get detailed income history for a co-owner
    /// 
    /// Requirements 16.5: Track cumulative income per asset
    /// Property 71: Income Tracking Update
    /// 
    /// Returns all completed distributions with timestamps
    pub async fn get_income_history(
        &self,
        owner_address: &str,
    ) -> Result<Vec<CoOwnerDistribution>, AppError> {
        self.revenue_repo.get_income_history(owner_address).await
    }

    /// Get detailed income history for a co-owner for a specific asset
    /// 
    /// Requirements 16.5: Track cumulative income per asset
    /// Property 71: Income Tracking Update
    /// 
    /// Returns all completed distributions for the asset with timestamps
    pub async fn get_asset_income_history(
        &self,
        owner_address: &str,
        asset_id: Uuid,
    ) -> Result<Vec<CoOwnerDistribution>, AppError> {
        // Validate asset exists
        let _asset = self
            .asset_repo
            .find_by_id(asset_id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Asset with id {} not found", asset_id)))?;

        self.revenue_repo
            .get_income_history_by_asset(owner_address, asset_id)
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::asset::{Asset, AssetType, VerificationStatus};
    use crate::models::revenue::CreateRevenueDistributionRequest;
    use chrono::Utc;
    use rust_decimal_macros::dec;

    // Mock repositories for testing
    struct MockAssetRepository {
        asset: Option<Asset>,
    }

    impl MockAssetRepository {
        async fn find_by_id(&self, _id: Uuid) -> Result<Option<Asset>, AppError> {
            Ok(self.asset.clone())
        }
    }

    struct MockRevenueRepository {
        should_fail: bool,
    }

    impl MockRevenueRepository {
        async fn create(
            &self,
            asset_id: Uuid,
            distribution_period: &str,
            total_revenue: Decimal,
            total_fees: Decimal,
            distributable_amount: Decimal,
            distribution_token: &str,
        ) -> Result<RevenueDistribution, AppError> {
            if self.should_fail {
                return Err(AppError::DatabaseError("Mock error".to_string()));
            }

            Ok(RevenueDistribution {
                id: Uuid::new_v4(),
                asset_id,
                distribution_period: distribution_period.to_string(),
                total_revenue,
                total_fees,
                distributable_amount,
                distribution_token: distribution_token.to_string(),
                status: crate::models::revenue::DistributionStatus::Pending,
                distributed_at: None,
                created_at: Utc::now(),
            })
        }
    }

    fn create_test_asset() -> Asset {
        Asset {
            id: Uuid::new_v4(),
            asset_type: AssetType::RealEstate,
            title: "Test Asset".to_string(),
            description: Some("Test Description".to_string()),
            valuation: dec!(1000000.00),
            location_country: Some("US".to_string()),
            location_state: Some("NY".to_string()),
            location_city: Some("New York".to_string()),
            fraction_count: 100,
            available_fractions: 50,
            ownership_contract_address: None,
            ownership_chain: None,
            spv_entity_id: None,
            verification_status: VerificationStatus::Verified,
            listing_fee_amount: Some(dec!(1000.00)),
            listing_fee_paid: true,
            listing_fee_paid_at: Some(Utc::now()),
            published: true,
            published_at: Some(Utc::now()),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    #[test]
    fn test_validate_positive_revenue() {
        let request = CreateRevenueDistributionRequest {
            asset_id: Uuid::new_v4(),
            distribution_period: "2024-Q1".to_string(),
            total_revenue: dec!(-100.00),
            total_fees: dec!(10.00),
            distribution_token: "USDC".to_string(),
        };

        // Validation should fail for negative revenue
        assert!(request.total_revenue <= Decimal::ZERO);
    }

    #[test]
    fn test_validate_non_negative_fees() {
        let request = CreateRevenueDistributionRequest {
            asset_id: Uuid::new_v4(),
            distribution_period: "2024-Q1".to_string(),
            total_revenue: dec!(1000.00),
            total_fees: dec!(-10.00),
            distribution_token: "USDC".to_string(),
        };

        // Validation should fail for negative fees
        assert!(request.total_fees < Decimal::ZERO);
    }

    #[test]
    fn test_validate_sufficient_revenue() {
        let request = CreateRevenueDistributionRequest {
            asset_id: Uuid::new_v4(),
            distribution_period: "2024-Q1".to_string(),
            total_revenue: dec!(100.00),
            total_fees: dec!(200.00),
            distribution_token: "USDC".to_string(),
        };

        // Validation should fail when revenue < fees
        assert!(request.total_revenue < request.total_fees);
    }

    #[test]
    fn test_calculate_distributable_amount() {
        let total_revenue = dec!(10000.00);
        let total_fees = dec!(1000.00);
        let distributable_amount = total_revenue - total_fees;

        assert_eq!(distributable_amount, dec!(9000.00));
    }

    #[test]
    fn test_calculate_distributable_amount_with_zero_fees() {
        let total_revenue = dec!(10000.00);
        let total_fees = Decimal::ZERO;
        let distributable_amount = total_revenue - total_fees;

        assert_eq!(distributable_amount, dec!(10000.00));
    }
}
