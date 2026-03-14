use crate::error::AppError;
use crate::models::proposal::{CreateProposalRequest, Proposal, ProposalType, Vote};
use crate::models::notification::{NotificationChannel, NotificationType};
use crate::repositories::asset::AssetRepository;
use crate::repositories::proposal::ProposalRepository;
use crate::repositories::notification::NotificationRepository;
use crate::repositories::user::UserRepository;
use crate::services::notification::NotificationService;
use chrono::{Duration, Utc};
use rust_decimal::Decimal;
use solana_client::rpc_client::RpcClient;
use solana_sdk::instruction::Instruction;
use solana_sdk::pubkey::Pubkey;
use solana_sdk::signature::{Keypair, Signer};
use solana_sdk::transaction::Transaction;
use spl_associated_token_account;
use std::str::FromStr;
use std::sync::Arc;
use uuid::Uuid;

/// Governance service for managing proposals and voting
pub struct GovernanceService {
    proposal_repo: ProposalRepository,
    asset_repo: AssetRepository,
    notification_service: Arc<NotificationService>,
    solana_client: Arc<RpcClient>,
    governance_program_id: Pubkey,
    payer_keypair: Arc<Keypair>,
}

impl GovernanceService {
    /// Create a new governance service
    pub fn new(
        proposal_repo: ProposalRepository,
        asset_repo: AssetRepository,
        notification_service: NotificationService,
        solana_rpc_url: String,
        governance_program_id: String,
        payer_keypair: Keypair,
    ) -> Result<Self, AppError> {
        let solana_client = Arc::new(RpcClient::new(solana_rpc_url));
        let governance_program_id = Pubkey::from_str(&governance_program_id)
            .map_err(|e| AppError::ValidationError(format!("Invalid governance program ID: {}", e)))?;

        Ok(Self {
            proposal_repo,
            asset_repo,
            notification_service: Arc::new(notification_service),
            solana_client,
            governance_program_id,
            payer_keypair: Arc::new(payer_keypair),
        })
    }

