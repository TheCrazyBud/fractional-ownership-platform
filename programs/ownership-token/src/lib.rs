use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount, Transfer};

pub mod instructions;
pub mod state;

use instructions::*;
use state::*;

// Placeholder program ID - will be replaced with actual ID after deployment
declare_id!("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS");

#[program]
pub mod ownership_token {
    use super::*;

    /// Initialize a new asset with ownership token representation
    /// Requirements: 2.1, 2.2
    pub fn initialize_asset(
        ctx: Context<InitializeAsset>,
        asset_id: String,
        total_fractions: u64,
        asset_uri: String,
        holding_period_days: u64,
        requires_accredited: bool,
    ) -> Result<()> {
        let asset = &mut ctx.accounts.asset;
        let clock = Clock::get()?;

        require!(total_fractions > 0, ErrorCode::InvalidFractionCount);
        require!(asset_id.len() <= 64, ErrorCode::AssetIdTooLong);
        require!(asset_uri.len() <= 200, ErrorCode::AssetUriTooLong);

        asset.authority = ctx.accounts.authority.key();
        asset.asset_id = asset_id;
        asset.total_fractions = total_fractions;
        asset.minted_fractions = 0;
        asset.asset_uri = asset_uri;
        asset.mint = ctx.accounts.mint.key();
        asset.holding_period_days = holding_period_days;
        asset.requires_accredited = requires_accredited;
        asset.created_at = clock.unix_timestamp;
        asset.paused = false;
        asset.bump = ctx.bumps.asset;

        emit!(AssetInitialized {
            asset: asset.key(),
            authority: asset.authority,
            asset_id: asset.asset_id.clone(),
            total_fractions,
            mint: asset.mint,
        });

        Ok(())
    }

    /// Mint ownership tokens to the asset owner
    /// Requirements: 2.2, 2.4
    pub fn mint_tokens(
        ctx: Context<MintTokens>,
        amount: u64,
    ) -> Result<()> {
        let asset = &mut ctx.accounts.asset;
        let clock = Clock::get()?;

        require!(!asset.paused, ErrorCode::AssetPaused);
        require!(
            asset.minted_fractions + amount <= asset.total_fractions,
            ErrorCode::ExceedsTotalFractions
        );

        // Mint tokens using CPI to SPL Token program
        let seeds = &[
            b"asset",
            asset.asset_id.as_bytes(),
            &[asset.bump],
        ];
        let signer = &[&seeds[..]];

        let cpi_accounts = token::MintTo {
            mint: ctx.accounts.mint.to_account_info(),
            to: ctx.accounts.recipient_token_account.to_account_info(),
            authority: asset.to_account_info(),
        };
        let cpi_program = ctx.accounts.token_program.to_account_info();
        let cpi_ctx = CpiContext::new_with_signer(cpi_program, cpi_accounts, signer);

        token::mint_to(cpi_ctx, amount)?;

        // Update minted fractions
        asset.minted_fractions += amount;

        // Record ownership
        let ownership = &mut ctx.accounts.ownership_record;
        ownership.asset = asset.key();
        ownership.owner = ctx.accounts.recipient.key();
        ownership.amount = amount;
        ownership.acquired_at = clock.unix_timestamp;
        ownership.bump = ctx.bumps.ownership_record;

        emit!(TokensMinted {
            asset: asset.key(),
            recipient: ctx.accounts.recipient.key(),
            amount,
            total_minted: asset.minted_fractions,
        });

        Ok(())
    }

    /// Transfer tokens with compliance restrictions
    /// Requirements: 2.5, 2.7
    pub fn transfer_with_restrictions(
        ctx: Context<TransferWithRestrictions>,
        amount: u64,
    ) -> Result<()> {
        let asset = &ctx.accounts.asset;
        let clock = Clock::get()?;

        require!(!asset.paused, ErrorCode::AssetPaused);

        // Check holding period restriction
        let from_ownership = &ctx.accounts.from_ownership_record;
        let holding_period_seconds = asset.holding_period_days * 24 * 60 * 60;
        let time_held = clock.unix_timestamp - from_ownership.acquired_at;
        
        require!(
            time_held >= holding_period_seconds as i64,
            ErrorCode::HoldingPeriodNotMet
        );

        // Check accredited investor requirement
        if asset.requires_accredited {
            let to_compliance = &ctx.accounts.to_compliance_record;
            require!(
                to_compliance.is_accredited,
                ErrorCode::AccreditedInvestorRequired
            );
        }

        // Perform the transfer using CPI
        let cpi_accounts = Transfer {
            from: ctx.accounts.from_token_account.to_account_info(),
            to: ctx.accounts.to_token_account.to_account_info(),
            authority: ctx.accounts.from.to_account_info(),
        };
        let cpi_program = ctx.accounts.token_program.to_account_info();
        let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);

