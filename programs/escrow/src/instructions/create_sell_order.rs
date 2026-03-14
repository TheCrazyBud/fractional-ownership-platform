use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};
use crate::state::SellOrder;
use crate::ErrorCode;

/// Create a sell order and lock tokens in escrow
/// Requirements: 5.1, 5.2
pub fn create_sell_order(
    ctx: Context<CreateSellOrder>,
    order_id: u64,
    amount: u64,
    price_per_token: u64,
) -> Result<()> {
    let clock = Clock::get()?;

    require!(amount > 0, ErrorCode::InvalidAmount);
    require!(price_per_token > 0, ErrorCode::InvalidPrice);

    // Verify seller has sufficient tokens
    require!(
        ctx.accounts.seller_token_account.amount >= amount,
        ErrorCode::InsufficientBalance
    );

    // Transfer tokens from seller to escrow
    let cpi_accounts = Transfer {
        from: ctx.accounts.seller_token_account.to_account_info(),
        to: ctx.accounts.escrow_token_account.to_account_info(),
        authority: ctx.accounts.seller.to_account_info(),
    };
    let cpi_program = ctx.accounts.token_program.to_account_info();
    let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);

    token::transfer(cpi_ctx, amount)?;

    // Initialize sell order
    let sell_order = &mut ctx.accounts.sell_order;
    sell_order.order_id = order_id;
    sell_order.seller = ctx.accounts.seller.key();
    sell_order.asset = ctx.accounts.asset.key();
    sell_order.mint = ctx.accounts.mint.key();
    sell_order.escrow_token_account = ctx.accounts.escrow_token_account.key();
    sell_order.amount = amount;
    sell_order.price_per_token = price_per_token;
    sell_order.payment_token = ctx.accounts.payment_token.key();
    sell_order.created_at = clock.unix_timestamp;
    sell_order.is_active = true;
    sell_order.bump = ctx.bumps.sell_order;

    emit!(SellOrderCreated {
        order_id,
        seller: sell_order.seller,
        asset: sell_order.asset,
        amount,
        price_per_token,
        payment_token: sell_order.payment_token,
    });

    Ok(())
}

#[derive(Accounts)]
#[instruction(order_id: u64)]
pub struct CreateSellOrder<'info> {
    #[account(
        init,
        payer = seller,
        space = 8 + SellOrder::INIT_SPACE,
        seeds = [b"sell_order", seller.key().as_ref(), &order_id.to_le_bytes()],
        bump
    )]
    pub sell_order: Account<'info, SellOrder>,

    /// The asset account (from ownership-token program)
    /// CHECK: We only need to store the asset pubkey
    pub asset: AccountInfo<'info>,

    /// The ownership token mint
    /// CHECK: Verified by token account constraints
    pub mint: AccountInfo<'info>,

    /// Seller's token account
    #[account(
        mut,
        constraint = seller_token_account.owner == seller.key() @ ErrorCode::InvalidOwner,
        constraint = seller_token_account.mint == mint.key() @ ErrorCode::InvalidMint,
    )]
    pub seller_token_account: Account<'info, TokenAccount>,

    /// Escrow token account to hold locked tokens
    #[account(
        init,
        payer = seller,
        token::mint = mint,
        token::authority = sell_order,
        seeds = [b"escrow", sell_order.key().as_ref()],
        bump
    )]
    pub escrow_token_account: Account<'info, TokenAccount>,

    /// Payment token mint (System Program for SOL, or SPL token mint)
    /// CHECK: Can be any valid payment token
    pub payment_token: AccountInfo<'info>,

    #[account(mut)]
    pub seller: Signer<'info>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

#[event]
pub struct SellOrderCreated {
    pub order_id: u64,
    pub seller: Pubkey,
    pub asset: Pubkey,
    pub amount: u64,
    pub price_per_token: u64,
    pub payment_token: Pubkey,
}
