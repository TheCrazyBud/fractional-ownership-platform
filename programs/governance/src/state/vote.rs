use anchor_lang::prelude::*;

#[account]
pub struct Vote {
    /// The proposal this vote is for
    pub proposal: Pubkey,
    /// The voter's address
    pub voter: Pubkey,
    /// Whether the vote is in support (true) or against (false)
    pub support: bool,
    /// Voting power at the time of the vote (snapshot)
    pub voting_power: u64,
    /// Timestamp when the vote was cast
    pub voted_at: i64,
    /// PDA bump seed
    pub bump: u8,
}

impl Vote {
    pub const INIT_SPACE: usize = 32 + // proposal
        32 + // voter
        1 + // support
        8 + // voting_power
        8 + // voted_at
        1; // bump
}
