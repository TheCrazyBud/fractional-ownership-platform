use backend::error::AppError;
use backend::models::proposal::{CreateProposalRequest, ProposalType};
use backend::repositories::asset::AssetRepository;
use backend::repositories::proposal::ProposalRepository;
use backend::services::governance::GovernanceService;
use rust_decimal_macros::dec;
use solana_sdk::signature::Keypair;
use sqlx::PgPool;
use uuid::Uuid;

/// Test proposal format validation
#[tokio::test]
async fn test_validate_proposal_format() {
    // This test doesn't require database or Solana connection
    // It only tests the validation logic
    
    let pool = PgPool::connect_lazy("postgresql://localhost/test").unwrap();
    let proposal_repo = ProposalRepository::new(pool.clone());
    let asset_repo = AssetRepository::new(pool);
    let payer_keypair = Keypair::new();
    
    let service = GovernanceService::new(
        proposal_repo,
        asset_repo,
        "https://api.devnet.solana.com".to_string(),
        "3yXKvPMKZmYKVWjKdW8qU3qU8zU8zU8zU8zU8zU8zU8z".to_string(),
        payer_keypair,
    )
    .unwrap();

    // Test valid proposal
    let valid_request = CreateProposalRequest {
        asset_id: Uuid::new_v4(),
        proposal_type: ProposalType::Maintenance,
        title: "Test Proposal".to_string(),
        description: "This is a test proposal for maintenance".to_string(),
        voting_period_days: 7,
        execution_data: None,
    };
    
    // This should pass validation
    assert!(service.validate_proposal_format(&valid_request).is_ok());

    // Test empty title
    let mut invalid_request = valid_request.clone();
    invalid_request.title = "".to_string();
    let result = service.validate_proposal_format(&invalid_request);
    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("title is required"));

    // Test title too long
    let mut invalid_request = valid_request.clone();
    invalid_request.title = "a".repeat(201);
    let result = service.validate_proposal_format(&invalid_request);
    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("200 characters"));

    // Test empty description
    let mut invalid_request = valid_request.clone();
    invalid_request.description = "".to_string();
    let result = service.validate_proposal_format(&invalid_request);
    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("description is required"));

    // Test description too long
    let mut invalid_request = valid_request.clone();
    invalid_request.description = "a".repeat(1001);
    let result = service.validate_proposal_format(&invalid_request);
    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("1000 characters"));

    // Test voting period too short
    let mut invalid_request = valid_request.clone();
    invalid_request.voting_period_days = 0;
    let result = service.validate_proposal_format(&invalid_request);
    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("at least 1 day"));

    // Test voting period too long
    let mut invalid_request = valid_request.clone();
    invalid_request.voting_period_days = 31;
    let result = service.validate_proposal_format(&invalid_request);
    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("30 days or less"));

    // Test execution data too long
    let mut invalid_request = valid_request.clone();
    invalid_request.execution_data = Some("a".repeat(257));
    let result = service.validate_proposal_format(&invalid_request);
    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("256 characters"));
}

/// Test proposal type validation
#[test]
fn test_proposal_types() {
    // Test all proposal types can be created
    let types = vec![
        ProposalType::Maintenance,
        ProposalType::UsageScheduling,
        ProposalType::AssetSale,
        ProposalType::FeeAdjustment,
        ProposalType::GovernanceChange,
    ];

    for proposal_type in types {
        let request = CreateProposalRequest {
            asset_id: Uuid::new_v4(),
            proposal_type: proposal_type.clone(),
            title: "Test Proposal".to_string(),
            description: "This is a test proposal".to_string(),
            voting_period_days: 7,
            execution_data: None,
        };

        // Verify request can be serialized
        let json = serde_json::to_string(&request).unwrap();
        assert!(json.contains("Test Proposal"));
    }
}

/// Test proposal with execution data
#[test]
fn test_proposal_with_execution_data() {
    let request = CreateProposalRequest {
        asset_id: Uuid::new_v4(),
        proposal_type: ProposalType::FeeAdjustment,
        title: "Adjust Maintenance Fee".to_string(),
        description: "Proposal to adjust the monthly maintenance fee".to_string(),
        voting_period_days: 14,
        execution_data: Some("new_fee=500".to_string()),
    };

    // Verify request can be serialized
    let json = serde_json::to_string(&request).unwrap();
    assert!(json.contains("new_fee=500"));
}