        token::transfer(cpi_ctx, amount)?;

        // Update ownership records
        let from_ownership = &mut ctx.accounts.from_ownership_record;
        from_ownership.amount = from_ownership.amount.checked_sub(amount)
            .ok_or(ErrorCode::InsufficientBalance)?;

        let to_ownership = &mut ctx.accounts.to_ownership_record;
        if to_ownership.amount == 0 {
            to_ownership.asset = asset.key();
            to_ownership.owner = ctx.accounts.to.key();
            to_ownership.acquired_at = clock.unix_timestamp;
            to_ownership.bump = ctx.bumps.to_ownership_record;
        }
        to_ownership.amount += amount;

        emit!(TokensTransferred {
            asset: asset.key(),
            from: ctx.accounts.from.key(),
            to: ctx.accounts.to.key(),
            amount,
        });

        Ok(())
    }

    /// Calculate voting power for a token holder
    /// Requirements: 2.3, 6.3
    pub fn get_voting_power(
        ctx: Context<GetVotingPower>,
    ) -> Result<u64> {
        let asset = &ctx.accounts.asset;
        let ownership = &ctx.accounts.ownership_record;
        let token_account = &ctx.accounts.token_account;

        require!(ownership.owner == ctx.accounts.owner.key(), ErrorCode::InvalidOwner);
        require!(token_account.owner == ctx.accounts.owner.key(), ErrorCode::InvalidOwner);

        // Voting power is proportional to token holdings
        // Returns basis points (10000 = 100%)
        let voting_power = if asset.total_fractions > 0 {
            (ownership.amount as u128)
                .checked_mul(10000)
                .and_then(|v| v.checked_div(asset.total_fractions as u128))
                .and_then(|v| u64::try_from(v).ok())
                .ok_or(ErrorCode::MathOverflow)?
        } else {
            0
        };

        Ok(voting_power)
    }

    /// Distribute revenue to token holders
    /// Requirements: 8.2, 8.3, 8.4
    pub fn distribute_revenue(
        ctx: Context<DistributeRevenue>,
        total_revenue: u64,
        recipient_amount: u64,
    ) -> Result<()> {
        let asset = &ctx.accounts.asset;
        let ownership = &ctx.accounts.ownership_record;

        require!(!asset.paused, ErrorCode::AssetPaused);
        require!(ownership.owner == ctx.accounts.recipient.key(), ErrorCode::InvalidOwner);

        // Verify the recipient amount is proportional to ownership
        let expected_amount = (total_revenue as u128)
            .checked_mul(ownership.amount as u128)
            .and_then(|v| v.checked_div(asset.total_fractions as u128))
            .and_then(|v| u64::try_from(v).ok())
            .ok_or(ErrorCode::MathOverflow)?;

        require!(
            recipient_amount == expected_amount,
            ErrorCode::InvalidDistributionAmount
        );

        // Transfer revenue tokens using CPI
        let seeds = &[
            b"asset",
            asset.asset_id.as_bytes(),
            &[asset.bump],
        ];
        let signer = &[&seeds[..]];

        let cpi_accounts = Transfer {
            from: ctx.accounts.revenue_vault.to_account_info(),
            to: ctx.accounts.recipient_token_account.to_account_info(),
            authority: asset.to_account_info(),
        };
        let cpi_program = ctx.accounts.token_program.to_account_info();
        let cpi_ctx = CpiContext::new_with_signer(cpi_program, cpi_accounts, signer);

        token::transfer(cpi_ctx, recipient_amount)?;

        emit!(RevenueDistributed {
            asset: asset.key(),
            recipient: ctx.accounts.recipient.key(),
            amount: recipient_amount,
            total_revenue,
        });

        Ok(())
    }

    /// Initialize compliance record for a user
    /// Requirements: 4.2, 4.7
    pub fn initialize_compliance(
        ctx: Context<InitializeCompliance>,
        is_accredited: bool,
        kyc_verified: bool,
        expires_at: i64,
    ) -> Result<()> {
        instructions::compliance::initialize_compliance(ctx, is_accredited, kyc_verified, expires_at)
    }

    /// Pause the asset (emergency circuit breaker)
    /// Requirements: 12.5
    pub fn pause_asset(ctx: Context<PauseAsset>) -> Result<()> {
        let asset = &mut ctx.accounts.asset;
        require!(!asset.paused, ErrorCode::AlreadyPaused);
        
        asset.paused = true;

        emit!(AssetPaused {
            asset: asset.key(),
            authority: ctx.accounts.authority.key(),
        });

        Ok(())
    }

    /// Unpause the asset
    /// Requirements: 12.5
    pub fn unpause_asset(ctx: Context<UnpauseAsset>) -> Result<()> {
        let asset = &mut ctx.accounts.asset;
        require!(asset.paused, ErrorCode::NotPaused);
        
        asset.paused = false;

        emit!(AssetUnpaused {
            asset: asset.key(),
            authority: ctx.accounts.authority.key(),
        });

        Ok(())
    }
}


