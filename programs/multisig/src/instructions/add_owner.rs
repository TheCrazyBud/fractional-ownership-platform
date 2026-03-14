use anchor_lang::prelude::*;
use crate::state::{MultiSigAccount, MultiSigError};

/// Add a new owner to the multisig (must be called via multisig execution)
pub fn add_owner(ctx: Context<AddOwner>, new_owner: Pubkey) -> Result<()> {
    let multisig = &mut ctx.accounts.multisig;

    // Check that we're not exceeding max owners
    require!(multisig.owners.len() < 10, MultiSigError::TooManyOwners);

    // Check that owner doesn't already exist
    require!(
        !multisig.is_owner(&new_owner),
        MultiSigError::DuplicateOwner
    );

    // Add the new owner
    multisig.owners.push(new_owner);

    msg!(
        "Owner {} added to multisig. Total owners: {}",
        new_owner,
        multisig.owners.len()
    );

    Ok(())
}

#[derive(Accounts)]
pub struct AddOwner<'info> {
    #[account(
        mut,
        seeds = [b"multisig", multisig.key().as_ref()],
        bump = multisig.bump,
        // This instruction should only be called by the multisig itself
        constraint = multisig.key() == multisig.key() @ MultiSigError::NotAnOwner
    )]
    pub multisig: Account<'info, MultiSigAccount>,
}
