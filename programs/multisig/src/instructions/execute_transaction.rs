use anchor_lang::prelude::*;
use anchor_lang::solana_program::instruction::Instruction;
use anchor_lang::solana_program::program::invoke_signed;
use crate::state::{MultiSigAccount, Transaction, MultiSigError};

/// Execute a transaction that has reached the threshold
pub fn execute_transaction(ctx: Context<ExecuteTransaction>) -> Result<()> {
    let multisig = &ctx.accounts.multisig;
    let transaction = &mut ctx.accounts.transaction;

    // Check if transaction can be executed
    require!(
        transaction.can_execute(multisig.threshold),
        MultiSigError::InsufficientConfirmations
    );

    // Build the instruction
    let mut account_metas = Vec::new();
    for tx_account in &transaction.accounts {
        account_metas.push(anchor_lang::solana_program::instruction::AccountMeta {
            pubkey: tx_account.pubkey,
            is_signer: tx_account.is_signer,
            is_writable: tx_account.is_writable,
        });
    }

    let instruction = Instruction {
        program_id: transaction.program_id,
        accounts: account_metas,
        data: transaction.data.clone(),
    };

    // Get remaining accounts for CPI
    let account_infos: Vec<AccountInfo> = ctx.remaining_accounts.to_vec();

    // Execute the transaction via CPI
    // Note: The multisig PDA will be the signer for the CPI call
    let multisig_key = multisig.key();
    let seeds = &[
        b"multisig",
        multisig_key.as_ref(),
        &[multisig.bump],
    ];
    let signer_seeds = &[&seeds[..]];

    invoke_signed(&instruction, &account_infos, signer_seeds)?;

    // Mark as executed
    transaction.executed = true;

    msg!(
        "Transaction {} executed successfully",
        transaction.transaction_id
    );

    Ok(())
}

#[derive(Accounts)]
pub struct ExecuteTransaction<'info> {
    #[account(
        constraint = transaction.multisig == multisig.key()
    )]
    pub multisig: Account<'info, MultiSigAccount>,

    #[account(mut)]
    pub transaction: Account<'info, Transaction>,

    pub executor: Signer<'info>,
}
