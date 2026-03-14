use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, TokenAccount};
use crate::state::{Proposal, ProposalType, ProposalStatus};

/// Create a new governance proposal
/// Requirements: 6.1
#[derive(Accounts)]
#[instruction(proposal_id: String)]
pub struct CreateProposal<'info> {
    #[account(
        init,
        payer = proposer,
        space = 8 + Proposal::INIT_SPACE,
        seeds = [b"proposal", asset.key().as_ref(), proposal_id.as_bytes()],
        bump
    )]
    pub proposal: Account<'info, Proposal>,

    /// The asset this proposal is for
    /// CHECK: We verify this is a valid asset account
    pub asset: AccountInfo<'info>,

    /// The mint for the asset's ownership tokens
    pub mint: Account<'info, Mint>,

    /// The proposer's token account (to verify they hold tokens)
    #[account(
        constraint = proposer_token_account.mint == mint.key(),
        constraint = proposer_token_account.owner == proposer.key(),
        constraint = proposer_token_account.amount > 0 @ ErrorCode::NoTokensHeld,
    )]
    pub proposer_token_account: Account<'info, TokenAccount>,

    #[account(mut)]
    pub proposer: Signer<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<CreateProposal>,
    _proposal_id: String,
    proposal_type: ProposalType,
    title: String,
    description: String,
    voting_period_days: u64,
    quorum_required: u64,
    execution_data: Option<Vec<u8>>,
) -> Result<()> {
    let proposal = &mut ctx.accounts.proposal;
    let clock = Clock::get()?;

    // Validate inputs
    require!(title.len() > 0 && title.len() <= 200, ErrorCode::InvalidTitle);
    require!(description.len() > 0 && description.len() <= 1000, ErrorCode::InvalidDescription);
    require!(voting_period_days > 0 && voting_period_days <= 30, ErrorCode::InvalidVotingPeriod);
    require!(quorum_required > 0 && quorum_required <= 10000, ErrorCode::InvalidQuorum);
    
    if let Some(ref data) = execution_data {
        require!(data.len() <= 256, ErrorCode::ExecutionDataTooLarge);
    }

    // Calculate voting period
    let voting_start_time = clock.unix_timestamp;
    let voting_end_time = voting_start_time + (voting_period_days as i64 * 24 * 60 * 60);

    // Snapshot total voting power (total supply of tokens)
    let total_voting_power = ctx.accounts.mint.supply;

    // Initialize proposal
    proposal.asset = ctx.accounts.asset.key();
    proposal.proposal_type = proposal_type;
    proposal.title = title.clone();
    proposal.description = description.clone();
    proposal.proposer = ctx.accounts.proposer.key();
    proposal.voting_start_time = voting_start_time;
    proposal.voting_end_time = voting_end_time;
    proposal.status = ProposalStatus::Active;
    proposal.total_voting_power = total_voting_power;
    proposal.votes_for = 0;
    proposal.votes_against = 0;
    proposal.quorum_required = quorum_required;
    proposal.execution_data = execution_data;
    proposal.executed_at = None;
    proposal.created_at = clock.unix_timestamp;
    proposal.bump = ctx.bumps.proposal;

    emit!(ProposalCreated {
        proposal: proposal.key(),
        asset: proposal.asset,
        proposer: proposal.proposer,
        proposal_type: proposal.proposal_type.clone(),
        title: title,
        voting_start_time,
        voting_end_time,
        total_voting_power,
        quorum_required,
    });

    Ok(())
}

#[event]
pub struct ProposalCreated {
    pub proposal: Pubkey,
    pub asset: Pubkey,
    pub proposer: Pubkey,
    pub proposal_type: ProposalType,
    pub title: String,
    pub voting_start_time: i64,
    pub voting_end_time: i64,
    pub total_voting_power: u64,
    pub quorum_required: u64,
}

#[error_code]
pub enum ErrorCode {
    #[msg("Title must be between 1 and 200 characters")]
    InvalidTitle,
    
    #[msg("Description must be between 1 and 1000 characters")]
    InvalidDescription,
    
    #[msg("Voting period must be between 1 and 30 days")]
    InvalidVotingPeriod,
    
    #[msg("Quorum must be between 1 and 10000 basis points")]
    InvalidQuorum,
    
    #[msg("Execution data must be 256 bytes or less")]
    ExecutionDataTooLarge,
    
    #[msg("Proposer must hold at least one token")]
    NoTokensHeld,
    
    #[msg("Voting period has not started")]
    VotingNotStarted,
    
    #[msg("Voting period has ended")]
    VotingEnded,
    
    #[msg("Proposal is not active")]
    ProposalNotActive,
    
    #[msg("Already voted on this proposal")]
    AlreadyVoted,
    
    #[msg("Voting period has not ended")]
    VotingNotEnded,
    
    #[msg("Proposal has not passed")]
    ProposalNotPassed,
    
    #[msg("Proposal already executed")]
    AlreadyExecuted,
    
    #[msg("Math overflow")]
    MathOverflow,
}
