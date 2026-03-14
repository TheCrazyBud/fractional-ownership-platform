use anchor_lang::prelude::*;

pub mod instructions;
pub mod state;

use instructions::*;
use state::TransactionAccount;

// Placeholder program ID - will be replaced with actual ID after deployment
declare_id!("4yXKvPMKZmYKVWjKdW8qU3qU8zU8zU8zU8zU8zU8zU8z");

#[program]
pub mod multisig {
    use super::*;

    /// Initialize a new multisig wallet
    /// 
    /// # Arguments
    /// * `owners` - List of public keys that will be owners of the multisig
    /// * `threshold` - Number of confirmations required to execute a transaction
    /// 
    /// # Requirements
    /// - Validates: Requirements 2.6, 12.2
    pub fn initialize(ctx: Context<Initialize>, owners: Vec<Pubkey>, threshold: u64) -> Result<()> {
        instructions::initialize(ctx, owners, threshold)
    }

    /// Submit a new transaction for approval
    /// 
    /// # Arguments
    /// * `program_id` - The program to call when executing the transaction
    /// * `accounts` - The accounts required for the transaction
    /// * `data` - The instruction data for the transaction
    /// 
    /// # Requirements
    /// - Validates: Requirements 2.6, 6.8, 12.2
    pub fn submit_transaction(
        ctx: Context<SubmitTransaction>,
        program_id: Pubkey,
        accounts: Vec<TransactionAccount>,
        data: Vec<u8>,
    ) -> Result<()> {
        instructions::submit_transaction(ctx, program_id, accounts, data)
    }

    /// Confirm a pending transaction
    /// 
    /// # Arguments
    /// * None - Uses the transaction and owner from context
    /// 
    /// # Requirements
    /// - Validates: Requirements 2.6, 6.8, 12.2
    pub fn confirm_transaction(ctx: Context<ConfirmTransaction>) -> Result<()> {
        instructions::confirm_transaction(ctx)
    }

    /// Revoke a previous confirmation
    /// 
    /// # Arguments
    /// * None - Uses the transaction and owner from context
    /// 
    /// # Requirements
    /// - Validates: Requirements 2.6, 6.8, 12.2
    pub fn revoke_confirmation(ctx: Context<RevokeConfirmation>) -> Result<()> {
        instructions::revoke_confirmation(ctx)
    }

    /// Execute a transaction that has reached the threshold
    /// 
    /// # Arguments
    /// * None - Uses the transaction from context
    /// 
    /// # Requirements
    /// - Validates: Requirements 2.6, 6.8, 12.2
    /// - Property 9: Administrative Function Access Control
    pub fn execute_transaction(ctx: Context<ExecuteTransaction>) -> Result<()> {
        instructions::execute_transaction(ctx)
    }

    /// Add a new owner to the multisig
    /// 
    /// # Arguments
    /// * `new_owner` - The public key of the new owner to add
    /// 
    /// # Requirements
    /// - Validates: Requirements 2.6, 12.2
    /// - Must be called via multisig execution
    pub fn add_owner(ctx: Context<AddOwner>, new_owner: Pubkey) -> Result<()> {
        instructions::add_owner(ctx, new_owner)
    }

    /// Remove an owner from the multisig
    /// 
    /// # Arguments
    /// * `owner_to_remove` - The public key of the owner to remove
    /// 
    /// # Requirements
    /// - Validates: Requirements 2.6, 12.2
    /// - Must be called via multisig execution
    pub fn remove_owner(ctx: Context<RemoveOwner>, owner_to_remove: Pubkey) -> Result<()> {
        instructions::remove_owner(ctx, owner_to_remove)
    }

    /// Change the threshold for transaction execution
    /// 
    /// # Arguments
    /// * `new_threshold` - The new threshold value
    /// 
    /// # Requirements
    /// - Validates: Requirements 2.6, 12.2
    /// - Must be called via multisig execution
    pub fn change_threshold(ctx: Context<ChangeThreshold>, new_threshold: u64) -> Result<()> {
        instructions::change_threshold(ctx, new_threshold)
    }
}