// ============================================================================
// Instruction Contexts
// ============================================================================

#[derive(Accounts)]
#[instruction(asset_id: String)]
pub struct InitializeAsset<'info> {
    #[account(
        init,
        payer = authority,
        space = 8 + Asset::INIT_SPACE,
        seeds = [b"asset", asset_id.as_bytes()],
        bump
    )]
    pub asset: Account<'info, Asset>,

    #[account(
        init,
        payer = authority,
        mint::decimals = 0,
        mint::authority = asset,
    )]
    pub mint: Account<'info, Mint>,

    #[account(mut)]
    pub authority: Signer<'info>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct MintTokens<'info> {
    #[account(
        mut,
        seeds = [b"asset", asset.asset_id.as_bytes()],
        bump = asset.bump,
        has_one = authority,
        has_one = mint,
    )]
    pub asset: Account<'info, Asset>,

    #[account(mut)]
    pub mint: Account<'info, Mint>,

    #[account(
        init_if_needed,
        payer = authority,
        space = 8 + OwnershipRecord::INIT_SPACE,
        seeds = [b"ownership", asset.key().as_ref(), recipient.key().as_ref()],
        bump
    )]
    pub ownership_record: Account<'info, OwnershipRecord>,

    #[account(mut)]
    pub recipient_token_account: Account<'info, TokenAccount>,

    /// CHECK: The recipient of the tokens
    pub recipient: AccountInfo<'info>,

    #[account(mut)]
    pub authority: Signer<'info>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(amount: u64)]
pub struct TransferWithRestrictions<'info> {
    #[account(
        seeds = [b"asset", asset.asset_id.as_bytes()],
        bump = asset.bump,
    )]
    pub asset: Account<'info, Asset>,

    #[account(
        mut,
        seeds = [b"ownership", asset.key().as_ref(), from.key().as_ref()],
        bump = from_ownership_record.bump,
    )]
    pub from_ownership_record: Account<'info, OwnershipRecord>,

    #[account(
        init_if_needed,
        payer = from,
        space = 8 + OwnershipRecord::INIT_SPACE,
        seeds = [b"ownership", asset.key().as_ref(), to.key().as_ref()],
        bump
    )]
    pub to_ownership_record: Account<'info, OwnershipRecord>,

    #[account(
        seeds = [b"compliance", to.key().as_ref()],
        bump = to_compliance_record.bump,
    )]
    pub to_compliance_record: Account<'info, ComplianceRecord>,

    #[account(mut)]
    pub from_token_account: Account<'info, TokenAccount>,

    #[account(mut)]
    pub to_token_account: Account<'info, TokenAccount>,

    #[account(mut)]
    pub from: Signer<'info>,

    /// CHECK: The recipient of the transfer
    pub to: AccountInfo<'info>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct GetVotingPower<'info> {
    #[account(
        seeds = [b"asset", asset.asset_id.as_bytes()],
        bump = asset.bump,
    )]
    pub asset: Account<'info, Asset>,

    #[account(
        seeds = [b"ownership", asset.key().as_ref(), owner.key().as_ref()],
        bump = ownership_record.bump,
    )]
    pub ownership_record: Account<'info, OwnershipRecord>,

    pub token_account: Account<'info, TokenAccount>,

    /// CHECK: The owner whose voting power is being queried
    pub owner: AccountInfo<'info>,
}

