use anchor_lang::prelude::*;

#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Eq)]
pub enum ProposalType {
    Maintenance,
    UsageScheduling,
    AssetSale,
    FeeAdjustment,
    GovernanceChange,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Eq)]
pub enum ProposalStatus {
    Active,
    Passed,
    Rejected,
    Executed,
    Cancelled,
}

#[account]
pub struct Proposal {
    /// The asset this proposal is for
    pub asset: Pubkey,
    /// Type of proposal
    pub proposal_type: ProposalType,
    /// Title of the proposal (max 200 chars)
    pub title: String,
    /// Description of the proposal (max 1000 chars)
    pub description: String,
    /// Address of the proposer
    pub proposer: Pubkey,
    /// Timestamp when voting starts
    pub voting_start_time: i64,
    /// Timestamp when voting ends
    pub voting_end_time: i64,
    /// Current status of the proposal
    pub status: ProposalStatus,
    /// Total voting power (snapshot at proposal creation)
    pub total_voting_power: u64,
    /// Votes in favor (weighted by voting power)
    pub votes_for: u64,
    /// Votes against (weighted by voting power)
    pub votes_against: u64,
    /// Quorum required (basis points, 10000 = 100%)
    pub quorum_required: u64,
    /// Optional execution data for on-chain execution
    pub execution_data: Option<Vec<u8>>,
    /// Timestamp when proposal was executed (if applicable)
    pub executed_at: Option<i64>,
    /// Timestamp when proposal was created
    pub created_at: i64,
    /// PDA bump seed
    pub bump: u8,
}

impl Proposal {
    pub const INIT_SPACE: usize = 32 + // asset
        1 + 1 + // proposal_type (enum discriminant + variant)
        (4 + 200) + // title (String with max 200 chars)
        (4 + 1000) + // description (String with max 1000 chars)
        32 + // proposer
        8 + // voting_start_time
        8 + // voting_end_time
        1 + 1 + // status (enum discriminant + variant)
        8 + // total_voting_power
        8 + // votes_for
        8 + // votes_against
        8 + // quorum_required
        (1 + 4 + 256) + // execution_data (Option + Vec with max 256 bytes)
        (1 + 8) + // executed_at (Option<i64>)
        8 + // created_at
        1; // bump

    /// Check if the proposal has reached quorum
    pub fn has_quorum(&self) -> bool {
        let total_votes = self.votes_for + self.votes_against;
        let quorum_threshold = (self.total_voting_power as u128)
            .checked_mul(self.quorum_required as u128)
            .and_then(|v| v.checked_div(10000))
            .and_then(|v| u64::try_from(v).ok())
            .unwrap_or(0);
        
        total_votes >= quorum_threshold
    }

    /// Check if the proposal has passed (quorum met and more votes for than against)
    pub fn has_passed(&self) -> bool {
        self.has_quorum() && self.votes_for > self.votes_against
    }

    /// Check if voting period is active
    pub fn is_voting_active(&self, current_time: i64) -> bool {
        current_time >= self.voting_start_time && current_time <= self.voting_end_time
    }

    /// Check if voting period has ended
    pub fn has_voting_ended(&self, current_time: i64) -> bool {
        current_time > self.voting_end_time
    }
}
