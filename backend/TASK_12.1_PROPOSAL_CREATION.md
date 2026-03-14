# Task 12.1: Proposal Creation Implementation

## Overview

This task implements the proposal creation functionality for the governance service, including:
- Backend service for creating proposals
- Validation of proposal format
- Integration with Solana Governance program
- Database storage of proposals
- REST API endpoint for proposal creation

## Requirements Addressed

**Requirement 6.1**: Platform SHALL validate proposal format and required details

## Implementation Details

### 1. Governance Service (`backend/src/services/governance.rs`)

The `GovernanceService` provides the core business logic for proposal creation:

#### Key Features:
- **Proposal Format Validation**: Validates all required fields before creating a proposal
  - Title: 1-200 characters
  - Description: 1-1000 characters
  - Voting period: 1-30 days
  - Execution data: max 256 characters (optional)

- **Solana Integration**: Creates proposals on-chain using the Governance program
  - Derives proposal PDA (Program Derived Address)
  - Constructs and sends transaction to Solana
  - Retrieves token supply for voting power calculation

- **Database Storage**: Stores proposal metadata in PostgreSQL for off-chain tracking
  - Proposal details (title, description, type)
  - Voting period timestamps
  - Quorum requirements
  - Execution data

#### Validation Rules:
```rust
// Title validation
- Must not be empty
- Maximum 200 characters

// Description validation
- Must not be empty
- Maximum 1000 characters

// Voting period validation
- Minimum 1 day
- Maximum 30 days

// Execution data validation (optional)
- Maximum 256 characters
```

### 2. API Handler (`backend/src/handlers/governance.rs`)

REST API endpoints for governance operations:

#### POST /api/proposals
Creates a new governance proposal.

**Request Body:**
```json
{
  "asset_id": "uuid",
  "proposal_type": "Maintenance|UsageScheduling|AssetSale|FeeAdjustment|GovernanceChange",
  "title": "string (1-200 chars)",
  "description": "string (1-1000 chars)",
  "voting_period_days": "number (1-30)",
  "execution_data": "optional string (max 256 chars)"
}
```

**Query Parameters:**
- `address`: Proposer's Solana wallet address

**Response (201 Created):**
```json
{
  "proposal": {
    "id": "uuid",
    "asset_id": "uuid",
    "proposal_type": "string",
    "title": "string",
    "description": "string",
    "proposer_address": "string",
    "voting_start_time": "timestamp",
    "voting_end_time": "timestamp",
    "status": "ACTIVE",
    "votes_for": "0",
    "votes_against": "0",
    "total_voting_power": "number",
    "quorum_required": "number",
    "execution_data": "optional string",
    "created_at": "timestamp"
  }
}
```

**Error Responses:**
- `400 Bad Request`: Invalid proposal format
- `404 Not Found`: Asset not found
- `500 Internal Server Error`: Failed to create proposal

#### Other Endpoints:
- `GET /api/proposals/:id` - Get proposal by ID
- `GET /api/assets/:asset_id/proposals` - Get proposals for an asset
- `GET /api/proposals/active` - Get all active proposals

### 3. Solana Integration

The service integrates with the Solana Governance program deployed in Task 3.6:

#### On-Chain Proposal Creation:
1. Derives proposal PDA using seeds: `["proposal", asset_pubkey, proposal_id]`
2. Constructs instruction with proposal data
3. Signs and sends transaction using payer keypair
4. Waits for confirmation
5. Returns proposal PDA

#### Token Supply Retrieval:
- Queries Solana RPC for token mint supply
- Uses supply as total voting power
- Stores in database for vote tallying

### 4. Data Models

The proposal models are defined in `backend/src/models/proposal.rs`:

- `Proposal`: Main proposal struct with all fields
- `ProposalType`: Enum for proposal types
- `ProposalStatus`: Enum for proposal status
- `CreateProposalRequest`: Request DTO for creating proposals
- `Vote`: Vote record struct
- `VoteTally`: Vote tally result struct

### 5. Repository Layer

The `ProposalRepository` (`backend/src/repositories/proposal.rs`) provides database operations:

- `create()`: Insert new proposal
- `find_by_id()`: Get proposal by ID
- `get_by_asset()`: Get proposals for an asset
- `get_active()`: Get active proposals
- `update_status()`: Update proposal status
- `update_vote_tallies()`: Update vote counts
- `mark_executed()`: Mark proposal as executed
- `create_vote()`: Record a vote
- `get_votes()`: Get votes for a proposal
- `has_voted()`: Check if user has voted

## Testing

### Unit Tests

The service includes comprehensive unit tests for validation logic:

```rust
// Test cases in backend/src/services/governance.rs
- test_validate_proposal_format_valid
- test_validate_proposal_format_empty_title
- test_validate_proposal_format_title_too_long
- test_validate_proposal_format_empty_description
- test_validate_proposal_format_description_too_long
- test_validate_proposal_format_voting_period_too_short
- test_validate_proposal_format_voting_period_too_long
- test_validate_proposal_format_execution_data_too_long
```

### Integration Tests

Integration tests are provided in `backend/tests/governance_service_test.rs`:

```rust
// Test cases
- test_validate_proposal_format: Tests all validation rules
- test_proposal_types: Tests all proposal type variants
- test_proposal_with_execution_data: Tests execution data handling
```

## Configuration

The service requires the following configuration:

```env
# Solana RPC URL
SOLANA_RPC_URL=https://api.devnet.solana.com

# Governance Program ID (deployed in Task 3.6)
GOVERNANCE_PROGRAM_ID=<program_id>

# Payer keypair for signing transactions
# In production, use a secure key management system
```

## Usage Example

```rust
use backend::services::governance::GovernanceService;
use backend::models::proposal::{CreateProposalRequest, ProposalType};

// Initialize service
let governance_service = GovernanceService::new(
    proposal_repo,
    asset_repo,
    "https://api.devnet.solana.com".to_string(),
    "3yXKvPMKZmYKVWjKdW8qU3qU8zU8zU8zU8zU8zU8zU8z".to_string(),
    payer_keypair,
)?;

// Create proposal
let request = CreateProposalRequest {
    asset_id: asset_id,
    proposal_type: ProposalType::Maintenance,
    title: "Repair Roof".to_string(),
    description: "Proposal to repair the roof of the property".to_string(),
    voting_period_days: 7,
    execution_data: None,
};

let proposal = governance_service
    .create_proposal(request, "proposer_solana_address")
    .await?;
```

## Architecture Decisions

### 1. Arc for Shared State
The service uses `Arc<RpcClient>` and `Arc<Keypair>` instead of deriving `Clone` because:
- `RpcClient` and `Keypair` don't implement `Clone`
- Arc provides thread-safe reference counting
- Allows the service to be used in async contexts

### 2. Dual Storage (On-Chain + Database)
Proposals are stored both on-chain and in the database:
- **On-chain**: Source of truth for voting and execution
- **Database**: Fast queries, filtering, and off-chain tracking
- Synchronization happens during proposal creation

### 3. Quorum Calculation
Default quorum is set to 50% (5000 basis points):
- Can be customized per proposal type
- Asset sale proposals may require supermajority (66%)
- Stored in database for easy querying

## Security Considerations

1. **Input Validation**: All inputs are validated before processing
2. **Transaction Signing**: Uses secure keypair for signing transactions
3. **Error Handling**: Comprehensive error handling with descriptive messages
4. **Access Control**: In production, integrate with authentication middleware
5. **Rate Limiting**: Should be added to prevent spam proposals

## Future Enhancements

1. **Proposal Templates**: Pre-defined templates for common proposal types
2. **Proposal Amendments**: Allow proposers to amend proposals before voting starts
3. **Proposal Cancellation**: Allow proposers to cancel proposals
4. **Notification System**: Notify co-owners when proposals are created
5. **Proposal Discussion**: Add comments/discussion threads to proposals
6. **Proposal History**: Track proposal lifecycle events

## Dependencies

- `solana-client`: Solana RPC client for blockchain interaction
- `solana-sdk`: Solana SDK for transaction construction
- `sqlx`: Database operations
- `chrono`: Date/time handling
- `rust_decimal`: Decimal arithmetic for voting power
- `uuid`: Unique identifiers

## Related Tasks

- **Task 3.6**: Governance Solana program implementation
- **Task 12.2**: Property test for proposal format validation
- **Task 12.3**: Proposal notification implementation
- **Task 12.5**: Voting mechanism implementation
- **Task 12.7**: Vote tallying implementation
- **Task 12.8**: Proposal execution implementation

## Status

✅ **COMPLETED**

- [x] Governance service implementation
- [x] Proposal format validation
- [x] Solana program integration
- [x] Database storage
- [x] REST API endpoints
- [x] Unit tests
- [x] Integration tests
- [x] Documentation

## Notes

- The implementation assumes the Governance program from Task 3.6 is deployed
- In production, the payer keypair should be managed securely (e.g., AWS KMS, HashiCorp Vault)
- The proposer address is currently passed as a query parameter; in production, it should be extracted from the authenticated user's session
- The instruction data construction is simplified; in production, use Anchor's generated IDL for proper serialization
