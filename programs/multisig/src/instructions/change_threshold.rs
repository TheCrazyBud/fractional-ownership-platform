use anchor_lang::prelude::*;
use crate::state::{MultiSigAccount, MultiSigError};

/// Change the threshold for the multisig (must be called via multisig execution)
pub fn change_threshold(ctx: Context<ChangeThreshold>, new_threshold: u64) -> Result<()> {
    let multisig = &mut ctx.accounts.multisig;

    // Validate new threshold
    require!(
        new_threshold > 0 && new_threshold <= multisig.owners.len() as u64,
        MultiSigError::InvalidThreshold
    );

    let old_threshold = multisig.threshold;
    multisig.threshold = new_threshold;

    msg!(
        "Multisig threshold changed from {} to {}",
        old_threshold,
        new_threshold
    );

    Ok(())
}

#[derive(Accounts)]
pub struct ChangeThreshold<'info> {
    #[account(
        mut,
        seeds = [b"multisig", multisig.key().as_ref()],
        bump = multisig.bump,
    )]
    pub multisig: Account<'info, MultiSigAccount>,
}
