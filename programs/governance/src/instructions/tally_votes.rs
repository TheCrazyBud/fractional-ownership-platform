use anchor_lang::prelude::*;
use crate::state::{Proposal, ProposalStatus};
use crate::instructions::create_proposal::ErrorCode;

/// Tally votes and determine proposal outcome
/// Requirements: 6.5, 6.6
#[derive(Accounts)]
pub struct TallyVotes<'info> {
    #[account(
        mut,
        seeds = [b"proposal", proposal.asset.as_ref(), proposal.title.as_bytes()],
        bump = proposal.bump,
        constraint = proposal.status == ProposalStatus::Active @ ErrorCode::ProposalNotActive,
    )]
    pub proposal: Account<'info, Proposal>,
}

pub fn handler(ctx: Context<TallyVotes>) -> Result<()> {
    let proposal = &mut ctx.accounts.proposal;
    let clock = Clock::get()?;

    // Verify voting period has ended
    require!(
        proposal.has_voting_ended(clock.unix_timestamp),
        ErrorCode::VotingNotEnded
    );

    // Determine outcome based on quorum and vote counts
    let new_status = if proposal.has_passed() {
        ProposalStatus::Passed
    } else {
        ProposalStatus::Rejected
    };

    proposal.status = new_status.clone();

    emit!(VotesTallied {
        proposal: proposal.key(),
        status: new_status,
        votes_for: proposal.votes_for,
        votes_against: proposal.votes_against,
        total_voting_power: proposal.total_voting_power,
        quorum_reached: proposal.has_quorum(),
        passed: proposal.has_passed(),
    });

    Ok(())
}

#[event]
pub struct VotesTallied {
    pub proposal: Pubkey,
    pub status: ProposalStatus,
    pub votes_for: u64,
    pub votes_against: u64,
    pub total_voting_power: u64,
    pub quorum_reached: bool,
    pub passed: bool,
}
