use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};
use crate::state::SellOrder;
use crate::ErrorCode;

/// Cancel a sell order and return tokens to seller
/// Requirements: 5.6
pub fn cancel_order(ctx: Context<CancelOrder>, _order_id: u64) -> Result<()> {
    let sell_order = &ctx.accounts.sell_order;

    require!(sell_order.is_active, ErrorCode::OrderNotActive);
    require!(
        sell_order.seller == ctx.accounts.seller.key(),
        ErrorCode::UnauthorizedCancellation
    );

    // Transfer tokens from escrow back to seller
    let order_id_bytes = sell_order.order_id.to_le_bytes();
    let seeds = &[
        b"sell_order",
        sell_order.seller.as_ref(),
        &order_id_bytes,
        &[sell_order.bump],
    ];
    let signer = &[&seeds[..]];

    let cpi_accounts = Transfer {
        from: ctx.accounts.escrow_token_account.to_account_info(),
        to: ctx.accounts.seller_token_account.to_account_info(),
        authority: ctx.accounts.sell_order.to_account_info(),
    };
    let cpi_program = ctx.accounts.token_program.to_account_info();
    let cpi_ctx = CpiContext::new_with_signer(cpi_program, cpi_accounts, signer);

    token::transfer(cpi_ctx, sell_order.amount)?;

    // Mark order as inactive
    let sell_order = &mut ctx.accounts.sell_order;
    sell_order.is_active = false;

    emit!(OrderCancelled {
        order: sell_order.key(),
        seller: sell_order.seller,
        amount: sell_order.amount,
    });

    Ok(())
}

#[derive(Accounts)]
#[instruction(order_id: u64)]
pub struct CancelOrder<'info> {
    #[account(
        mut,
        seeds = [b"sell_order", sell_order.seller.as_ref(), &order_id.to_le_bytes()],
        bump = sell_order.bump,
    )]
    pub sell_order: Account<'info, SellOrder>,

    /// Escrow token account holding the locked tokens
    #[account(
        mut,
        seeds = [b"escrow", sell_order.key().as_ref()],
        bump,
        constraint = escrow_token_account.key() == sell_order.escrow_token_account @ ErrorCode::InvalidEscrowAccount,
    )]
    pub escrow_token_account: Account<'info, TokenAccount>,

    /// Seller's token account to receive returned tokens
    #[account(
        mut,
        constraint = seller_token_account.owner == seller.key() @ ErrorCode::InvalidOwner,
        constraint = seller_token_account.mint == sell_order.mint @ ErrorCode::InvalidMint,
    )]
    pub seller_token_account: Account<'info, TokenAccount>,

    #[account(mut)]
    pub seller: Signer<'info>,

    pub token_program: Program<'info, Token>,
}

#[event]
pub struct OrderCancelled {
    pub order: Pubkey,
    pub seller: Pubkey,
    pub amount: u64,
}
