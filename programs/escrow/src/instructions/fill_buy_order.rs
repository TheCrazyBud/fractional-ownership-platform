use anchor_lang::prelude::*;
use anchor_lang::system_program;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};
use crate::state::SellOrder;
use crate::ErrorCode;

/// Fill a buy order by purchasing tokens from escrow
/// Requirements: 5.4, 5.5, 5.6
pub fn fill_buy_order(
    ctx: Context<FillBuyOrder>,
    _order_id: u64, // Used in account derivation
    platform_fee_bps: u16, // Platform fee in basis points (e.g., 250 = 2.5%)
) -> Result<()> {
    let sell_order = &ctx.accounts.sell_order;

    require!(sell_order.is_active, ErrorCode::OrderNotActive);
    require!(platform_fee_bps <= 10000, ErrorCode::InvalidFee);

    // Calculate total payment and fees
    let total_payment = sell_order.amount
        .checked_mul(sell_order.price_per_token)
        .ok_or(ErrorCode::MathOverflow)?;

    let platform_fee = (total_payment as u128)
        .checked_mul(platform_fee_bps as u128)
        .and_then(|v| v.checked_div(10000))
        .and_then(|v| u64::try_from(v).ok())
        .ok_or(ErrorCode::MathOverflow)?;

    let seller_proceeds = total_payment
        .checked_sub(platform_fee)
        .ok_or(ErrorCode::MathOverflow)?;

    // Handle payment based on payment token type
    if sell_order.payment_token == system_program::ID {
        // Payment in SOL
        // Transfer total payment from buyer to this instruction
        // Then distribute to seller and platform

        // Transfer seller proceeds
        let transfer_to_seller = system_program::Transfer {
            from: ctx.accounts.buyer.to_account_info(),
            to: ctx.accounts.seller.to_account_info(),
        };
        let cpi_ctx = CpiContext::new(
            ctx.accounts.system_program.to_account_info(),
            transfer_to_seller,
        );
        system_program::transfer(cpi_ctx, seller_proceeds)?;

        // Transfer platform fee
        if platform_fee > 0 {
            let transfer_to_platform = system_program::Transfer {
                from: ctx.accounts.buyer.to_account_info(),
                to: ctx.accounts.platform_fee_account.to_account_info(),
            };
            let cpi_ctx = CpiContext::new(
                ctx.accounts.system_program.to_account_info(),
                transfer_to_platform,
            );
            system_program::transfer(cpi_ctx, platform_fee)?;
        }
    } else {
        // Payment in SPL token
        require!(
            ctx.accounts.buyer_payment_account.is_some(),
            ErrorCode::MissingPaymentAccount
        );
        require!(
            ctx.accounts.seller_payment_account.is_some(),
            ErrorCode::MissingPaymentAccount
        );
        require!(
            ctx.accounts.platform_payment_account.is_some(),
            ErrorCode::MissingPaymentAccount
        );

        let buyer_payment = ctx.accounts.buyer_payment_account.as_ref().unwrap();
        let seller_payment = ctx.accounts.seller_payment_account.as_ref().unwrap();
        let platform_payment = ctx.accounts.platform_payment_account.as_ref().unwrap();

        // Transfer seller proceeds
        let cpi_accounts = Transfer {
            from: buyer_payment.to_account_info(),
            to: seller_payment.to_account_info(),
            authority: ctx.accounts.buyer.to_account_info(),
        };
        let cpi_program = ctx.accounts.token_program.to_account_info();
        let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);
        token::transfer(cpi_ctx, seller_proceeds)?;

        // Transfer platform fee
        if platform_fee > 0 {
            let cpi_accounts = Transfer {
                from: buyer_payment.to_account_info(),
                to: platform_payment.to_account_info(),
                authority: ctx.accounts.buyer.to_account_info(),
            };
            let cpi_program = ctx.accounts.token_program.to_account_info();
            let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);
            token::transfer(cpi_ctx, platform_fee)?;
        }
    }

    // Transfer ownership tokens from escrow to buyer
    // Note: The escrow token account authority is the sell_order PDA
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
        to: ctx.accounts.buyer_token_account.to_account_info(),
        authority: ctx.accounts.sell_order.to_account_info(),
    };
    let cpi_program = ctx.accounts.token_program.to_account_info();
    let cpi_ctx = CpiContext::new_with_signer(cpi_program, cpi_accounts, signer);

    token::transfer(cpi_ctx, sell_order.amount)?;

    // Mark order as inactive
    let sell_order = &mut ctx.accounts.sell_order;
    sell_order.is_active = false;

    emit!(BuyOrderFilled {
        order: sell_order.key(),
        buyer: ctx.accounts.buyer.key(),
        seller: sell_order.seller,
        amount: sell_order.amount,
        total_payment,
        platform_fee,
        seller_proceeds,
    });

    Ok(())
}

#[derive(Accounts)]
#[instruction(order_id: u64)]
pub struct FillBuyOrder<'info> {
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

    /// Buyer's token account to receive ownership tokens
    #[account(
        mut,
        constraint = buyer_token_account.owner == buyer.key() @ ErrorCode::InvalidOwner,
        constraint = buyer_token_account.mint == sell_order.mint @ ErrorCode::InvalidMint,
    )]
    pub buyer_token_account: Account<'info, TokenAccount>,

    /// Buyer's payment account (for SPL token payments)
    pub buyer_payment_account: Option<Account<'info, TokenAccount>>,

    /// Seller's payment account (for SPL token payments)
    pub seller_payment_account: Option<Account<'info, TokenAccount>>,

    /// Platform fee account (for SPL token payments)
    pub platform_payment_account: Option<Account<'info, TokenAccount>>,

    /// CHECK: Seller account to receive payment (for SOL payments)
    #[account(mut)]
    pub seller: AccountInfo<'info>,

    /// CHECK: Platform fee account to receive fees (for SOL payments)
    #[account(mut)]
    pub platform_fee_account: AccountInfo<'info>,

    #[account(mut)]
    pub buyer: Signer<'info>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[event]
pub struct BuyOrderFilled {
    pub order: Pubkey,
    pub buyer: Pubkey,
    pub seller: Pubkey,
    pub amount: u64,
    pub total_payment: u64,
    pub platform_fee: u64,
    pub seller_proceeds: u64,
}
