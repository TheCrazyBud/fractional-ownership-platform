use anchor_lang::prelude::*;

/// Represents a sell order in the secondary market
/// Requirements: 5.1, 5.2
#[account]
pub struct SellOrder {
    /// Unique order ID
    pub order_id: u64,
    /// The seller's public key
    pub seller: Pubkey,
    /// The asset being sold
    pub asset: Pubkey,
    /// The ownership token mint
    pub mint: Pubkey,
    /// The escrow token account holding the locked tokens
    pub escrow_token_account: Pubkey,
    /// Number of tokens being sold
    pub amount: u64,
    /// Price per token in lamports (SOL) or smallest unit of payment token
    pub price_per_token: u64,
    /// Payment token mint (System Program pubkey for SOL, or SPL token mint)
    pub payment_token: Pubkey,
    /// Timestamp when order was created
    pub created_at: i64,
    /// Whether the order is still active
    pub is_active: bool,
    /// PDA bump seed
    pub bump: u8,
}

impl SellOrder {
    pub const INIT_SPACE: usize = 8 + // order_id
        32 + // seller
        32 + // asset
        32 + // mint
        32 + // escrow_token_account
        8 + // amount
        8 + // price_per_token
        32 + // payment_token
        8 + // created_at
        1 + // is_active
        1; // bump
}