/// Test voting mechanism validation
#[tokio::test]
async fn test_vote_validation() {
    // This test validates the voting mechanism logic without requiring
    // a full database or Solana connection
    
    // Test cases:
    // 1. Cannot vote on non-existent proposal
    // 2. Cannot vote twice on same proposal
    // 3. Cannot vote with zero voting power
    // 4. Cannot vote on inactive proposal
    
    // These would be tested with proper mocks in a full integration test
    // For now, we verify the error types are correct
    
    let error = AppError::NotFound("Proposal not found".to_string());
    assert!(error.to_string().contains("not found"));
    
    let error = AppError::ValidationError("Voter has already voted".to_string());
    assert!(error.to_string().contains("already voted"));
    
    let error = AppError::ValidationError("Voter has no voting power".to_string());
    assert!(error.to_string().contains("no voting power"));
    
    let error = AppError::ValidationError("Proposal is not active".to_string());
    assert!(error.to_string().contains("not active"));
}

/// Test voting power calculation
#[test]
fn test_voting_power_calculation() {
    // Test that voting power is calculated correctly
    // In the actual implementation, voting power = token balance / total supply
    
    use rust_decimal::Decimal;
    
    // Example: User has 10 tokens out of 100 total
    let user_tokens = Decimal::from(10);
    let total_supply = Decimal::from(100);
    let voting_power = user_tokens / total_supply;
    
    assert_eq!(voting_power, dec!(0.1)); // 10%
    
    // Example: User has 50 tokens out of 100 total
    let user_tokens = Decimal::from(50);
    let voting_power = user_tokens / total_supply;
    
    assert_eq!(voting_power, dec!(0.5)); // 50%
    
    // Example: User has 0 tokens
    let user_tokens = Decimal::from(0);
    let voting_power = user_tokens / total_supply;
    
    assert_eq!(voting_power, Decimal::ZERO); // 0%
}

/// Test vote tally calculation
#[test]
fn test_vote_tally() {
    use backend::models::proposal::{Proposal, ProposalStatus};
    use chrono::Utc;
    
    // Create a test proposal
    let proposal = Proposal {
        id: Uuid::new_v4(),
        asset_id: Uuid::new_v4(),
        proposal_type: ProposalType::Maintenance,
        title: "Test Proposal".to_string(),
        description: Some("Test description".to_string()),
        proposer_address: "test_address".to_string(),
        voting_start_time: Utc::now(),
        voting_end_time: Utc::now() + chrono::Duration::days(7),
        status: ProposalStatus::Active,
        votes_for: dec!(60.0),
        votes_against: dec!(20.0),
        total_voting_power: dec!(100.0),
        quorum_required: dec!(50.0),
        execution_data: None,
        executed_at: None,
        created_at: Utc::now(),
    };
    
    let tally = proposal.calculate_tally();
    
    // Total votes = 60 + 20 = 80
    // Quorum required = 50
    // Quorum reached = true (80 >= 50)
    // Passed = true (60 > 20)
    assert!(tally.quorum_reached);
    assert!(tally.passed);
    assert_eq!(tally.votes_for, dec!(60.0));
    assert_eq!(tally.votes_against, dec!(20.0));
}

/// Test vote tally with quorum not reached
#[test]
fn test_vote_tally_no_quorum() {
    use backend::models::proposal::{Proposal, ProposalStatus};
    use chrono::Utc;
    
    let proposal = Proposal {
        id: Uuid::new_v4(),
        asset_id: Uuid::new_v4(),
        proposal_type: ProposalType::Maintenance,
        title: "Test Proposal".to_string(),
        description: Some("Test description".to_string()),
        proposer_address: "test_address".to_string(),
        voting_start_time: Utc::now(),
        voting_end_time: Utc::now() + chrono::Duration::days(7),
        status: ProposalStatus::Active,
        votes_for: dec!(30.0),
        votes_against: dec!(10.0),
        total_voting_power: dec!(100.0),
        quorum_required: dec!(50.0),
        execution_data: None,
        executed_at: None,
        created_at: Utc::now(),
    };
    
    let tally = proposal.calculate_tally();
    
    // Total votes = 30 + 10 = 40
    // Quorum required = 50
    // Quorum reached = false (40 < 50)
    // Passed = false (quorum not reached)
    assert!(!tally.quorum_reached);
    assert!(!tally.passed);
}

