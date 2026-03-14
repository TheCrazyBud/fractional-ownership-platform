use anchor_lang::prelude::*;
use crate::state::{Proposal, ProposalStatus};
use crate::instructions::create_proposal::ErrorCode;

/// Execute a passed proposal
/// Requirements: 6.8
#[derive(Accounts)]
pub struct ExecuteProposal<'info> {
    #[account(
        mut,
        seeds = [b"proposal", proposal.asset.as_ref(), proposal.title.as_bytes()],
        bump = proposal.bump,
        constraint = proposal.status == ProposalStatus::Passed @ ErrorCode::ProposalNotPassed,
    )]
    pub proposal: Account<'info, Proposal>,

    /// The asset this proposal is for
    /// CHECK: We verify this matches the proposal's asset
    #[account(constraint = asset.key() == proposal.asset)]
    pub asset: AccountInfo<'info>,

    /// The executor (typically the asset authority or multisig)
    pub executor: Signer<'info>,
}

pub fn handler(ctx: Context<ExecuteProposal>) -> Result<()> {
    let proposal = &mut ctx.accounts.proposal;
    let clock = Clock::get()?;

    // Mark proposal as executed
    proposal.status = ProposalStatus::Executed;
    proposal.executed_at = Some(clock.unix_timestamp);

    emit!(ProposalExecuted {
        proposal: proposal.key(),
        asset: proposal.asset,
        executor: ctx.accounts.executor.key(),
        executed_at: clock.unix_timestamp,
    });

    // Note: Actual execution logic (e.g., calling other programs, transferring funds)
    // would be implemented here based on the proposal type and execution_data.
    // For the MVP, we're marking the proposal as executed and emitting an event.
    // The backend service can listen for this event and perform the necessary actions.

    Ok(())
}

#[event]
pub struct ProposalExecuted {
    pub proposal: Pubkey,
    pub asset: Pubkey,
    pub executor: Pubkey,
    pub executed_at: i64,
}
