use anchor_lang::prelude::*;

#[account]
pub struct Asset {
    /// Authority that can manage the asset
    pub authority: Pubkey,
    /// Unique identifier for the asset
    pub asset_id: String,
    /// Total number of ownership fractions
    pub total_fractions: u64,
    /// Number of fractions minted so far
    pub minted_fractions: u64,
    /// URI pointing to asset metadata
    pub asset_uri: String,
    /// SPL Token mint for this asset
    pub mint: Pubkey,
    /// Holding period in days before transfer allowed
    pub holding_period_days: u64,
    /// Whether accredited investor status is required
    pub requires_accredited: bool,
    /// Timestamp when asset was created
    pub created_at: i64,
    /// Whether the asset is paused (circuit breaker)
    pub paused: bool,
    /// PDA bump seed
    pub bump: u8,
}

impl Asset {
    pub const INIT_SPACE: usize = 32 + // authority
        (4 + 64) + // asset_id (String with max 64 chars)
        8 + // total_fractions
        8 + // minted_fractions
        (4 + 200) + // asset_uri (String with max 200 chars)
        32 + // mint
        8 + // holding_period_days
        1 + // requires_accredited
        8 + // created_at
        1 + // paused
        1; // bump
}