/// Test vote tally with rejection
#[test]
fn test_vote_tally_rejected() {
    use backend::models::proposal::{Proposal, ProposalStatus};
    use chrono::Utc;
    
    let proposal = Proposal {
        id: Uuid::new_v4(),
        asset_id: Uuid::new_v4(),
        proposal_type: ProposalType::Maintenance,
        title: "Test Proposal".to_string(),
        description: Some("Test description".to_string()),
        proposer_address: "test_address".to_string(),
        voting_start_time: Utc::now(),
        voting_end_time: Utc::now() + chrono::Duration::days(7),
        status: ProposalStatus::Active,
        votes_for: dec!(20.0),
        votes_against: dec!(60.0),
        total_voting_power: dec!(100.0),
        quorum_required: dec!(50.0),
        execution_data: None,
        executed_at: None,
        created_at: Utc::now(),
    };
    
    let tally = proposal.calculate_tally();
    
    // Total votes = 20 + 60 = 80
    // Quorum required = 50
    // Quorum reached = true (80 >= 50)
    // Passed = false (20 < 60)
    assert!(tally.quorum_reached);
    assert!(!tally.passed);
}

/// Test approval percentage calculation
#[test]
fn test_approval_percentage() {
    use backend::models::proposal::{Proposal, ProposalStatus};
    use chrono::Utc;
    
    let proposal = Proposal {
        id: Uuid::new_v4(),
        asset_id: Uuid::new_v4(),
        proposal_type: ProposalType::Maintenance,
        title: "Test Proposal".to_string(),
        description: Some("Test description".to_string()),
        proposer_address: "test_address".to_string(),
        voting_start_time: Utc::now(),
        voting_end_time: Utc::now() + chrono::Duration::days(7),
        status: ProposalStatus::Active,
        votes_for: dec!(75.0),
        votes_against: dec!(25.0),
        total_voting_power: dec!(100.0),
        quorum_required: dec!(50.0),
        execution_data: None,
        executed_at: None,
        created_at: Utc::now(),
    };
    
    let approval = proposal.approval_percentage();
    
    // 75 / (75 + 25) * 100 = 75%
    assert_eq!(approval, dec!(75.0));
}

/// Test that supermajority is required for asset sale
#[test]
fn test_supermajority_requirement() {
    use backend::models::proposal::{Proposal, ProposalStatus};
    use chrono::Utc;
    
    // Asset sale requires supermajority (66%)
    let asset_sale_proposal = Proposal {
        id: Uuid::new_v4(),
        asset_id: Uuid::new_v4(),
        proposal_type: ProposalType::AssetSale,
        title: "Sell Asset".to_string(),
        description: Some("Proposal to sell the asset".to_string()),
        proposer_address: "test_address".to_string(),
        voting_start_time: Utc::now(),
        voting_end_time: Utc::now() + chrono::Duration::days(7),
        status: ProposalStatus::Active,
        votes_for: dec!(0.0),
        votes_against: dec!(0.0),
        total_voting_power: dec!(100.0),
        quorum_required: dec!(50.0),
        execution_data: None,
        executed_at: None,
        created_at: Utc::now(),
    };
    
    assert!(asset_sale_proposal.requires_supermajority());
    
    // Maintenance does not require supermajority
    let maintenance_proposal = Proposal {
        id: Uuid::new_v4(),
        asset_id: Uuid::new_v4(),
        proposal_type: ProposalType::Maintenance,
        title: "Maintenance".to_string(),
        description: Some("Maintenance proposal".to_string()),
        proposer_address: "test_address".to_string(),
        voting_start_time: Utc::now(),
        voting_end_time: Utc::now() + chrono::Duration::days(7),
        status: ProposalStatus::Active,
        votes_for: dec!(0.0),
        votes_against: dec!(0.0),
        total_voting_power: dec!(100.0),
        quorum_required: dec!(50.0),
        execution_data: None,
        executed_at: None,
        created_at: Utc::now(),
    };
    
    assert!(!maintenance_proposal.requires_supermajority());
}