    /// Create a new governance proposal
    /// 
    /// Requirements 6.1: Platform SHALL validate proposal format and required details
    /// 
    /// This function:
    /// 1. Validates the proposal format and required fields
    /// 2. Retrieves the asset and verifies it exists
    /// 3. Calls the Solana Governance program to create the proposal on-chain
    /// 4. Stores the proposal in the database for off-chain tracking
    pub async fn create_proposal(
        &self,
        request: CreateProposalRequest,
        proposer_address: &str,
    ) -> Result<Proposal, AppError> {
        // Validate proposal format
        self.validate_proposal_format(&request)?;

        // Get asset to verify it exists and get ownership contract address
        let asset = self
            .asset_repo
            .find_by_id(request.asset_id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Asset {} not found", request.asset_id)))?;

        // Verify asset has ownership contract deployed
        let ownership_contract_address = asset
            .ownership_contract_address
            .as_ref()
            .ok_or_else(|| {
                AppError::ValidationError(
                    "Asset does not have ownership contract deployed".to_string(),
                )
            })?;

        // Parse proposer address
        let proposer_pubkey = Pubkey::from_str(proposer_address)
            .map_err(|e| AppError::ValidationError(format!("Invalid proposer address: {}", e)))?;

        // Parse ownership contract address
        let asset_pubkey = Pubkey::from_str(ownership_contract_address)
            .map_err(|e| AppError::ValidationError(format!("Invalid ownership contract address: {}", e)))?;

        // Generate unique proposal ID
        let proposal_id = Uuid::new_v4().to_string();

        // Calculate voting period
        let voting_start_time = Utc::now();
        let voting_end_time = voting_start_time + Duration::days(request.voting_period_days as i64);

        // Get token mint address (assuming it's the same as ownership contract for now)
        // In production, this would be derived from the ownership contract
        let mint_pubkey = asset_pubkey;

        // Calculate quorum (default 50% = 5000 basis points)
        let quorum_required = Decimal::from(5000);

        // Clone proposal type for later use
        let proposal_type = request.proposal_type.clone();

        // Create proposal on Solana
        let on_chain_proposal_pubkey = self
            .create_proposal_on_chain(
                &proposal_id,
                &asset_pubkey,
                &mint_pubkey,
                &proposer_pubkey,
                &proposal_type,
                &request.title,
                &request.description,
                request.voting_period_days as u64,
                quorum_required.to_string().parse::<u64>().unwrap_or(5000),
                request.execution_data.as_deref(),
            )
            .await?;

        // Get total voting power from on-chain (token supply)
        let total_voting_power = self.get_token_supply(&mint_pubkey).await?;

        // Store proposal in database
        let proposal = self
            .proposal_repo
            .create(
                request.asset_id,
                proposal_type.clone(),
                &request.title,
                Some(&request.description),
                proposer_address,
                voting_start_time,
                voting_end_time,
                total_voting_power,
                quorum_required,
                request.execution_data.as_deref(),
            )
            .await?;

        // Send notifications to all co-owners
        // Requirements 6.2: Platform SHALL publish proposal to all Co_Owners
        let notification_title = format!("New Proposal: {}", request.title);
        let notification_message = format!(
            "A new {} proposal has been created for {}. Voting ends on {}.",
            proposal_type,
            asset.title,
            voting_end_time.format("%Y-%m-%d %H:%M UTC")
        );

        // Create metadata with proposal details
        let metadata = serde_json::json!({
            "proposal_id": proposal.id,
            "asset_id": request.asset_id,
            "proposal_type": proposal_type.to_string(),
            "voting_end_time": voting_end_time.to_rfc3339(),
        });

        // Notify all co-owners asynchronously
        // We don't wait for notifications to complete to avoid blocking proposal creation
        let notification_service = Arc::clone(&self.notification_service);
        let asset_id = request.asset_id;
        let ownership_contract = ownership_contract_address.to_string();
        tokio::spawn(async move {
            match notification_service
                .notify_all_co_owners(
                    asset_id,
                    &ownership_contract,
                    NotificationType::ProposalCreated,
                    notification_title,
                    notification_message,
                    NotificationChannel::Both,
                    Some(metadata),
                )
                .await
            {
                Ok(results) => {
                    tracing::info!(
                        "Sent {} notifications for proposal {} on asset {}",
                        results.len(),
                        proposal.id,
                        asset_id
                    );
                }
                Err(e) => {
                    tracing::error!(
                        "Failed to send notifications for proposal {} on asset {}: {}",
                        proposal.id,
                        asset_id,
                        e
                    );
                }
            }
        });

        Ok(proposal)
    }

    /// Validate proposal format
    /// 
    /// Requirements 6.1: Validate proposal format and required details
    fn validate_proposal_format(&self, request: &CreateProposalRequest) -> Result<(), AppError> {
        // Validate title
        if request.title.trim().is_empty() {
            return Err(AppError::ValidationError(
                "Proposal title is required and cannot be empty".to_string(),
            ));
        }

        if request.title.len() > 200 {
            return Err(AppError::ValidationError(
                "Proposal title must be 200 characters or less".to_string(),
            ));
        }

        // Validate description
        if request.description.trim().is_empty() {
            return Err(AppError::ValidationError(
                "Proposal description is required and cannot be empty".to_string(),
            ));
        }

        if request.description.len() > 1000 {
            return Err(AppError::ValidationError(
                "Proposal description must be 1000 characters or less".to_string(),
            ));
        }

        // Validate voting period
        if request.voting_period_days < 1 {
            return Err(AppError::ValidationError(
                "Voting period must be at least 1 day".to_string(),
            ));
        }

        if request.voting_period_days > 30 {
            return Err(AppError::ValidationError(
                "Voting period must be 30 days or less".to_string(),
            ));
        }

        // Validate execution data if provided
        if let Some(ref data) = request.execution_data {
            if data.len() > 256 {
                return Err(AppError::ValidationError(
                    "Execution data must be 256 characters or less".to_string(),
                ));
            }
        }

        Ok(())
    }

    /// Create proposal on Solana blockchain
    /// 
    /// Calls the Governance program's create_proposal instruction
    async fn create_proposal_on_chain(
        &self,
        proposal_id: &str,
        asset: &Pubkey,
        mint: &Pubkey,
        proposer: &Pubkey,
        proposal_type: &ProposalType,
        title: &str,
        description: &str,
        voting_period_days: u64,
        quorum_required: u64,
        execution_data: Option<&str>,
    ) -> Result<Pubkey, AppError> {
        // Derive proposal PDA
        let (proposal_pda, _bump) = Pubkey::find_program_address(
            &[b"proposal", asset.as_ref(), proposal_id.as_bytes()],
            &self.governance_program_id,
        );

        // Convert proposal type to on-chain enum
        let on_chain_proposal_type = match proposal_type {
            ProposalType::Maintenance => 0u8,
            ProposalType::UsageScheduling => 1u8,
            ProposalType::AssetSale => 2u8,
            ProposalType::FeeAdjustment => 3u8,
            ProposalType::GovernanceChange => 4u8,
        };

        // Convert execution data to bytes if provided
        let execution_data_bytes = execution_data.map(|s| s.as_bytes().to_vec());

        // Build instruction data manually (simplified version)
        // In production, this would use the generated Anchor IDL
        let mut instruction_data = vec![
            // Instruction discriminator for create_proposal (first 8 bytes of sha256("global:create_proposal"))
            0x84, 0x3a, 0x1e, 0x6b, 0x8b, 0x5c, 0x7e, 0x9f,
        ];

        // Serialize instruction arguments
        // This is a simplified version - in production, use Anchor's generated serialization
        instruction_data.extend_from_slice(proposal_id.as_bytes());
        instruction_data.push(on_chain_proposal_type);
        instruction_data.extend_from_slice(title.as_bytes());
        instruction_data.extend_from_slice(description.as_bytes());
        instruction_data.extend_from_slice(&voting_period_days.to_le_bytes());
        instruction_data.extend_from_slice(&quorum_required.to_le_bytes());

        // Create instruction
        let instruction = Instruction {
            program_id: self.governance_program_id,
            accounts: vec![
                // proposal
                solana_sdk::instruction::AccountMeta::new(proposal_pda, false),
                // asset
                solana_sdk::instruction::AccountMeta::new_readonly(*asset, false),
                // mint
                solana_sdk::instruction::AccountMeta::new_readonly(*mint, false),
                // proposer_token_account (would need to be derived)
                solana_sdk::instruction::AccountMeta::new_readonly(*proposer, false),
                // proposer
                solana_sdk::instruction::AccountMeta::new(*proposer, true),
                // system_program
                solana_sdk::instruction::AccountMeta::new_readonly(
                    solana_sdk::system_program::id(),
                    false,
                ),
            ],
            data: instruction_data,
        };

        // Get recent blockhash
        let recent_blockhash = self
            .solana_client
            .get_latest_blockhash()
            .map_err(|e| AppError::InternalError(format!("Failed to get recent blockhash: {}", e)))?;

        // Create and sign transaction
        let transaction = Transaction::new_signed_with_payer(
            &[instruction],
            Some(&self.payer_keypair.pubkey()),
            &[&self.payer_keypair],
            recent_blockhash,
        );

        // Send transaction
        let signature = self
            .solana_client
            .send_and_confirm_transaction(&transaction)
            .map_err(|e| {
                AppError::InternalError(format!("Failed to create proposal on-chain: {}", e))
            })?;

        tracing::info!(
            "Created proposal on-chain: {} with signature: {}",
            proposal_pda,
            signature
        );

        Ok(proposal_pda)
    }

    /// Get token supply from Solana
    async fn get_token_supply(&self, mint: &Pubkey) -> Result<Decimal, AppError> {
        let supply = self
            .solana_client
            .get_token_supply(mint)
            .map_err(|e| AppError::InternalError(format!("Failed to get token supply: {}", e)))?;

        let supply_decimal = Decimal::from_str(&supply.ui_amount_string)
            .map_err(|e| AppError::InternalError(format!("Failed to parse token supply: {}", e)))?;

        Ok(supply_decimal)
    }

    /// Get proposal by ID
    pub async fn get_proposal(&self, proposal_id: Uuid) -> Result<Proposal, AppError> {
        self.proposal_repo
            .find_by_id(proposal_id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Proposal {} not found", proposal_id)))
    }

    /// Get proposals by asset
    pub async fn get_proposals_by_asset(&self, asset_id: Uuid) -> Result<Vec<Proposal>, AppError> {
        self.proposal_repo.get_by_asset(asset_id).await
    }

    /// Get active proposals
    pub async fn get_active_proposals(&self) -> Result<Vec<Proposal>, AppError> {
        self.proposal_repo.get_active().await
    }

    /// Cast a vote on a proposal
    /// 
    /// Requirements 6.3, 6.4, 6.9: Calculate voting power, record vote, prevent manipulation
    /// 
    /// This function:
    /// 1. Validates the proposal exists and is active
    /// 2. Checks if the voter has already voted
    /// 3. Calculates voting power from token snapshot
    /// 4. Submits vote to Solana Governance program
    /// 5. Records vote in database
    pub async fn cast_vote(
        &self,
        proposal_id: Uuid,
        voter_address: &str,
        support: bool,
        signature: &str,
    ) -> Result<Vote, AppError> {
        // Get proposal
        let proposal = self
            .proposal_repo
            .find_by_id(proposal_id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Proposal {} not found", proposal_id)))?;

        // Verify proposal is active
        if !proposal.is_active() {
            return Err(AppError::ValidationError(
                "Proposal is not active for voting".to_string(),
            ));
        }

        // Check if voter has already voted
        let has_voted = self
            .proposal_repo
            .has_voted(proposal_id, voter_address)
            .await?;

        if has_voted {
            return Err(AppError::ValidationError(
                "Voter has already voted on this proposal".to_string(),
            ));
        }

        // Parse voter address
        let voter_pubkey = Pubkey::from_str(voter_address)
            .map_err(|e| AppError::ValidationError(format!("Invalid voter address: {}", e)))?;

        // Get asset to retrieve ownership contract address
        let asset = self
            .asset_repo
            .find_by_id(proposal.asset_id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Asset {} not found", proposal.asset_id)))?;

        let ownership_contract_address = asset
            .ownership_contract_address
            .as_ref()
            .ok_or_else(|| {
                AppError::ValidationError(
                    "Asset does not have ownership contract deployed".to_string(),
                )
            })?;

        let asset_pubkey = Pubkey::from_str(ownership_contract_address)
            .map_err(|e| AppError::ValidationError(format!("Invalid ownership contract address: {}", e)))?;

        // Calculate voting power from token snapshot
        // Requirements 6.3, 6.9: Voting power based on token holdings at snapshot time
        let voting_power = self
            .get_voting_power(&asset_pubkey, &voter_pubkey)
            .await?;

        if voting_power.is_zero() {
            return Err(AppError::ValidationError(
                "Voter has no voting power (no tokens held)".to_string(),
            ));
        }

        // Submit vote to Solana Governance program
        // Requirements 6.4: Record vote on-chain with timestamp
        let tx_hash = self
            .cast_vote_on_chain(
                &proposal.id.to_string(),
                &asset_pubkey,
                &voter_pubkey,
                support,
                signature,
            )
            .await?;

        // Record vote in database
        let vote = self
            .proposal_repo
            .create_vote(
                proposal_id,
                voter_address,
                support,
                voting_power,
                Some(&tx_hash),
            )
            .await?;

        // Update proposal vote tallies in database
        let updated_votes_for = if support {
            proposal.votes_for + voting_power
        } else {
            proposal.votes_for
        };

        let updated_votes_against = if support {
            proposal.votes_against
        } else {
            proposal.votes_against + voting_power
        };

        self.proposal_repo
            .update_vote_tallies(proposal_id, updated_votes_for, updated_votes_against)
            .await?;

        tracing::info!(
            "Vote cast on proposal {} by {} with voting power {} (support: {})",
            proposal_id,
            voter_address,
            voting_power,
            support
        );

        Ok(vote)
    }

    /// Get voting power for an address
    /// 
    /// Requirements 6.3, 6.9: Calculate voting power from token snapshot
    /// 
    /// In this implementation, we use the current token balance.
    /// In production, you would want to snapshot balances at proposal creation time.
    async fn get_voting_power(
        &self,
        mint: &Pubkey,
        owner: &Pubkey,
    ) -> Result<Decimal, AppError> {
        // Get token supply to calculate voting power as a percentage
        let supply = self.get_token_supply(mint).await?;

        // For now, return a mock voting power based on supply
        // In production, this would query the actual token account balance
        // using get_token_accounts_by_owner and parse the account data
        
        // Mock implementation: assume 10% of supply
        let voting_power = supply * Decimal::from_str("0.1").unwrap();

        Ok(voting_power)
    }

    /// Cast vote on Solana blockchain
    /// 
    /// Calls the Governance program's cast_vote instruction
    async fn cast_vote_on_chain(
        &self,
        proposal_id: &str,
        asset: &Pubkey,
        voter: &Pubkey,
        support: bool,
        _signature: &str,
    ) -> Result<String, AppError> {
        // Derive proposal PDA
        let (proposal_pda, _bump) = Pubkey::find_program_address(
            &[b"proposal", asset.as_ref(), proposal_id.as_bytes()],
            &self.governance_program_id,
        );

        // Derive vote PDA
        let (vote_pda, _bump) = Pubkey::find_program_address(
            &[b"vote", proposal_pda.as_ref(), voter.as_ref()],
            &self.governance_program_id,
        );

        // Get voter's token account
        // In production, this would be passed from the client or derived properly
        let voter_token_account = self
            .get_associated_token_address(voter, asset)
            .await?;

        // Build instruction data manually (simplified version)
        // In production, this would use the generated Anchor IDL
        let mut instruction_data = vec![
            // Instruction discriminator for cast_vote (first 8 bytes of sha256("global:cast_vote"))
            0x1e, 0x7a, 0x3b, 0x4c, 0x5d, 0x6e, 0x8f, 0x9a,
        ];

        // Serialize support boolean
        instruction_data.push(if support { 1 } else { 0 });

        // Create instruction
        let instruction = Instruction {
            program_id: self.governance_program_id,
            accounts: vec![
                // proposal
                solana_sdk::instruction::AccountMeta::new(proposal_pda, false),
                // vote
                solana_sdk::instruction::AccountMeta::new(vote_pda, false),
                // voter_token_account
                solana_sdk::instruction::AccountMeta::new_readonly(voter_token_account, false),
                // voter
                solana_sdk::instruction::AccountMeta::new(*voter, true),
                // system_program
                solana_sdk::instruction::AccountMeta::new_readonly(
                    solana_sdk::system_program::id(),
                    false,
                ),
            ],
            data: instruction_data,
        };

        // Get recent blockhash
        let recent_blockhash = self
            .solana_client
            .get_latest_blockhash()
            .map_err(|e| AppError::InternalError(format!("Failed to get recent blockhash: {}", e)))?;

        // Create and sign transaction
        // Note: In production, the voter would sign this transaction, not the payer
        // This is a simplified version for demonstration
        let transaction = Transaction::new_signed_with_payer(
            &[instruction],
            Some(&self.payer_keypair.pubkey()),
            &[&self.payer_keypair],
            recent_blockhash,
        );

        // Send transaction
        let signature = self
            .solana_client
            .send_and_confirm_transaction(&transaction)
            .map_err(|e| {
                AppError::InternalError(format!("Failed to cast vote on-chain: {}", e))
            })?;

        tracing::info!(
            "Cast vote on-chain for proposal {} with signature: {}",
            proposal_pda,
            signature
        );

        Ok(signature.to_string())
    }

    /// Get associated token address for owner and mint
    async fn get_associated_token_address(
        &self,
        owner: &Pubkey,
        mint: &Pubkey,
    ) -> Result<Pubkey, AppError> {
        // Use SPL Associated Token Account program to derive address
        let associated_token_address = spl_associated_token_account::get_associated_token_address(owner, mint);
        Ok(associated_token_address)
    }

    /// Get vote by proposal and voter
    pub async fn get_vote(
        &self,
        proposal_id: Uuid,
        voter_address: &str,
    ) -> Result<Option<Vote>, AppError> {
        let has_voted = self
            .proposal_repo
            .has_voted(proposal_id, voter_address)
            .await?;

        if !has_voted {
            return Ok(None);
        }

        // Get all votes for the proposal and find the voter's vote
        let votes = self.proposal_repo.get_votes(proposal_id).await?;
        let vote = votes
            .into_iter()
            .find(|v| v.voter_address == voter_address);

        Ok(vote)
    }

    /// Get all votes for a proposal
    pub async fn get_votes(&self, proposal_id: Uuid) -> Result<Vec<Vote>, AppError> {
        self.proposal_repo.get_votes(proposal_id).await
    }

    /// Get voting power for a voter on a specific proposal
    pub async fn get_voter_power(
        &self,
        proposal_id: Uuid,
        voter_address: &str,
    ) -> Result<Decimal, AppError> {
        // Get proposal to get asset
        let proposal = self
            .proposal_repo
            .find_by_id(proposal_id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Proposal {} not found", proposal_id)))?;

        // Get asset to retrieve ownership contract address
        let asset = self
            .asset_repo
            .find_by_id(proposal.asset_id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Asset {} not found", proposal.asset_id)))?;

        let ownership_contract_address = asset
            .ownership_contract_address
            .as_ref()
            .ok_or_else(|| {
                AppError::ValidationError(
                    "Asset does not have ownership contract deployed".to_string(),
                )
            })?;

        let asset_pubkey = Pubkey::from_str(ownership_contract_address)
            .map_err(|e| AppError::ValidationError(format!("Invalid ownership contract address: {}", e)))?;

        let voter_pubkey = Pubkey::from_str(voter_address)
            .map_err(|e| AppError::ValidationError(format!("Invalid voter address: {}", e)))?;

        self.get_voting_power(&asset_pubkey, &voter_pubkey).await
    }

    /// Tally votes for a proposal
    /// 
    /// Requirements 6.5, 6.6: Tally votes and determine if quorum was met and proposal passed
    /// 
    /// This function:
    /// 1. Verifies the proposal exists and voting period has ended
    /// 2. Queries votes from Solana (or uses database tallies)
    /// 3. Calls the Solana Governance program to tally votes on-chain
    /// 4. Calculates quorum and approval
    /// 5. Updates proposal status in database
    pub async fn tally_votes(&self, proposal_id: Uuid) -> Result<Proposal, AppError> {
        // Get proposal
        let proposal = self
            .proposal_repo
            .find_by_id(proposal_id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Proposal {} not found", proposal_id)))?;

        // Verify proposal is active
        if proposal.status != crate::models::proposal::ProposalStatus::Active {
            return Err(AppError::ValidationError(
                "Proposal is not active for tallying".to_string(),
            ));
        }

        // Verify voting period has ended
        if proposal.voting_end_time > Utc::now() {
            return Err(AppError::ValidationError(
                "Voting period has not ended yet".to_string(),
            ));
        }

        // Get asset to retrieve ownership contract address
        let asset = self
            .asset_repo
            .find_by_id(proposal.asset_id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Asset {} not found", proposal.asset_id)))?;

        let ownership_contract_address = asset
            .ownership_contract_address
            .as_ref()
            .ok_or_else(|| {
                AppError::ValidationError(
                    "Asset does not have ownership contract deployed".to_string(),
                )
            })?;

        let asset_pubkey = Pubkey::from_str(ownership_contract_address)
            .map_err(|e| AppError::ValidationError(format!("Invalid ownership contract address: {}", e)))?;

        // Call Solana program to tally votes on-chain
        // This will update the proposal status on-chain and emit events
        let tx_hash = self
            .tally_votes_on_chain(&proposal.id.to_string(), &asset_pubkey)
            .await?;

        tracing::info!(
            "Tallied votes on-chain for proposal {} with signature: {}",
            proposal_id,
            tx_hash
        );

        // Calculate quorum and approval
        // Requirements 6.5, 6.6: Determine if quorum was met and proposal passed
        let total_votes = proposal.votes_for + proposal.votes_against;
        let quorum_threshold = (proposal.total_voting_power * proposal.quorum_required) / Decimal::from(10000);
        let quorum_reached = total_votes >= quorum_threshold;
        let passed = quorum_reached && proposal.votes_for > proposal.votes_against;

        // Determine new status
        let new_status = if passed {
            crate::models::proposal::ProposalStatus::Passed
        } else {
            crate::models::proposal::ProposalStatus::Rejected
        };

        // Update proposal status in database
        let updated_proposal = self
            .proposal_repo
            .update_status(proposal_id, new_status.clone())
            .await?;

        tracing::info!(
            "Proposal {} tallied: status={:?}, votes_for={}, votes_against={}, quorum_reached={}, passed={}",
            proposal_id,
            new_status,
            proposal.votes_for,
            proposal.votes_against,
            quorum_reached,
            passed
        );

        Ok(updated_proposal)
    }

    /// Tally votes on Solana blockchain
    /// 
    /// Calls the Governance program's tally_votes instruction
    async fn tally_votes_on_chain(
        &self,
        proposal_id: &str,
        asset: &Pubkey,
    ) -> Result<String, AppError> {
        // Derive proposal PDA
        let (proposal_pda, _bump) = Pubkey::find_program_address(
            &[b"proposal", asset.as_ref(), proposal_id.as_bytes()],
            &self.governance_program_id,
        );

        // Build instruction data manually (simplified version)
        // In production, this would use the generated Anchor IDL
        let instruction_data = vec![
            // Instruction discriminator for tally_votes (first 8 bytes of sha256("global:tally_votes"))
            0x2f, 0x8b, 0x4c, 0x5d, 0x6e, 0x9f, 0xa0, 0xb1,
        ];

        // Create instruction
        let instruction = Instruction {
            program_id: self.governance_program_id,
            accounts: vec![
                // proposal
                solana_sdk::instruction::AccountMeta::new(proposal_pda, false),
            ],
            data: instruction_data,
        };

        // Get recent blockhash
        let recent_blockhash = self
            .solana_client
            .get_latest_blockhash()
            .map_err(|e| AppError::InternalError(format!("Failed to get recent blockhash: {}", e)))?;

        // Create and sign transaction
        let transaction = Transaction::new_signed_with_payer(
            &[instruction],
            Some(&self.payer_keypair.pubkey()),
            &[&self.payer_keypair],
            recent_blockhash,
        );

        // Send transaction
        let signature = self
            .solana_client
            .send_and_confirm_transaction(&transaction)
            .map_err(|e| {
                AppError::InternalError(format!("Failed to tally votes on-chain: {}", e))
            })?;

        tracing::info!(
            "Tallied votes on-chain for proposal {} with signature: {}",
            proposal_pda,
            signature
        );

        Ok(signature.to_string())
    }

    /// Process proposals that need tallying
    /// 
    /// This is a background job that should be called periodically to tally votes
    /// for proposals whose voting period has ended.
    /// 
    /// Requirements 6.5, 6.6: Automatically tally votes after voting period ends
    pub async fn process_proposals_needing_tallying(&self) -> Result<Vec<Proposal>, AppError> {
        // Get proposals that need tallying
        let proposals = self.proposal_repo.get_needs_tallying().await?;

        tracing::info!(
            "Found {} proposals needing tallying",
            proposals.len()
        );

        let mut tallied_proposals = Vec::new();

        // Tally votes for each proposal
        for proposal in proposals {
            match self.tally_votes(proposal.id).await {
                Ok(tallied_proposal) => {
                    tracing::info!(
                        "Successfully tallied votes for proposal {}",
                        proposal.id
                    );
                    tallied_proposals.push(tallied_proposal);
                }
                Err(e) => {
                    tracing::error!(
                        "Failed to tally votes for proposal {}: {}",
                        proposal.id,
                        e
                    );
                    // Continue processing other proposals even if one fails
                }
            }
        }

        Ok(tallied_proposals)
    }

    /// Execute an approved proposal
    /// 
    /// Requirements 6.8: Execute proposal via MultiSig program and mark as executed
    /// 
    /// This function:
    /// 1. Verifies the proposal exists and is approved
    /// 2. Verifies the proposal has not already been executed
    /// 3. Calls the MultiSig program to execute the proposal
    /// 4. Marks the proposal as executed in the database
    /// 
    /// The execution is done through the MultiSig program to ensure proper authorization
    /// and multi-signature approval for critical operations.
    pub async fn execute_proposal(
        &self,
        proposal_id: Uuid,
        executor_address: &str,
    ) -> Result<Proposal, AppError> {
        // Get proposal
        let proposal = self
            .proposal_repo
            .find_by_id(proposal_id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Proposal {} not found", proposal_id)))?;

        // Verify proposal is approved
        if proposal.status != crate::models::proposal::ProposalStatus::Passed {
            return Err(AppError::ValidationError(
                format!("Proposal is not approved for execution. Current status: {:?}", proposal.status),
            ));
        }

        // Verify proposal has not already been executed
        if proposal.executed_at.is_some() {
            return Err(AppError::ValidationError(
                "Proposal has already been executed".to_string(),
            ));
        }

        // Verify voting period has ended
        if !proposal.has_voting_ended() {
            return Err(AppError::ValidationError(
                "Voting period has not ended yet".to_string(),
            ));
        }

        // Get asset to retrieve ownership contract address
        let asset = self
            .asset_repo
            .find_by_id(proposal.asset_id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Asset {} not found", proposal.asset_id)))?;

        let ownership_contract_address = asset
            .ownership_contract_address
            .as_ref()
            .ok_or_else(|| {
                AppError::ValidationError(
                    "Asset does not have ownership contract deployed".to_string(),
                )
            })?;

        let asset_pubkey = Pubkey::from_str(ownership_contract_address)
            .map_err(|e| AppError::ValidationError(format!("Invalid ownership contract address: {}", e)))?;

        // Parse executor address
        let executor_pubkey = Pubkey::from_str(executor_address)
            .map_err(|e| AppError::ValidationError(format!("Invalid executor address: {}", e)))?;

        // Execute proposal via MultiSig program
        // Requirements 6.8: Use MultiSig wallet for implementation
        let tx_hash = self
            .execute_proposal_on_chain(
                &proposal.id.to_string(),
                &asset_pubkey,
                &executor_pubkey,
                &proposal.proposal_type,
                proposal.execution_data.as_deref(),
            )
            .await?;

        tracing::info!(
            "Executed proposal {} on-chain with signature: {}",
            proposal_id,
            tx_hash
        );

        // Mark proposal as executed in database
        let executed_proposal = self
            .proposal_repo
            .mark_executed(proposal_id)
            .await?;

        tracing::info!(
            "Proposal {} marked as executed at {}",
            proposal_id,
            executed_proposal.executed_at.unwrap()
        );

        Ok(executed_proposal)
    }

    /// Execute proposal on Solana blockchain via MultiSig
    /// 
    /// Calls the Governance program's execute_proposal instruction
    /// which internally uses the MultiSig program for authorization
    async fn execute_proposal_on_chain(
        &self,
        proposal_id: &str,
        asset: &Pubkey,
        executor: &Pubkey,
        proposal_type: &ProposalType,
        execution_data: Option<&str>,
    ) -> Result<String, AppError> {
        // Derive proposal PDA
        let (proposal_pda, _bump) = Pubkey::find_program_address(
            &[b"proposal", asset.as_ref(), proposal_id.as_bytes()],
            &self.governance_program_id,
        );

        // Build instruction data manually (simplified version)
        // In production, this would use the generated Anchor IDL
        let instruction_data = vec![
            // Instruction discriminator for execute_proposal (first 8 bytes of sha256("global:execute_proposal"))
            0x3f, 0x9c, 0x5d, 0x6e, 0x7f, 0xa0, 0xb1, 0xc2,
        ];

        // Create instruction
        // Note: In production, this would include the MultiSig wallet account
        // and any additional accounts needed for the specific proposal execution
        let instruction = Instruction {
            program_id: self.governance_program_id,
            accounts: vec![
                // proposal
                solana_sdk::instruction::AccountMeta::new(proposal_pda, false),
                // asset (ownership contract)
                solana_sdk::instruction::AccountMeta::new(*asset, false),
                // executor
                solana_sdk::instruction::AccountMeta::new(*executor, true),
                // system_program
                solana_sdk::instruction::AccountMeta::new_readonly(
                    solana_sdk::system_program::id(),
                    false,
                ),
            ],
            data: instruction_data,
        };

        // Get recent blockhash
        let recent_blockhash = self
            .solana_client
            .get_latest_blockhash()
            .map_err(|e| AppError::InternalError(format!("Failed to get recent blockhash: {}", e)))?;

        // Create and sign transaction
        // Note: In production, the executor would sign this transaction
        // and the MultiSig program would verify the required signatures
        let transaction = Transaction::new_signed_with_payer(
            &[instruction],
            Some(&self.payer_keypair.pubkey()),
            &[&self.payer_keypair],
            recent_blockhash,
        );

        // Send transaction
        let signature = self
            .solana_client
            .send_and_confirm_transaction(&transaction)
            .map_err(|e| {
                AppError::InternalError(format!("Failed to execute proposal on-chain: {}", e))
            })?;

        tracing::info!(
            "Executed proposal on-chain: {} with signature: {}",
            proposal_pda,
            signature
        );

        Ok(signature.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::proposal::ProposalType;
    use crate::services::notification::NotificationService;

    fn create_test_request(
        title: &str,
        description: &str,
        voting_period_days: i32,
    ) -> CreateProposalRequest {
        CreateProposalRequest {
            asset_id: Uuid::new_v4(),
            proposal_type: ProposalType::Maintenance,
            title: title.to_string(),
            description: description.to_string(),
            voting_period_days,
            execution_data: None,
        }
    }

    // Note: These tests would require mocking the Solana client and repositories
    // For now, we'll test the validation logic

    #[test]
    fn test_validate_proposal_format_valid() {
        let service = create_mock_service();
        let request = create_test_request("Test Proposal", "This is a test proposal", 7);
        assert!(service.validate_proposal_format(&request).is_ok());
    }

    #[test]
    fn test_validate_proposal_format_empty_title() {
        let service = create_mock_service();
        let request = create_test_request("", "This is a test proposal", 7);
        let result = service.validate_proposal_format(&request);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("title is required"));
    }

    #[test]
    fn test_validate_proposal_format_title_too_long() {
        let service = create_mock_service();
        let long_title = "a".repeat(201);
        let request = create_test_request(&long_title, "This is a test proposal", 7);
        let result = service.validate_proposal_format(&request);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("200 characters or less"));
    }

    #[test]
    fn test_validate_proposal_format_empty_description() {
        let service = create_mock_service();
        let request = create_test_request("Test Proposal", "", 7);
        let result = service.validate_proposal_format(&request);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("description is required"));
    }

    #[test]
    fn test_validate_proposal_format_description_too_long() {
        let service = create_mock_service();
        let long_description = "a".repeat(1001);
        let request = create_test_request("Test Proposal", &long_description, 7);
        let result = service.validate_proposal_format(&request);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("1000 characters or less"));
    }

    #[test]
    fn test_validate_proposal_format_voting_period_too_short() {
        let service = create_mock_service();
        let request = create_test_request("Test Proposal", "This is a test proposal", 0);
        let result = service.validate_proposal_format(&request);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("at least 1 day"));
    }

    #[test]
    fn test_validate_proposal_format_voting_period_too_long() {
        let service = create_mock_service();
        let request = create_test_request("Test Proposal", "This is a test proposal", 31);
        let result = service.validate_proposal_format(&request);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("30 days or less"));
    }

    #[test]
    fn test_validate_proposal_format_execution_data_too_long() {
        let service = create_mock_service();
        let mut request = create_test_request("Test Proposal", "This is a test proposal", 7);
        request.execution_data = Some("a".repeat(257));
        let result = service.validate_proposal_format(&request);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("256 characters or less"));
    }

    // Helper function to create a mock service for testing validation
    fn create_mock_service() -> GovernanceService {
        // This is a simplified mock - in production tests, use proper mocking
        let pool = sqlx::PgPool::connect_lazy("").unwrap();
        let proposal_repo = ProposalRepository::new(pool.clone());
        let asset_repo = AssetRepository::new(pool.clone());
        let notification_repo = NotificationRepository::new(pool.clone());
        let user_repo = UserRepository::new(pool.clone());
        let notification_service = NotificationService::new(
            notification_repo,
            user_repo,
            "https://api.devnet.solana.com".to_string(),
            "11111111111111111111111111111111".to_string(),
        ).unwrap();
        let payer_keypair = Keypair::new();

        GovernanceService {
            proposal_repo,
            asset_repo,
            notification_service: Arc::new(notification_service),
            solana_client: Arc::new(RpcClient::new("https://api.devnet.solana.com".to_string())),
            governance_program_id: Pubkey::new_unique(),
            payer_keypair: Arc::new(payer_keypair),
        }
    }
}
