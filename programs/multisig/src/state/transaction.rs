use anchor_lang::prelude::*;

/// Transaction submitted to the multisig for approval
#[account]
pub struct Transaction {
    /// The multisig account this transaction belongs to
    pub multisig: Pubkey,
    /// Transaction ID (sequential)
    pub transaction_id: u64,
    /// The program to execute
    pub program_id: Pubkey,
    /// Accounts required for the transaction
    pub accounts: Vec<TransactionAccount>,
    /// Instruction data
    pub data: Vec<u8>,
    /// Owners who have confirmed this transaction
    pub confirmations: Vec<bool>,
    /// Whether the transaction has been executed
    pub executed: bool,
    /// Bump seed for PDA derivation
    pub bump: u8,
}

/// Account metadata for a transaction
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug)]
pub struct TransactionAccount {
    pub pubkey: Pubkey,
    pub is_signer: bool,
    pub is_writable: bool,
}

impl Transaction {
    /// Calculate the space needed for a Transaction
    pub fn space(owner_count: usize, account_count: usize, data_len: usize) -> usize {
        8 + // discriminator
        32 + // multisig
        8 + // transaction_id
        32 + // program_id
        4 + (account_count * (32 + 1 + 1)) + // Vec<TransactionAccount>
        4 + data_len + // Vec<u8> data
        4 + owner_count + // Vec<bool> confirmations
        1 + // executed
        1 // bump
    }

    /// Get the number of confirmations
    pub fn confirmation_count(&self) -> u64 {
        self.confirmations.iter().filter(|&&c| c).count() as u64
    }

    /// Check if an owner has confirmed
    pub fn is_confirmed_by(&self, owner_index: usize) -> bool {
        self.confirmations.get(owner_index).copied().unwrap_or(false)
    }

    /// Confirm by owner index
    pub fn confirm(&mut self, owner_index: usize) -> Result<()> {
        require!(!self.executed, crate::state::MultiSigError::AlreadyExecuted);
        require!(
            !self.is_confirmed_by(owner_index),
            crate::state::MultiSigError::AlreadyConfirmed
        );
        
        if let Some(confirmation) = self.confirmations.get_mut(owner_index) {
            *confirmation = true;
        }
        
        Ok(())
    }

    /// Revoke confirmation by owner index
    pub fn revoke(&mut self, owner_index: usize) -> Result<()> {
        require!(!self.executed, crate::state::MultiSigError::AlreadyExecuted);
        require!(
            self.is_confirmed_by(owner_index),
            crate::state::MultiSigError::NotConfirmed
        );
        
        if let Some(confirmation) = self.confirmations.get_mut(owner_index) {
            *confirmation = false;
        }
        
        Ok(())
    }

    /// Check if transaction has enough confirmations to execute
    pub fn can_execute(&self, threshold: u64) -> bool {
        !self.executed && self.confirmation_count() >= threshold
    }
}
