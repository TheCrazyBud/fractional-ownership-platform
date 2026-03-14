use anchor_lang::prelude::*;
use crate::state::{MultiSigAccount, Transaction, MultiSigError};

/// Confirm a transaction
pub fn confirm_transaction(ctx: Context<ConfirmTransaction>) -> Result<()> {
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

    // Confirm the transaction
    transaction.confirm(owner_index)?;

    msg!(
        "Transaction {} confirmed by owner {} ({}/{})",
        transaction.transaction_id,
        ctx.accounts.owner.key(),
        transaction.confirmation_count(),
        multisig.threshold
    );

    Ok(())
}

#[derive(Accounts)]
pub struct ConfirmTransaction<'info> {
    #[account(
        constraint = transaction.multisig == multisig.key()
    )]
    pub multisig: Account<'info, MultiSigAccount>,

    #[account(mut)]
    pub transaction: Account<'info, Transaction>,

    pub owner: Signer<'info>,
}
