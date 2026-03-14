use anchor_lang::prelude::*;

#[account]
pub struct OwnershipRecord {
    /// The asset this ownership record belongs to
    pub asset: Pubkey,
    /// The owner of these tokens
    pub owner: Pubkey,
    /// Number of tokens owned
    pub amount: u64,
    /// Timestamp when tokens were acquired
    pub acquired_at: i64,
    /// PDA bump seed
    pub bump: u8,
}

impl OwnershipRecord {
    pub const INIT_SPACE: usize = 32 + // asset
        32 + // owner
        8 + // amount
        8 + // acquired_at
        1; // bump
}
