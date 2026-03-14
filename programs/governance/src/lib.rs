use anchor_lang::prelude::*;

pub mod instructions;
pub mod state;

use instructions::*;
use state::*;

// Placeholder program ID - will be replaced with actual ID after deployment
declare_id!("3yXKvPMKZmYKVWjKdW8qU3qU8zU8zU8zU8zU8zU8zU8z");

#[program]
pub mod governance {
    use super::*;

    /// Create a new governance proposal
    /// Requirements: 6.1
    pub fn create_proposal(
        ctx: Context<CreateProposal>,
        proposal_id: String,
        proposal_type: ProposalType,
        title: String,
        description: String,
        voting_period_days: u64,
        quorum_required: u64,
        execution_data: Option<Vec<u8>>,
    ) -> Result<()> {
        instructions::create_proposal::handler(
            ctx,
            proposal_id,
            proposal_type,
            title,
            description,
            voting_period_days,
            quorum_required,
            execution_data,
        )
    }

    /// Cast a vote on a proposal
    /// Requirements: 6.3, 6.4, 6.9
    pub fn cast_vote(
        ctx: Context<CastVote>,
        support: bool,
    ) -> Result<()> {
        instructions::cast_vote::handler(ctx, support)
    }

    /// Tally votes and determine proposal outcome
    /// Requirements: 6.5, 6.6
    pub fn tally_votes(ctx: Context<TallyVotes>) -> Result<()> {
        instructions::tally_votes::handler(ctx)
    }

    /// Execute a passed proposal
    /// Requirements: 6.8
    pub fn execute_proposal(ctx: Context<ExecuteProposal>) -> Result<()> {
        instructions::execute_proposal::handler(ctx)
    }
}
