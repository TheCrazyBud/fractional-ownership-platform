use anchor_lang::prelude::*;
use crate::state::{MultiSigAccount, MultiSigError};
use std::collections::HashSet;

/// Initialize a new multisig account
pub fn initialize(ctx: Context<Initialize>, owners: Vec<Pubkey>, threshold: u64) -> Result<()> {
    let multisig = &mut ctx.accounts.multisig;

    // Validate inputs
    require!(!owners.is_empty(), MultiSigError::InvalidThreshold);
    require!(
        threshold > 0 && threshold <= owners.len() as u64,
        MultiSigError::InvalidThreshold
    );
    require!(owners.len() <= 10, MultiSigError::TooManyOwners);

    // Check for duplicate owners
    let unique_owners: HashSet<_> = owners.iter().collect();
    require!(
        unique_owners.len() == owners.len(),
        MultiSigError::DuplicateOwner
    );

    // Initialize the multisig account
    multisig.owners = owners;
    multisig.threshold = threshold;
    multisig.transaction_count = 0;
    multisig.bump = ctx.bumps.multisig;

    msg!("MultiSig initialized with {} owners and threshold {}", multisig.owners.len(), threshold);

    Ok(())
}

#[derive(Accounts)]
#[instruction(owners: Vec<Pubkey>)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = payer,
        space = MultiSigAccount::space(owners.len()),
        seeds = [b"multisig", payer.key().as_ref()],
        bump
    )]
    pub multisig: Account<'info, MultiSigAccount>,

    #[account(mut)]
    pub payer: Signer<'info>,

    pub system_program: Program<'info, System>,
}