#[derive(Accounts)]
pub struct DistributeRevenue<'info> {
    #[account(
        seeds = [b"asset", asset.asset_id.as_bytes()],
        bump = asset.bump,
        has_one = authority,
    )]
    pub asset: Account<'info, Asset>,

    #[account(
        seeds = [b"ownership", asset.key().as_ref(), recipient.key().as_ref()],
        bump = ownership_record.bump,
    )]
    pub ownership_record: Account<'info, OwnershipRecord>,

    #[account(mut)]
    pub revenue_vault: Account<'info, TokenAccount>,

    #[account(mut)]
    pub recipient_token_account: Account<'info, TokenAccount>,

    /// CHECK: The recipient of the revenue distribution
    pub recipient: AccountInfo<'info>,

    pub authority: Signer<'info>,

    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct PauseAsset<'info> {
    #[account(
        mut,
        seeds = [b"asset", asset.asset_id.as_bytes()],
        bump = asset.bump,
        has_one = authority,
    )]
    pub asset: Account<'info, Asset>,

    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct UnpauseAsset<'info> {
    #[account(
        mut,
        seeds = [b"asset", asset.asset_id.as_bytes()],
        bump = asset.bump,
        has_one = authority,
    )]
    pub asset: Account<'info, Asset>,

    pub authority: Signer<'info>,
}


// ============================================================================
// Events
// ============================================================================

#[event]
pub struct AssetInitialized {
    pub asset: Pubkey,
    pub authority: Pubkey,
    pub asset_id: String,
    pub total_fractions: u64,
    pub mint: Pubkey,
}

#[event]
pub struct TokensMinted {
    pub asset: Pubkey,
    pub recipient: Pubkey,
    pub amount: u64,
    pub total_minted: u64,
}

#[event]
pub struct TokensTransferred {
    pub asset: Pubkey,
    pub from: Pubkey,
    pub to: Pubkey,
    pub amount: u64,
}

#[event]
pub struct RevenueDistributed {
    pub asset: Pubkey,
    pub recipient: Pubkey,
    pub amount: u64,
    pub total_revenue: u64,
}

#[event]
pub struct AssetPaused {
    pub asset: Pubkey,
    pub authority: Pubkey,
}

#[event]
pub struct AssetUnpaused {
    pub asset: Pubkey,
    pub authority: Pubkey,
}

// ============================================================================
// Error Codes
// ============================================================================

#[error_code]
pub enum ErrorCode {
    #[msg("Invalid fraction count: must be greater than 0")]
    InvalidFractionCount,
    
    #[msg("Asset ID is too long: maximum 64 characters")]
    AssetIdTooLong,
    
    #[msg("Asset URI is too long: maximum 200 characters")]
    AssetUriTooLong,
    
    #[msg("Asset is paused")]
    AssetPaused,
    
    #[msg("Minting would exceed total fractions")]
    ExceedsTotalFractions,
    
    #[msg("Holding period requirement not met")]
    HoldingPeriodNotMet,
    
    #[msg("Accredited investor status required")]
    AccreditedInvestorRequired,
    
    #[msg("Insufficient balance")]
    InsufficientBalance,
    
    #[msg("Invalid owner")]
    InvalidOwner,
    
    #[msg("Math overflow")]
    MathOverflow,
    
    #[msg("Invalid distribution amount")]
    InvalidDistributionAmount,
    
    #[msg("Asset is already paused")]
    AlreadyPaused,
    
    #[msg("Asset is not paused")]
    NotPaused,
}
