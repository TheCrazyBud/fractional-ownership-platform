use anchor_lang::prelude::*;
use crate::state::{MultiSigAccount, Transaction, TransactionAccount, MultiSigError};

/// Submit a new transaction for approval
pub fn submit_transaction(
    ctx: Context<SubmitTransaction>,
    program_id: Pubkey,
    accounts: Vec<TransactionAccount>,
    data: Vec<u8>,
) -> Result<()> {
    let multisig = &mut ctx.accounts.multisig;
    let transaction = &mut ctx.accounts.transaction;

    // Verify proposer is an owner
    require!(
        multisig.is_owner(&ctx.accounts.proposer.key()),
        MultiSigError::NotAnOwner
    );

    // Get the owner index for the proposer
    let owner_index = multisig
        .owners
        .iter()
        .position(|&owner| owner == ctx.accounts.proposer.key())
        .unwrap();

    // Initialize transaction
    transaction.multisig = multisig.key();
    transaction.transaction_id = multisig.transaction_count;
    transaction.program_id = program_id;
    transaction.accounts = accounts;
    transaction.data = data;
    transaction.executed = false;
    transaction.bump = ctx.bumps.transaction;

    // Initialize confirmations (all false)
    transaction.confirmations = vec![false; multisig.owners.len()];
    
    // Auto-confirm by proposer
    transaction.confirmations[owner_index] = true;

    // Increment transaction count
    multisig.transaction_count += 1;

    msg!(
        "Transaction {} submitted to multisig {} by owner {}",
        transaction.transaction_id,
        multisig.key(),
        ctx.accounts.proposer.key()
    );

    Ok(())
}

#[derive(Accounts)]
#[instruction(program_id: Pubkey, accounts: Vec<TransactionAccount>, data: Vec<u8>)]
pub struct SubmitTransaction<'info> {
    #[account(mut)]
    pub multisig: Account<'info, MultiSigAccount>,

    #[account(
        init,
        payer = proposer,
        space = Transaction::space(multisig.owners.len(), accounts.len(), data.len()),
        seeds = [
            b"transaction",
            multisig.key().as_ref(),
            &multisig.transaction_count.to_le_bytes()
        ],
        bump
    )]
    pub transaction: Account<'info, Transaction>,

    #[account(mut)]
    pub proposer: Signer<'info>,

    pub system_program: Program<'info, System>,
}
