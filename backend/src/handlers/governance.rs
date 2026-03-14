use crate::error::AppError;
use crate::models::proposal::{CreateProposalRequest, Proposal, Vote};
use crate::services::governance::GovernanceService;
use actix_web::{web, HttpResponse};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Response for proposal creation
#[derive(Debug, Serialize)]
pub struct CreateProposalResponse {
    pub proposal: Proposal,
}

/// Response for vote casting
#[derive(Debug, Serialize)]
pub struct CastVoteResponse {
    pub vote: Vote,
    pub proposal_id: Uuid,
    pub voter_address: String,
    pub support: bool,
    pub voting_power: rust_decimal::Decimal,
}

/// Request to cast a vote
#[derive(Debug, Deserialize)]
pub struct CastVoteRequest {
    pub support: bool,
    pub signature: String,
}

/// Create a new governance proposal
/// 
/// POST /api/proposals
/// 
/// Requirements 6.1: Platform SHALL validate proposal format and required details
/// 
/// Request body:
/// - asset_id: UUID of the asset
/// - proposal_type: Type of proposal (Maintenance, UsageScheduling, AssetSale, FeeAdjustment, GovernanceChange)
/// - title: Proposal title (1-200 characters)
/// - description: Proposal description (1-1000 characters)
/// - voting_period_days: Voting period in days (1-30)
/// - execution_data: Optional execution data (max 256 characters)
/// 
/// Response:
/// - 201 Created: Proposal created successfully
/// - 400 Bad Request: Invalid proposal format
/// - 404 Not Found: Asset not found
/// - 500 Internal Server Error: Failed to create proposal
pub async fn create_proposal(
    governance_service: web::Data<GovernanceService>,
    request: web::Json<CreateProposalRequest>,
    // In production, extract proposer address from authenticated user
    // For now, we'll use a query parameter
    proposer_address: web::Query<ProposerAddress>,
) -> Result<HttpResponse, AppError> {
    let proposal = governance_service
        .create_proposal(request.into_inner(), &proposer_address.address)
        .await?;

    Ok(HttpResponse::Created().json(CreateProposalResponse { proposal }))
}

/// Get proposal by ID
/// 
/// GET /api/proposals/:id
/// 
/// Response:
/// - 200 OK: Proposal found
/// - 404 Not Found: Proposal not found
pub async fn get_proposal(
    governance_service: web::Data<GovernanceService>,
    proposal_id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let proposal = governance_service.get_proposal(*proposal_id).await?;
    Ok(HttpResponse::Ok().json(proposal))
}

/// Get proposals by asset
/// 
/// GET /api/assets/:asset_id/proposals
/// 
/// Response:
/// - 200 OK: List of proposals for the asset
pub async fn get_proposals_by_asset(
    governance_service: web::Data<GovernanceService>,
    asset_id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let proposals = governance_service.get_proposals_by_asset(*asset_id).await?;
    Ok(HttpResponse::Ok().json(proposals))
}

/// Get active proposals
/// 
/// GET /api/proposals/active
/// 
/// Response:
/// - 200 OK: List of active proposals
pub async fn get_active_proposals(
    governance_service: web::Data<GovernanceService>,
) -> Result<HttpResponse, AppError> {
    let proposals = governance_service.get_active_proposals().await?;
    Ok(HttpResponse::Ok().json(proposals))
}

/// Cast a vote on a proposal
/// 
/// POST /api/proposals/:id/vote
/// 
/// Requirements 6.3, 6.4, 6.9: Calculate voting power, record vote, prevent manipulation
/// 
/// Request body:
/// - support: Boolean indicating vote (true = for, false = against)
/// - signature: Wallet signature for verification
/// 
/// Query parameters:
/// - voter_address: Solana address of the voter (in production, from authenticated session)
/// 
/// Response:
/// - 201 Created: Vote cast successfully
/// - 400 Bad Request: Invalid vote (already voted, no voting power, etc.)
/// - 404 Not Found: Proposal not found
/// - 500 Internal Server Error: Failed to cast vote
pub async fn cast_vote(
    governance_service: web::Data<GovernanceService>,
    proposal_id: web::Path<Uuid>,
    request: web::Json<CastVoteRequest>,
    // In production, extract voter address from authenticated user
    // For now, we'll use a query parameter
    voter_address: web::Query<VoterAddress>,
) -> Result<HttpResponse, AppError> {
    let vote = governance_service
        .cast_vote(
            *proposal_id,
            &voter_address.address,
            request.support,
            &request.signature,
        )
        .await?;

    Ok(HttpResponse::Created().json(CastVoteResponse {
        vote: vote.clone(),
        proposal_id: vote.proposal_id,
        voter_address: vote.voter_address.clone(),
        support: vote.support,
        voting_power: vote.voting_power,
    }))
}

