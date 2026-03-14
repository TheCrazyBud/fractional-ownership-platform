use anchor_lang::prelude::*;
use crate::state::{MultiSigAccount, Transaction, MultiSigError};

/// Revoke a confirmation for a transaction
pub fn revoke_confirmation(ctx: Context<RevokeConfirmation>) -> Result<()> {
    let multisig = &ctx.accounts.multisig;
    let transaction = &mut ctx.accounts.transaction;

    // Verify owner
    require!(
        multisig.is_owner(&ctx.accounts.owner.key()),
        MultiSigError::NotAnOwner
    );

    // Get owner index
    let owner_index = multisig
        .owners
        .iter()
        .position(|&owner| owner == ctx.accounts.owner.key())
        .unwrap();

    // Revoke the confirmation
    transaction.revoke(owner_index)?;

    msg!(
        "Transaction {} confirmation revoked by owner {} ({}/{})",
        transaction.transaction_id,
        ctx.accounts.owner.key(),
        transaction.confirmation_count(),
        multisig.threshold
    );

    Ok(())
}

#[derive(Accounts)]
pub struct RevokeConfirmation<'info> {
    #[account(
        constraint = transaction.multisig == multisig.key()
    )]
    pub multisig: Account<'info, MultiSigAccount>,

    #[account(mut)]
    pub transaction: Account<'info, Transaction>,

    pub owner: Signer<'info>,
}
