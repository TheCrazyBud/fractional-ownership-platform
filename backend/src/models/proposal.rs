use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Governance proposal for asset-related decisions
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Proposal {
    pub id: Uuid,
    pub asset_id: Uuid,
    pub proposal_type: ProposalType,
    pub title: String,
    pub description: Option<String>,
    pub proposer_address: String,
    pub voting_start_time: DateTime<Utc>,
    pub voting_end_time: DateTime<Utc>,
    pub status: ProposalStatus,
    pub votes_for: Decimal,
    pub votes_against: Decimal,
    pub total_voting_power: Decimal,
    pub quorum_required: Decimal,
    pub execution_data: Option<String>,
    pub executed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

/// Type of governance proposal
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "VARCHAR", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ProposalType {
    Maintenance,
    UsageScheduling,
    AssetSale,
    FeeAdjustment,
    GovernanceChange,
}

impl std::fmt::Display for ProposalType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProposalType::Maintenance => write!(f, "MAINTENANCE"),
            ProposalType::UsageScheduling => write!(f, "USAGE_SCHEDULING"),
            ProposalType::AssetSale => write!(f, "ASSET_SALE"),
            ProposalType::FeeAdjustment => write!(f, "FEE_ADJUSTMENT"),
            ProposalType::GovernanceChange => write!(f, "GOVERNANCE_CHANGE"),
        }
    }
}

/// Status of a governance proposal
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, sqlx::Type)]
#[sqlx(type_name = "VARCHAR", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ProposalStatus {
    Active,
    Passed,
    Rejected,
    Executed,
    Cancelled,
}

impl std::fmt::Display for ProposalStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProposalStatus::Active => write!(f, "ACTIVE"),
            ProposalStatus::Passed => write!(f, "PASSED"),
            ProposalStatus::Rejected => write!(f, "REJECTED"),
            ProposalStatus::Executed => write!(f, "EXECUTED"),
            ProposalStatus::Cancelled => write!(f, "CANCELLED"),
        }
    }
}

/// Vote on a governance proposal
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Vote {
    pub id: Uuid,
    pub proposal_id: Uuid,
    pub voter_address: String,
    pub support: bool,
    pub voting_power: Decimal,
    pub tx_hash: Option<String>,
    pub voted_at: DateTime<Utc>,
}

/// Request to create a proposal
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateProposalRequest {
    pub asset_id: Uuid,
    pub proposal_type: ProposalType,
    pub title: String,
    pub description: String,
    pub voting_period_days: i32,
    pub execution_data: Option<String>,
}

/// Request to cast a vote
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CastVoteRequest {
    pub proposal_id: Uuid,
    pub voter_address: String,
    pub support: bool,
    pub signature: String,
}

/// Vote tally result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoteTally {
    pub total_voting_power: Decimal,
    pub votes_for: Decimal,
    pub votes_against: Decimal,
    pub quorum_required: Decimal,
    pub quorum_reached: bool,
    pub passed: bool,
}

impl Proposal {
    /// Check if proposal is currently active (voting period)
    pub fn is_active(&self) -> bool {
        let now = Utc::now();
        now >= self.voting_start_time && now <= self.voting_end_time
    }

    /// Check if voting period has ended
    pub fn has_voting_ended(&self) -> bool {
        Utc::now() > self.voting_end_time
    }

    /// Calculate vote tally
    pub fn calculate_tally(&self) -> VoteTally {
        let total_votes = self.votes_for + self.votes_against;
        let quorum_reached = total_votes >= self.quorum_required;
        let passed = quorum_reached && self.votes_for > self.votes_against;

        VoteTally {
            total_voting_power: self.total_voting_power,
            votes_for: self.votes_for,
            votes_against: self.votes_against,
            quorum_required: self.quorum_required,
            quorum_reached,
            passed,
        }
    }

    /// Check if proposal can be executed
    pub fn can_be_executed(&self) -> bool {
        matches!(self.status, ProposalStatus::Passed) && self.has_voting_ended()
    }

    /// Check if proposal requires supermajority (66%)
    pub fn requires_supermajority(&self) -> bool {
        matches!(self.proposal_type, ProposalType::AssetSale)
    }

