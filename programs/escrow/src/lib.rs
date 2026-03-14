use anchor_lang::prelude::*;

pub mod instructions;
pub mod state;

use instructions::*;
use state::*;

// Placeholder program ID - will be replaced with actual ID after deployment
declare_id!("2yXKvPMKZmYKVWjKdW8qU3qU8zU8zU8zU8zU8zU8zU8z");

#[program]
pub mod escrow {
    use super::*;

    /// Create a sell order and lock tokens in escrow
    /// Requirements: 5.1, 5.2
    pub fn create_sell_order(
        ctx: Context<CreateSellOrder>,
        order_id: u64,
        amount: u64,
        price_per_token: u64,
    ) -> Result<()> {
        instructions::create_sell_order::create_sell_order(ctx, order_id, amount, price_per_token)
    }

    /// Fill a buy order by purchasing tokens from escrow
    /// Requirements: 5.4, 5.5, 5.6
    pub fn fill_buy_order(
        ctx: Context<FillBuyOrder>,
        order_id: u64,
        platform_fee_bps: u16,
    ) -> Result<()> {
        instructions::fill_buy_order::fill_buy_order(ctx, order_id, platform_fee_bps)
    }

    /// Cancel a sell order and return tokens to seller
    /// Requirements: 5.6
    pub fn cancel_order(ctx: Context<CancelOrder>, order_id: u64) -> Result<()> {
        instructions::cancel_order::cancel_order(ctx, order_id)
    }
}

// ============================================================================
// Error Codes
// ============================================================================

#[error_code]
pub enum ErrorCode {
    #[msg("Invalid amount: must be greater than 0")]
    InvalidAmount,

    #[msg("Invalid price: must be greater than 0")]
    InvalidPrice,

    #[msg("Insufficient balance")]
    InsufficientBalance,

    #[msg("Invalid owner")]
    InvalidOwner,

    #[msg("Invalid mint")]
    InvalidMint,

    #[msg("Order is not active")]
    OrderNotActive,

    #[msg("Invalid fee: must be <= 10000 basis points")]
    InvalidFee,

    #[msg("Math overflow")]
    MathOverflow,

    #[msg("Missing payment account")]
    MissingPaymentAccount,

    #[msg("Invalid escrow account")]
    InvalidEscrowAccount,

    #[msg("Unauthorized cancellation: only seller can cancel")]
    UnauthorizedCancellation,
}
