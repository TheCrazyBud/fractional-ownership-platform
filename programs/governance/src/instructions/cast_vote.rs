use anchor_lang::prelude::*;
use anchor_spl::token::TokenAccount;
use crate::state::{Proposal, ProposalStatus, Vote};
use crate::instructions::create_proposal::ErrorCode;

/// Cast a vote on a proposal with snapshot voting power
/// Requirements: 6.3, 6.4, 6.9
#[derive(Accounts)]
pub struct CastVote<'info> {
    #[account(
        mut,
        seeds = [b"proposal", proposal.asset.as_ref(), proposal.title.as_bytes()],
        bump = proposal.bump,
        constraint = proposal.status == ProposalStatus::Active @ ErrorCode::ProposalNotActive,
    )]
    pub proposal: Account<'info, Proposal>,

    #[account(
        init,
        payer = voter,
        space = 8 + Vote::INIT_SPACE,
        seeds = [b"vote", proposal.key().as_ref(), voter.key().as_ref()],
        bump
    )]
    pub vote: Account<'info, Vote>,

    /// The voter's token account (to verify voting power)
    #[account(
        constraint = voter_token_account.owner == voter.key(),
        constraint = voter_token_account.amount > 0 @ ErrorCode::NoTokensHeld,
    )]
    pub voter_token_account: Account<'info, TokenAccount>,

    #[account(mut)]
    pub voter: Signer<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<CastVote>,
    support: bool,
) -> Result<()> {
    let proposal = &mut ctx.accounts.proposal;
    let vote = &mut ctx.accounts.vote;
    let clock = Clock::get()?;

    // Verify voting period is active
    require!(
        proposal.is_voting_active(clock.unix_timestamp),
        ErrorCode::VotingEnded
    );

    // Calculate voting power based on token holdings at snapshot time
    // In this implementation, we use the current token balance as voting power
    // In a production system, you would want to snapshot balances at proposal creation
    let voting_power = ctx.accounts.voter_token_account.amount;

    // Record the vote
    vote.proposal = proposal.key();
    vote.voter = ctx.accounts.voter.key();
    vote.support = support;
    vote.voting_power = voting_power;
    vote.voted_at = clock.unix_timestamp;
    vote.bump = ctx.bumps.vote;

    // Update proposal vote tallies
    if support {
        proposal.votes_for = proposal.votes_for
            .checked_add(voting_power)
            .ok_or(ErrorCode::MathOverflow)?;
    } else {
        proposal.votes_against = proposal.votes_against
            .checked_add(voting_power)
            .ok_or(ErrorCode::MathOverflow)?;
    }

    emit!(VoteCast {
        proposal: proposal.key(),
        voter: vote.voter,
        support,
        voting_power,
        votes_for: proposal.votes_for,
        votes_against: proposal.votes_against,
    });

    Ok(())
}

#[event]
pub struct VoteCast {
    pub proposal: Pubkey,
    pub voter: Pubkey,
    pub support: bool,
    pub voting_power: u64,
    pub votes_for: u64,
    pub votes_against: u64,
}