/// Get votes for a proposal
/// 
/// GET /api/proposals/:id/votes
/// 
/// Response:
/// - 200 OK: List of votes for the proposal
/// - 404 Not Found: Proposal not found
pub async fn get_votes(
    governance_service: web::Data<GovernanceService>,
    proposal_id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let votes = governance_service.get_votes(*proposal_id).await?;
    Ok(HttpResponse::Ok().json(votes))
}

/// Get voting power for a voter on a proposal
/// 
/// GET /api/proposals/:id/voting-power
/// 
/// Query parameters:
/// - voter_address: Solana address of the voter
/// 
/// Response:
/// - 200 OK: Voting power as decimal
/// - 404 Not Found: Proposal not found
pub async fn get_voting_power(
    governance_service: web::Data<GovernanceService>,
    proposal_id: web::Path<Uuid>,
    voter_address: web::Query<VoterAddress>,
) -> Result<HttpResponse, AppError> {
    let voting_power = governance_service
        .get_voter_power(*proposal_id, &voter_address.address)
        .await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "proposal_id": *proposal_id,
        "voter_address": voter_address.address,
        "voting_power": voting_power,
    })))
}

/// Execute an approved proposal
/// 
/// POST /api/proposals/:id/execute
/// 
/// Requirements 6.8: Execute proposal via MultiSig program and mark as executed
/// 
/// Query parameters:
/// - executor_address: Solana address of the executor (in production, from authenticated session)
/// 
/// Response:
/// - 200 OK: Proposal executed successfully
/// - 400 Bad Request: Proposal not approved or already executed
/// - 404 Not Found: Proposal not found
/// - 500 Internal Server Error: Failed to execute proposal
pub async fn execute_proposal(
    governance_service: web::Data<GovernanceService>,
    proposal_id: web::Path<Uuid>,
    // In production, extract executor address from authenticated user
    // For now, we'll use a query parameter
    executor_address: web::Query<ExecutorAddress>,
) -> Result<HttpResponse, AppError> {
    let executed_proposal = governance_service
        .execute_proposal(*proposal_id, &executor_address.address)
        .await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "proposal": executed_proposal,
        "message": "Proposal executed successfully",
    })))
}

/// Query parameter for executor address
/// In production, this would be extracted from the authenticated user's session
#[derive(Debug, Deserialize)]
pub struct ExecutorAddress {
    pub address: String,
}

/// Query parameter for voter address
/// In production, this would be extracted from the authenticated user's session
#[derive(Debug, Deserialize)]
pub struct VoterAddress {
    pub address: String,
}

/// Query parameter for proposer address
/// In production, this would be extracted from the authenticated user's session
#[derive(Debug, Deserialize)]
pub struct ProposerAddress {
    pub address: String,
}

/// Configure governance routes
pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api")
            .route("/proposals", web::post().to(create_proposal))
            .route("/proposals/active", web::get().to(get_active_proposals))
            .route("/proposals/{id}", web::get().to(get_proposal))
            .route("/proposals/{id}/vote", web::post().to(cast_vote))
            .route("/proposals/{id}/votes", web::get().to(get_votes))
            .route("/proposals/{id}/voting-power", web::get().to(get_voting_power))
            .route("/proposals/{id}/execute", web::post().to(execute_proposal))
            .route(
                "/assets/{asset_id}/proposals",
                web::get().to(get_proposals_by_asset),
            ),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::proposal::ProposalType;
    use actix_web::{test, App};

    #[actix_web::test]
    async fn test_create_proposal_endpoint() {
        // This is a placeholder test
        // In production, we would:
        // 1. Set up a test database
        // 2. Create mock Solana client
        // 3. Initialize the governance service
        // 4. Make a request to the endpoint
        // 5. Verify the response

        let request = CreateProposalRequest {
            asset_id: Uuid::new_v4(),
            proposal_type: ProposalType::Maintenance,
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
