use crate::error::AppError;
use crate::models::proposal::{Proposal, ProposalStatus, ProposalType, Vote};
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use sqlx::PgPool;
use uuid::Uuid;

/// Repository for proposal-related database operations
#[derive(Clone)]
pub struct ProposalRepository {
    pool: PgPool,
}

impl ProposalRepository {
    /// Create a new proposal repository
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Create a new proposal
    pub async fn create(
        &self,
        asset_id: Uuid,
        proposal_type: ProposalType,
        title: &str,
        description: Option<&str>,
        proposer_address: &str,
        voting_start_time: DateTime<Utc>,
        voting_end_time: DateTime<Utc>,
        total_voting_power: Decimal,
        quorum_required: Decimal,
        execution_data: Option<&str>,
    ) -> Result<Proposal, AppError> {
        let proposal = sqlx::query_as::<_, Proposal>(
            r#"
            INSERT INTO proposals (
                asset_id, proposal_type, title, description, proposer_address,
                voting_start_time, voting_end_time, status, total_voting_power,
                quorum_required, execution_data, created_at
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
            RETURNING *
            "#,
        )
        .bind(asset_id)
        .bind(proposal_type.to_string())
        .bind(title)
        .bind(description)
        .bind(proposer_address)
        .bind(voting_start_time)
        .bind(voting_end_time)
        .bind(ProposalStatus::Active.to_string())
        .bind(total_voting_power)
        .bind(quorum_required)
        .bind(execution_data)
        .bind(Utc::now())
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(proposal)
    }

    /// Find proposal by ID
    pub async fn find_by_id(&self, id: Uuid) -> Result<Option<Proposal>, AppError> {
        let proposal = sqlx::query_as::<_, Proposal>(
            r#"
            SELECT * FROM proposals WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(proposal)
    }

    /// Get proposals by asset
    pub async fn get_by_asset(&self, asset_id: Uuid) -> Result<Vec<Proposal>, AppError> {
        let proposals = sqlx::query_as::<_, Proposal>(
            r#"
            SELECT * FROM proposals
            WHERE asset_id = $1
            ORDER BY created_at DESC
            "#,
        )
        .bind(asset_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(proposals)
    }

    /// Get active proposals
    pub async fn get_active(&self) -> Result<Vec<Proposal>, AppError> {
        let proposals = sqlx::query_as::<_, Proposal>(
            r#"
            SELECT * FROM proposals
            WHERE status = 'ACTIVE'
            AND voting_start_time <= $1
            AND voting_end_time >= $1
            ORDER BY voting_end_time ASC
            "#,
        )
        .bind(Utc::now())
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(proposals)
    }

    /// Get proposals that need tallying (voting ended but not tallied)
    pub async fn get_needs_tallying(&self) -> Result<Vec<Proposal>, AppError> {
        let proposals = sqlx::query_as::<_, Proposal>(
            r#"
            SELECT * FROM proposals
            WHERE status = 'ACTIVE'
            AND voting_end_time < $1
            ORDER BY voting_end_time ASC
            "#,
        )
        .bind(Utc::now())
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(proposals)
    }

    /// Update proposal status
    pub async fn update_status(
        &self,
        id: Uuid,
        status: ProposalStatus,
    ) -> Result<Proposal, AppError> {
        let proposal = sqlx::query_as::<_, Proposal>(
            r#"
            UPDATE proposals
            SET status = $1
            WHERE id = $2
            RETURNING *
            "#,
        )
        .bind(status.to_string())
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(proposal)
    }

    /// Update proposal vote tallies
    pub async fn update_vote_tallies(
        &self,
        id: Uuid,
        votes_for: Decimal,
        votes_against: Decimal,
    ) -> Result<Proposal, AppError> {
        let proposal = sqlx::query_as::<_, Proposal>(
            r#"
            UPDATE proposals
            SET votes_for = $1, votes_against = $2
            WHERE id = $3
            RETURNING *
            "#,
        )
        .bind(votes_for)
        .bind(votes_against)
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(proposal)
    }

    /// Mark proposal as executed
    pub async fn mark_executed(&self, id: Uuid) -> Result<Proposal, AppError> {
        let proposal = sqlx::query_as::<_, Proposal>(
            r#"
            UPDATE proposals
            SET status = $1, executed_at = $2
            WHERE id = $3
            RETURNING *
            "#,
        )
        .bind(ProposalStatus::Executed.to_string())
        .bind(Utc::now())
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(proposal)
    }

    /// Create a vote
    pub async fn create_vote(
        &self,
        proposal_id: Uuid,
        voter_address: &str,
        support: bool,
        voting_power: Decimal,
        tx_hash: Option<&str>,
    ) -> Result<Vote, AppError> {
        let vote = sqlx::query_as::<_, Vote>(
            r#"
            INSERT INTO votes (proposal_id, voter_address, support, voting_power, tx_hash, voted_at)
            VALUES ($1, $2, $3, $4, $5, $6)
            RETURNING *
            "#,
        )
        .bind(proposal_id)
        .bind(voter_address)
        .bind(support)
        .bind(voting_power)
        .bind(tx_hash)
        .bind(Utc::now())
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(vote)
    }

    /// Get votes for a proposal
    pub async fn get_votes(&self, proposal_id: Uuid) -> Result<Vec<Vote>, AppError> {
        let votes = sqlx::query_as::<_, Vote>(
            r#"
            SELECT * FROM votes
            WHERE proposal_id = $1
            ORDER BY voted_at DESC
            "#,
        )
        .bind(proposal_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(votes)
    }

    /// Check if user has voted
    pub async fn has_voted(
        &self,
        proposal_id: Uuid,
        voter_address: &str,
    ) -> Result<bool, AppError> {
        let count: (i64,) = sqlx::query_as(
            r#"
            SELECT COUNT(*) FROM votes
            WHERE proposal_id = $1 AND voter_address = $2
            "#,
        )
        .bind(proposal_id)
        .bind(voter_address)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(count.0 > 0)
    }

    /// List all proposals with pagination
    pub async fn list(
        &self,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Proposal>, AppError> {
        let proposals = sqlx::query_as::<_, Proposal>(
            r#"
            SELECT * FROM proposals
            ORDER BY created_at DESC
            LIMIT $1 OFFSET $2
            "#,
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(proposals)
    }
}