    /// Calculate approval percentage
    pub fn approval_percentage(&self) -> Decimal {
        let total_votes = self.votes_for + self.votes_against;
        if total_votes.is_zero() {
            Decimal::ZERO
        } else {
            (self.votes_for / total_votes) * Decimal::from(100)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn create_test_proposal(
        proposal_type: ProposalType,
        status: ProposalStatus,
        voting_start_time: DateTime<Utc>,
        voting_end_time: DateTime<Utc>,
        votes_for: Decimal,
        votes_against: Decimal,
        quorum_required: Decimal,
    ) -> Proposal {
        Proposal {
            id: Uuid::new_v4(),
            asset_id: Uuid::new_v4(),
            proposal_type,
            title: "Test Proposal".to_string(),
            description: Some("A test proposal".to_string()),
            proposer_address: "0xabcdef".to_string(),
            voting_start_time,
            voting_end_time,
            status,
            votes_for,
            votes_against,
            total_voting_power: dec!(100.0),
            quorum_required,
            execution_data: None,
            executed_at: None,
            created_at: Utc::now(),
        }
    }

    #[test]
    fn test_is_active_when_active() {
        let start = Utc::now() - chrono::Duration::hours(1);
        let end = Utc::now() + chrono::Duration::hours(1);
        let proposal = create_test_proposal(
            ProposalType::Maintenance,
            ProposalStatus::Active,
            start,
            end,
            dec!(0.0),
            dec!(0.0),
            dec!(50.0),
        );
        assert!(proposal.is_active());
    }

    #[test]
    fn test_is_active_when_not_started() {
        let start = Utc::now() + chrono::Duration::hours(1);
        let end = Utc::now() + chrono::Duration::hours(2);
        let proposal = create_test_proposal(
            ProposalType::Maintenance,
            ProposalStatus::Active,
            start,
            end,
            dec!(0.0),
            dec!(0.0),
            dec!(50.0),
        );
        assert!(!proposal.is_active());
    }

    #[test]
    fn test_is_active_when_ended() {
        let start = Utc::now() - chrono::Duration::hours(2);
        let end = Utc::now() - chrono::Duration::hours(1);
        let proposal = create_test_proposal(
            ProposalType::Maintenance,
            ProposalStatus::Active,
            start,
            end,
            dec!(0.0),
            dec!(0.0),
            dec!(50.0),
        );
        assert!(!proposal.is_active());
    }

    #[test]
    fn test_has_voting_ended_when_ended() {
        let start = Utc::now() - chrono::Duration::hours(2);
        let end = Utc::now() - chrono::Duration::hours(1);
        let proposal = create_test_proposal(
            ProposalType::Maintenance,
            ProposalStatus::Active,
            start,
            end,
            dec!(0.0),
            dec!(0.0),
            dec!(50.0),
        );
        assert!(proposal.has_voting_ended());
    }

    #[test]
    fn test_has_voting_ended_when_active() {
        let start = Utc::now() - chrono::Duration::hours(1);
        let end = Utc::now() + chrono::Duration::hours(1);
        let proposal = create_test_proposal(
            ProposalType::Maintenance,
            ProposalStatus::Active,
            start,
            end,
            dec!(0.0),
            dec!(0.0),
            dec!(50.0),
        );
        assert!(!proposal.has_voting_ended());
    }

    #[test]
    fn test_calculate_tally_with_quorum_reached_and_passed() {
        let proposal = create_test_proposal(
            ProposalType::Maintenance,
            ProposalStatus::Active,
            Utc::now(),
            Utc::now() + chrono::Duration::hours(1),
            dec!(60.0),
            dec!(20.0),
            dec!(50.0),
        );
        let tally = proposal.calculate_tally();
        assert!(tally.quorum_reached);
        assert!(tally.passed);
        assert_eq!(tally.votes_for, dec!(60.0));
        assert_eq!(tally.votes_against, dec!(20.0));
    }

    #[test]
    fn test_calculate_tally_with_quorum_not_reached() {
        let proposal = create_test_proposal(
            ProposalType::Maintenance,
            ProposalStatus::Active,
            Utc::now(),
            Utc::now() + chrono::Duration::hours(1),
            dec!(30.0),
            dec!(10.0),
            dec!(50.0),
        );
        let tally = proposal.calculate_tally();
        assert!(!tally.quorum_reached);
        assert!(!tally.passed);
    }

    #[test]
    fn test_calculate_tally_with_quorum_reached_but_rejected() {
        let proposal = create_test_proposal(
            ProposalType::Maintenance,
            ProposalStatus::Active,
            Utc::now(),
            Utc::now() + chrono::Duration::hours(1),
            dec!(20.0),
            dec!(60.0),
            dec!(50.0),
        );
        let tally = proposal.calculate_tally();
        assert!(tally.quorum_reached);
        assert!(!tally.passed);
    }

    #[test]
    fn test_can_be_executed_when_passed_and_ended() {
        let start = Utc::now() - chrono::Duration::hours(2);
        let end = Utc::now() - chrono::Duration::hours(1);
        let proposal = create_test_proposal(
            ProposalType::Maintenance,
            ProposalStatus::Passed,
            start,
            end,
            dec!(60.0),
            dec!(20.0),
            dec!(50.0),
        );
        assert!(proposal.can_be_executed());
    }

    #[test]
    fn test_can_be_executed_when_not_passed() {
        let start = Utc::now() - chrono::Duration::hours(2);
        let end = Utc::now() - chrono::Duration::hours(1);
        let proposal = create_test_proposal(
            ProposalType::Maintenance,
            ProposalStatus::Rejected,
            start,
            end,
            dec!(20.0),
            dec!(60.0),
            dec!(50.0),
        );
        assert!(!proposal.can_be_executed());
    }

    #[test]
    fn test_requires_supermajority_for_asset_sale() {
        let proposal = create_test_proposal(
            ProposalType::AssetSale,
            ProposalStatus::Active,
            Utc::now(),
            Utc::now() + chrono::Duration::hours(1),
            dec!(0.0),
            dec!(0.0),
            dec!(50.0),
        );
        assert!(proposal.requires_supermajority());
    }

    #[test]
    fn test_requires_supermajority_for_maintenance() {
        let proposal = create_test_proposal(
            ProposalType::Maintenance,
            ProposalStatus::Active,
            Utc::now(),
            Utc::now() + chrono::Duration::hours(1),
            dec!(0.0),
            dec!(0.0),
            dec!(50.0),
        );
        assert!(!proposal.requires_supermajority());
    }

    #[test]
    fn test_approval_percentage() {
        let proposal = create_test_proposal(
            ProposalType::Maintenance,
            ProposalStatus::Active,
            Utc::now(),
            Utc::now() + chrono::Duration::hours(1),
            dec!(75.0),
            dec!(25.0),
            dec!(50.0),
        );
        assert_eq!(proposal.approval_percentage(), dec!(75.0));
    }

    #[test]
    fn test_approval_percentage_with_no_votes() {
        let proposal = create_test_proposal(
            ProposalType::Maintenance,
            ProposalStatus::Active,
            Utc::now(),
            Utc::now() + chrono::Duration::hours(1),
            dec!(0.0),
            dec!(0.0),
            dec!(50.0),
        );
        assert_eq!(proposal.approval_percentage(), Decimal::ZERO);
    }

    #[test]
    fn test_proposal_type_display() {
        assert_eq!(ProposalType::Maintenance.to_string(), "MAINTENANCE");
        assert_eq!(ProposalType::UsageScheduling.to_string(), "USAGE_SCHEDULING");
        assert_eq!(ProposalType::AssetSale.to_string(), "ASSET_SALE");
        assert_eq!(ProposalType::FeeAdjustment.to_string(), "FEE_ADJUSTMENT");
        assert_eq!(ProposalType::GovernanceChange.to_string(), "GOVERNANCE_CHANGE");
    }

    #[test]
    fn test_proposal_status_display() {
        assert_eq!(ProposalStatus::Active.to_string(), "ACTIVE");
        assert_eq!(ProposalStatus::Passed.to_string(), "PASSED");
        assert_eq!(ProposalStatus::Rejected.to_string(), "REJECTED");
        assert_eq!(ProposalStatus::Executed.to_string(), "EXECUTED");
        assert_eq!(ProposalStatus::Cancelled.to_string(), "CANCELLED");
    }
}
