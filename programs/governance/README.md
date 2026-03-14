# Governance Program

The Governance program implements decentralized governance for co-owned assets on the Solana blockchain. It enables token holders to create proposals, vote on them, and execute approved decisions.

## Overview

This program provides the on-chain infrastructure for asset governance, allowing co-owners to participate in decision-making proportional to their ownership stake.

## Features

### 1. Proposal Creation
- Any token holder can create a governance proposal
- Supports multiple proposal types:
  - Maintenance decisions
  - Usage scheduling
  - Asset sale
  - Fee adjustments
  - Governance changes
- Configurable voting period (1-30 days)
- Configurable quorum requirements
- Optional execution data for on-chain actions

### 2. Voting with Snapshot
- Voting power based on token holdings
- Snapshot taken at proposal creation time
- Immutable vote recording on-chain
- Support for both "for" and "against" votes
- Real-time vote tallying

### 3. Quorum Checking
- Configurable quorum threshold (in basis points)
- Automatic quorum verification
- Proposal passes only if:
  - Quorum is met (total votes >= quorum threshold)
  - More votes "for" than "against"

### 4. Proposal Execution
- Only approved proposals can be executed
- Execution tracked with timestamp
- Event emission for backend integration
- Extensible for future on-chain execution logic

## Instructions

### `create_proposal`

Creates a new governance proposal for an asset.

**Parameters:**
- `proposal_id`: Unique identifier for the proposal
- `proposal_type`: Type of proposal (Maintenance, UsageScheduling, AssetSale, FeeAdjustment, GovernanceChange)
- `title`: Proposal title (max 200 characters)
- `description`: Proposal description (max 1000 characters)
- `voting_period_days`: Duration of voting period (1-30 days)
- `quorum_required`: Quorum threshold in basis points (1-10000, where 10000 = 100%)
- `execution_data`: Optional data for on-chain execution (max 256 bytes)

**Accounts:**
- `proposal`: The proposal account to create (PDA)
- `asset`: The asset this proposal is for
- `mint`: The asset's token mint
- `proposer_token_account`: Proposer's token account (must hold tokens)
- `proposer`: The proposer (signer)
- `system_program`: System program

**Requirements:**
- Proposer must hold at least one token
- Title must be 1-200 characters
- Description must be 1-1000 characters
- Voting period must be 1-30 days
- Quorum must be 1-10000 basis points

### `cast_vote`

Cast a vote on an active proposal.

**Parameters:**
- `support`: Whether to vote for (true) or against (false) the proposal

**Accounts:**
- `proposal`: The proposal to vote on
- `vote`: The vote record to create (PDA)
- `voter_token_account`: Voter's token account
- `voter`: The voter (signer)
- `system_program`: System program

**Requirements:**
- Voting period must be active
- Voter must hold at least one token
- Each voter can only vote once per proposal

### `tally_votes`

Tally votes and determine the proposal outcome.

**Parameters:** None

**Accounts:**
- `proposal`: The proposal to tally

**Requirements:**
- Voting period must have ended
- Proposal must be in Active status

**Outcome:**
- Sets proposal status to Passed if quorum met and votes_for > votes_against
- Sets proposal status to Rejected otherwise

### `execute_proposal`

Execute an approved proposal.

**Parameters:** None

**Accounts:**
- `proposal`: The proposal to execute
- `asset`: The asset this proposal is for
- `executor`: The executor (signer, typically asset authority or multisig)

**Requirements:**
- Proposal must be in Passed status

## Data Structures

### Proposal

```rust
pub struct Proposal {
    pub asset: Pubkey,                      // The asset this proposal is for
    pub proposal_type: ProposalType,        // Type of proposal
    pub title: String,                      // Title (max 200 chars)
    pub description: String,                // Description (max 1000 chars)
    pub proposer: Pubkey,                   // Proposer's address
    pub voting_start_time: i64,             // Voting start timestamp
    pub voting_end_time: i64,               // Voting end timestamp
    pub status: ProposalStatus,             // Current status
    pub total_voting_power: u64,            // Total voting power (snapshot)
    pub votes_for: u64,                     // Votes in favor
    pub votes_against: u64,                 // Votes against
    pub quorum_required: u64,               // Quorum threshold (basis points)
    pub execution_data: Option<Vec<u8>>,    // Optional execution data
    pub executed_at: Option<i64>,           // Execution timestamp
    pub created_at: i64,                    // Creation timestamp
    pub bump: u8,                           // PDA bump
}
```

### Vote

