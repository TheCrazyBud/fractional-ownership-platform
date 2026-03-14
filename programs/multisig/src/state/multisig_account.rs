use anchor_lang::prelude::*;

/// MultiSig account that holds the configuration and state
#[account]
pub struct MultiSigAccount {
    /// The owners/signers of the multisig
    pub owners: Vec<Pubkey>,
    /// Number of signatures required to execute a transaction
    pub threshold: u64,
    /// Number of transactions submitted
    pub transaction_count: u64,
    /// Bump seed for PDA derivation
    pub bump: u8,
}

impl MultiSigAccount {
    /// Calculate the space needed for a MultiSigAccount
    pub fn space(owner_count: usize) -> usize {
        8 + // discriminator
        4 + (owner_count * 32) + // Vec<Pubkey>
        8 + // threshold
        8 + // transaction_count
        1 // bump
    }

    /// Check if an address is an owner
    pub fn is_owner(&self, address: &Pubkey) -> bool {
        self.owners.contains(address)
    }

    /// Validate that threshold is valid
    pub fn validate_threshold(&self) -> Result<()> {
        require!(
            self.threshold > 0 && self.threshold <= self.owners.len() as u64,
            MultiSigError::InvalidThreshold
        );
        Ok(())
    }
}

#[error_code]
pub enum MultiSigError {
    #[msg("Invalid threshold: must be > 0 and <= number of owners")]
    InvalidThreshold,
    #[msg("Not an owner of this multisig")]
    NotAnOwner,
    #[msg("Transaction already confirmed by this owner")]
    AlreadyConfirmed,
    #[msg("Transaction not confirmed by this owner")]
    NotConfirmed,
    #[msg("Transaction already executed")]
    AlreadyExecuted,
    #[msg("Insufficient confirmations to execute")]
    InsufficientConfirmations,
    #[msg("Duplicate owner addresses not allowed")]
    DuplicateOwner,
    #[msg("Maximum number of owners exceeded")]
    TooManyOwners,
}
