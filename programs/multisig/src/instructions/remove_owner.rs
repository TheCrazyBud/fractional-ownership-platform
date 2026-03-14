use anchor_lang::prelude::*;
use crate::state::{MultiSigAccount, MultiSigError};

/// Remove an owner from the multisig (must be called via multisig execution)
pub fn remove_owner(ctx: Context<RemoveOwner>, owner_to_remove: Pubkey) -> Result<()> {
    let multisig = &mut ctx.accounts.multisig;

    // Check that owner exists
    require!(
        multisig.is_owner(&owner_to_remove),
        MultiSigError::NotAnOwner
    );

    // Remove the owner
    multisig.owners.retain(|&owner| owner != owner_to_remove);

    // Ensure threshold is still valid after removal
    require!(
        multisig.threshold <= multisig.owners.len() as u64,
        MultiSigError::InvalidThreshold
    );

    msg!(
        "Owner {} removed from multisig. Total owners: {}",
        owner_to_remove,
        multisig.owners.len()
    );

    Ok(())
}

#[derive(Accounts)]
pub struct RemoveOwner<'info> {
    #[account(
        mut,
        seeds = [b"multisig", multisig.key().as_ref()],
        bump = multisig.bump,
    )]
    pub multisig: Account<'info, MultiSigAccount>,
}