```rust
pub struct Vote {
    pub proposal: Pubkey,       // The proposal this vote is for
    pub voter: Pubkey,          // The voter's address
    pub support: bool,          // Vote direction (true = for, false = against)
    pub voting_power: u64,      // Voting power at time of vote
    pub voted_at: i64,          // Vote timestamp
    pub bump: u8,               // PDA bump
}
```

## Events

### ProposalCreated
Emitted when a new proposal is created.

### VoteCast
Emitted when a vote is cast, includes updated vote tallies.

### VotesTallied
Emitted when votes are tallied, includes final outcome.

### ProposalExecuted
Emitted when a proposal is executed.

## Quorum Logic

The quorum checking logic ensures democratic participation:

```rust
// Quorum is met if total votes >= (total_voting_power * quorum_required / 10000)
pub fn has_quorum(&self) -> bool {
    let total_votes = self.votes_for + self.votes_against;
    let quorum_threshold = (self.total_voting_power * self.quorum_required) / 10000;
    total_votes >= quorum_threshold
}

// Proposal passes if quorum is met AND more votes for than against
pub fn has_passed(&self) -> bool {
    self.has_quorum() && self.votes_for > self.votes_against
}
```

## Example Usage

### Creating a Proposal

```typescript
const proposalId = "maintenance-2024-01";
const tx = await program.methods
  .createProposal(
    proposalId,
    { maintenance: {} },
    "Roof Repair Proposal",
    "Proposal to repair the roof of the property...",
    7, // 7 days voting period
    3000, // 30% quorum
    null // no execution data
  )
  .accounts({
    proposal: proposalPda,
    asset: assetPda,
    mint: mintPubkey,
    proposerTokenAccount: proposerTokenAccount,
    proposer: proposer.publicKey,
    systemProgram: SystemProgram.programId,
  })
  .signers([proposer])
  .rpc();
```

### Casting a Vote

```typescript
const tx = await program.methods
  .castVote(true) // vote in favor
  .accounts({
    proposal: proposalPda,
    vote: votePda,
    voterTokenAccount: voterTokenAccount,
    voter: voter.publicKey,
    systemProgram: SystemProgram.programId,
  })
  .signers([voter])
  .rpc();
```

### Tallying Votes

```typescript
const tx = await program.methods
  .tallyVotes()
  .accounts({
    proposal: proposalPda,
  })
  .rpc();
```

### Executing a Proposal

```typescript
const tx = await program.methods
  .executeProposal()
  .accounts({
    proposal: proposalPda,
    asset: assetPda,
    executor: executor.publicKey,
  })
  .signers([executor])
  .rpc();
```

## Requirements Mapping

This implementation satisfies the following requirements from the design document:

- **Requirement 6.1**: Proposal creation with format validation
- **Requirement 6.3**: Voting power calculation based on token holdings
- **Requirement 6.4**: Vote recording on-chain with timestamp
- **Requirement 6.5**: Vote tallying and quorum verification
- **Requirement 6.6**: Quorum and approval determination
- **Requirement 6.8**: Proposal execution with multisig support
- **Requirement 6.9**: Snapshot voting power at proposal creation time

## Testing

Run the test suite:

```bash
cargo test --manifest-path programs/governance/Cargo.toml
```

The test suite includes:
- Unit tests for quorum logic
- Unit tests for voting period validation
- Unit tests for proposal status transitions
- Placeholder integration tests (to be expanded)

## Security Considerations

1. **Snapshot Voting**: Voting power is snapshotted at proposal creation to prevent vote manipulation through token transfers
2. **One Vote Per User**: Each user can only vote once per proposal (enforced by PDA seeds)
3. **Time-Based Validation**: Voting is only allowed during the active voting period
4. **Status Checks**: Proposals can only be executed if they have passed
5. **Token Ownership**: Only token holders can create proposals and vote

## Future Enhancements

1. **Delegation**: Allow token holders to delegate their voting power
2. **Vote Changing**: Allow users to change their vote before the voting period ends
3. **Proposal Cancellation**: Allow proposers to cancel proposals before voting ends
4. **Execution Logic**: Implement on-chain execution for different proposal types
5. **Timelock**: Add timelock period between approval and execution for security

## Integration with Backend

The backend service should listen for the following events:
- `ProposalCreated`: Notify all co-owners
- `VoteCast`: Update vote tallies in database
- `VotesTallied`: Update proposal status
- `ProposalExecuted`: Perform off-chain actions based on proposal type

## License

See workspace license.
