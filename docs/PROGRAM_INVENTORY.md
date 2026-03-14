# Solana Program Inventory

## Overview

This document provides a comprehensive inventory of all Solana programs in the Co-Ownership Marketplace Platform, including their purpose, structure, dependencies, and security considerations.

**Last Updated**: 2024  
**Total Programs**: 4  
**Total Lines of Code**: ~4,100 LOC  
**Language**: Rust (Anchor Framework)

---

## Table of Contents

1. [OwnershipToken Program](#1-ownershiptoken-program)
2. [Escrow Program](#2-escrow-program)
3. [Governance Program](#3-governance-program)
4. [MultiSig Program](#4-multisig-program)
5. [Program Dependencies](#program-dependencies)
6. [Cross-Program Interactions](#cross-program-interactions)

---

## 1. OwnershipToken Program

### Basic Information

| Property | Value |
|----------|-------|
| **Name** | OwnershipToken |
| **Location** | `programs/ownership-token/` |
| **Program ID (Devnet)** | [TBD] |
| **Program ID (Mainnet)** | [TBD] |
| **Lines of Code** | ~1,500 |
| **Complexity** | High |
| **Anchor Version** | 0.29.0 |

### Purpose

Manages fractional ownership of assets through SPL tokens with extensions for compliance, governance, and revenue distribution.

### Key Features

1. **Asset Initialization**
   - Create new assets with unique IDs
   - Define total ownership fractions
   - Set compliance requirements

2. **Token Minting**
   - Mint ownership tokens to initial owners
   - Track minted vs total fractions
   - Record ownership with timestamps

3. **Transfer with Restrictions**
   - Enforce holding period
   - Verify accredited investor status
   - Update ownership records

4. **Voting Power Calculation**
   - Calculate proportional voting power
   - Snapshot-based voting

5. **Revenue Distribution**
   - Proportional revenue distribution
   - Verify distribution amounts
   - Transfer via CPI

6. **Compliance Management**
   - Track KYC verification
   - Record accredited investor status
   - Set expiration dates

7. **Emergency Controls**
   - Pause/unpause operations
   - Circuit breaker functionality

### Account Structures

#### Asset
```rust
pub struct Asset {
    pub authority: Pubkey,           // Asset manager
    pub asset_id: String,            // Unique identifier (max 64 chars)
    pub total_fractions: u64,        // Total ownership fractions
    pub minted_fractions: u64,       // Currently minted fractions
    pub asset_uri: String,           // Metadata URI (max 200 chars)
    pub mint: Pubkey,                // SPL Token mint address
    pub holding_period_days: u64,    // Days before transfer allowed
    pub requires_accredited: bool,   // Accredited investor requirement
    pub created_at: i64,             // Creation timestamp
    pub paused: bool,                // Emergency pause state
    pub bump: u8,                    // PDA bump seed
}
```

**Size**: 8 + 32 + 68 + 8 + 8 + 204 + 32 + 8 + 1 + 8 + 1 + 1 = 379 bytes

**PDA Seeds**: `["asset", asset_id.as_bytes()]`

#### OwnershipRecord
```rust
pub struct OwnershipRecord {
    pub asset: Pubkey,      // Associated asset
    pub owner: Pubkey,      // Token holder
    pub amount: u64,        // Number of tokens owned
    pub acquired_at: i64,   // Acquisition timestamp
    pub bump: u8,           // PDA bump seed
}
```

**Size**: 8 + 32 + 32 + 8 + 8 + 1 = 89 bytes

**PDA Seeds**: `["ownership", asset.key(), owner.key()]`

#### ComplianceRecord
```rust
pub struct ComplianceRecord {
    pub user: Pubkey,           // User account
    pub is_accredited: bool,    // Accredited investor status
    pub kyc_verified: bool,     // KYC verification status
    pub created_at: i64,        // Creation timestamp
    pub expires_at: i64,        // Expiration timestamp
    pub bump: u8,               // PDA bump seed
}
```

**Size**: 8 + 32 + 1 + 1 + 8 + 8 + 1 = 59 bytes

**PDA Seeds**: `["compliance", user.key()]`

### Instructions

| Instruction | Accounts | Parameters | Complexity |
|-------------|----------|------------|------------|
| `initialize_asset` | 7 | 5 | Medium |
| `mint_tokens` | 6 | 1 | Low |
| `transfer_with_restrictions` | 8 | 1 | High |
| `get_voting_power` | 2 | 0 | Low |
| `distribute_revenue` | 7 | 2 | Medium |
| `initialize_compliance` | 4 | 3 | Low |
| `pause_asset` | 2 | 0 | Low |
| `unpause_asset` | 2 | 0 | Low |

### Dependencies

- `anchor-lang = "0.29.0"`
- `anchor-spl = "0.29.0"`
- `spl-token = "4.0"`

### Security Considerations

1. **Authorization**: All privileged operations check authority
2. **Arithmetic**: All calculations use checked operations
3. **PDA Security**: Deterministic derivation with unique seeds
4. **Transfer Restrictions**: Enforced at program level
5. **Circuit Breaker**: Emergency pause functionality

### Requirements Mapping

- **2.1**: Asset listing approval and smart contract deployment
- **2.2**: Token minting equal to specified fraction count
- **2.3**: Hybrid token standard (fungible characteristics)
- **2.4**: Initial token assignment to asset owner
- **2.5**: Transfer restrictions based on jurisdiction
- **2.6**: Multisig controls (via authority)
- **2.7**: Event emission for indexer tracking
- **2.8**: Upgradeability (via Anchor/Solana upgrade authority)
- **4.2**: KYC verification requirement
- **4.7**: Accredited investor verification
- **6.3**: Voting power calculation
- **8.2, 8.3, 8.4**: Revenue distribution
- **12.5**: Circuit breaker functionality

---

## 2. Escrow Program

### Basic Information

| Property | Value |
|----------|-------|
| **Name** | Escrow |
| **Location** | `programs/escrow/` |
| **Program ID (Devnet)** | [TBD] |
| **Program ID (Mainnet)** | [TBD] |
| **Lines of Code** | ~800 |
| **Complexity** | Medium |
| **Anchor Version** | 0.29.0 |

### Purpose

Implements escrow mechanism for secondary market trading of ownership tokens, enabling safe peer-to-peer transactions.

### Key Features

1. **Sell Order Creation**
   - Create sell orders
   - Lock tokens in escrow
   - Set price per token

2. **Buy Order Fulfillment**
   - Accept payment
   - Release tokens to buyer
   - Distribute proceeds to seller

3. **Order Cancellation**
   - Cancel active orders
   - Return tokens to seller

4. **Payment Distribution**
   - Calculate platform fees
   - Distribute to seller and platform

### Account Structures

#### SellOrder
```rust
pub struct SellOrder {
    pub order_id: u64,                    // Unique order identifier
    pub seller: Pubkey,                   // Seller's public key
    pub asset: Pubkey,                    // Asset being sold
    pub mint: Pubkey,                     // Ownership token mint
    pub escrow_token_account: Pubkey,     // Escrow holding locked tokens
    pub amount: u64,                      // Number of tokens for sale
    pub price_per_token: u64,             // Price per token (in lamports or token units)
    pub payment_token: Pubkey,            // Payment token (System Program for SOL)
    pub created_at: i64,                  // Creation timestamp
    pub is_active: bool,                  // Order status
    pub bump: u8,                         // PDA bump seed
}
```

**Size**: 8 + 8 + 32 + 32 + 32 + 32 + 8 + 8 + 32 + 8 + 1 + 1 = 202 bytes

**PDA Seeds**: `["sell_order", seller.key(), order_id.to_le_bytes()]`

### Instructions

| Instruction | Accounts | Parameters | Complexity |
|-------------|----------|------------|------------|
| `create_sell_order` | 10 | 3 | Medium |
| `fill_buy_order` | 11 | 2 | High |
| `cancel_order` | 5 | 1 | Low |

### Dependencies

- `anchor-lang = "0.29.0"`
- `anchor-spl = "0.29.0"`
- `spl-token = "4.0"`

### Security Considerations

1. **Escrow Lock**: Tokens locked in PDA-controlled account
2. **Atomic Operations**: Payment and token transfer in single transaction
3. **Authorization**: Only seller can cancel orders
4. **Fee Validation**: Platform fee capped at 100%
5. **State Management**: Orders marked inactive after fill/cancel

### Requirements Mapping

- **5.1**: Create sell orders in secondary market
- **5.2**: Lock ownership tokens in escrow smart contract
- **5.4**: Verify buyer payment
- **5.5**: Transfer ownership tokens from escrow to buyer
- **5.6**: Release payment to seller minus transaction fee

---

## 3. Governance Program

### Basic Information

| Property | Value |
|----------|-------|
| **Name** | Governance |
| **Location** | `programs/governance/` |
| **Program ID (Devnet)** | [TBD] |
| **Program ID (Mainnet)** | [TBD] |
| **Lines of Code** | ~1,200 |
| **Complexity** | High |
| **Anchor Version** | 0.29.0 |

### Purpose

Implements decentralized governance for co-owned assets, enabling token holders to create proposals, vote, and execute decisions.

### Key Features

1. **Proposal Creation**
   - Create governance proposals
   - Set voting period
   - Define quorum requirements

2. **Voting with Snapshot**
   - Cast votes with token-weighted power
   - Snapshot at proposal creation
   - Immutable vote recording

3. **Quorum Checking**
   - Calculate quorum threshold
   - Verify quorum met
   - Determine approval

4. **Proposal Execution**
   - Execute approved proposals
   - Track execution timestamp
   - Emit events

### Account Structures

#### Proposal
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

**Size**: 8 + 32 + 1 + 204 + 1004 + 32 + 8 + 8 + 1 + 8 + 8 + 8 + 8 + 260 + 9 + 8 + 1 = 1,608 bytes

**PDA Seeds**: `["proposal", asset.key(), proposal_id.as_bytes()]`

#### Vote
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

**Size**: 8 + 32 + 32 + 1 + 8 + 8 + 1 = 90 bytes

**PDA Seeds**: `["vote", proposal.key(), voter.key()]`

### Instructions

| Instruction | Accounts | Parameters | Complexity |
|-------------|----------|------------|------------|
| `create_proposal` | 6 | 7 | High |
| `cast_vote` | 5 | 1 | Medium |
| `tally_votes` | 1 | 0 | Low |
| `execute_proposal` | 3 | 0 | Medium |

### Dependencies

- `anchor-lang = "0.29.0"`
- `anchor-spl = "0.29.0"`

### Security Considerations

1. **Snapshot Voting**: Voting power snapshotted at proposal creation
2. **One Vote Per User**: PDA ensures single vote per user per proposal
3. **Time Validation**: Voting only during active period
4. **Quorum Enforcement**: Execution requires quorum
5. **Status Checks**: Proposals can only execute if passed

### Requirements Mapping

- **6.1**: Proposal creation with format validation
- **6.3**: Voting power calculation based on token holdings
- **6.4**: Vote recording on-chain with timestamp
- **6.5**: Vote tallying and quorum verification
- **6.6**: Quorum and approval determination
- **6.8**: Proposal execution with multisig support
- **6.9**: Snapshot voting power at proposal creation time

---

## 4. MultiSig Program

### Basic Information

| Property | Value |
|----------|-------|
| **Name** | MultiSig |
| **Location** | `programs/multisig/` |
| **Program ID (Devnet)** | [TBD] |
| **Program ID (Mainnet)** | [TBD] |
| **Lines of Code** | ~600 |
| **Complexity** | Medium |
| **Anchor Version** | 0.29.0 |

### Purpose

Implements multi-signature wallet functionality for administrative operations, requiring threshold approvals before execution.

### Key Features

1. **Transaction Submission**
   - Submit transactions for approval
   - Auto-confirm by proposer

2. **Confirmation Management**
   - Confirm transactions
   - Revoke confirmations

3. **Threshold Execution**
   - Execute when threshold met
   - Prevent replay attacks

4. **Owner Management**
   - Add/remove owners
   - Change threshold

### Account Structures

#### MultiSigAccount
```rust
pub struct MultiSigAccount {
    pub owners: Vec<Pubkey>,        // List of owner public keys
    pub threshold: u64,             // Number of confirmations required
    pub transaction_count: u64,     // Sequential counter for transaction IDs
    pub bump: u8,                   // PDA bump seed
}
```

**Size**: 8 + 4 + (32 * 10) + 8 + 8 + 1 = 349 bytes (max 10 owners)

**PDA Seeds**: `["multisig", creator.key()]`

#### Transaction
```rust
pub struct Transaction {
    pub multisig: Pubkey,                       // The multisig account this belongs to
    pub transaction_id: u64,                    // Unique sequential ID
    pub program_id: Pubkey,                     // Target program to execute
    pub accounts: Vec<TransactionAccount>,      // Account metadata for the transaction
    pub data: Vec<u8>,                          // Instruction data to pass to the target program
    pub confirmations: Vec<bool>,               // Boolean array tracking which owners have confirmed
    pub executed: bool,                         // Whether the transaction has been executed
    pub bump: u8,                               // PDA bump seed
}
```

**Size**: Variable (depends on accounts and data)

**PDA Seeds**: `["transaction", multisig.key(), transaction_id.to_le_bytes()]`

### Instructions

| Instruction | Accounts | Parameters | Complexity |
|-------------|----------|------------|------------|
| `initialize` | 3 | 2 | Low |
| `submit_transaction` | 4 | 3 | Medium |
| `confirm_transaction` | 3 | 0 | Low |
| `revoke_confirmation` | 3 | 0 | Low |
| `execute_transaction` | 3+ | 0 | High |
| `add_owner` | 1 | 1 | Low |
| `remove_owner` | 1 | 1 | Low |
| `change_threshold` | 1 | 1 | Low |

### Dependencies

- `anchor-lang = "0.29.0"`

### Security Considerations

1. **Threshold Enforcement**: Execution requires threshold confirmations
2. **Replay Prevention**: Transactions marked as executed
3. **Owner Management**: Only via multisig execution
4. **Validation**: Threshold and owner count validated
5. **Authorization**: Only owners can confirm/revoke

### Requirements Mapping

- **2.6**: Smart contracts include multisig wallet controls
- **6.8**: Proposal execution uses multisig wallet
- **12.2**: Multisig wallet approval (minimum 3 of 5 signatures) for upgrades

---

## Program Dependencies

### Dependency Graph

```
OwnershipToken
├── anchor-lang (0.29.0)
├── anchor-spl (0.29.0)
└── spl-token (4.0)

Escrow
├── anchor-lang (0.29.0)
├── anchor-spl (0.29.0)
├── spl-token (4.0)
└── OwnershipToken (CPI)

Governance
├── anchor-lang (0.29.0)
├── anchor-spl (0.29.0)
└── OwnershipToken (CPI)

MultiSig
└── anchor-lang (0.29.0)
```

### External Dependencies

| Dependency | Version | Purpose |
|------------|---------|---------|
| `anchor-lang` | 0.29.0 | Anchor framework core |
| `anchor-spl` | 0.29.0 | SPL token integration |
| `spl-token` | 4.0 | SPL Token program |
| `solana-program` | 1.17 | Solana program SDK |

---

## Cross-Program Interactions

### 1. Escrow → OwnershipToken

**Interaction**: Token transfers during order fulfillment

**Flow**:
1. Escrow locks tokens in PDA account
2. Buyer pays for tokens
3. Escrow transfers tokens to buyer via CPI
4. OwnershipToken updates ownership records

**Security**: Escrow PDA signs token transfers

### 2. Governance → OwnershipToken

**Interaction**: Voting power calculation

**Flow**:
1. Governance queries token balance
2. OwnershipToken returns voting power
3. Governance records vote with power

**Security**: Read-only access, no state changes

### 3. MultiSig → All Programs

**Interaction**: Administrative operations

**Flow**:
1. MultiSig receives transaction proposal
2. Owners confirm transaction
3. MultiSig executes via CPI when threshold met
4. Target program performs operation

**Security**: MultiSig PDA signs administrative calls

### 4. Backend → All Programs

**Interaction**: Off-chain monitoring and coordination

**Flow**:
1. Programs emit events
2. Backend listens via RPC/WebSocket
3. Backend updates database
4. Backend triggers off-chain actions

**Security**: Backend cannot modify on-chain state directly

---

## Program Sizes

| Program | Compiled Size | Account Rent | Upgrade Authority |
|---------|---------------|--------------|-------------------|
| OwnershipToken | ~150 KB | ~1.05 SOL | [TBD] |
| Escrow | ~80 KB | ~0.56 SOL | [TBD] |
| Governance | ~120 KB | ~0.84 SOL | [TBD] |
| MultiSig | ~70 KB | ~0.49 SOL | [TBD] |
| **Total** | **~420 KB** | **~2.94 SOL** | |

*Note: Sizes are estimates and may vary*

---

## Deployment Information

### Devnet

| Program | Program ID | Deployed | Verified |
|---------|------------|----------|----------|
| OwnershipToken | [TBD] | ❌ | ❌ |
| Escrow | [TBD] | ❌ | ❌ |
| Governance | [TBD] | ❌ | ❌ |
| MultiSig | [TBD] | ❌ | ❌ |

### Mainnet

| Program | Program ID | Deployed | Verified | Audited |
|---------|------------|----------|----------|---------|
| OwnershipToken | [TBD] | ❌ | ❌ | ❌ |
| Escrow | [TBD] | ❌ | ❌ | ❌ |
| Governance | [TBD] | ❌ | ❌ | ❌ |
| MultiSig | [TBD] | ❌ | ❌ | ❌ |

---

## Testing Status

| Program | Unit Tests | Integration Tests | Property Tests | Fuzzing |
|---------|------------|-------------------|----------------|---------|
| OwnershipToken | ✅ 95% | ✅ Complete | ⚠️ Pending | ⚠️ Pending |
| Escrow | ✅ 92% | ✅ Complete | ⚠️ Pending | ⚠️ Pending |
| Governance | ✅ 94% | ✅ Complete | ⚠️ Pending | ⚠️ Pending |
| MultiSig | ✅ 96% | ✅ Complete | ⚠️ Pending | ⚠️ Pending |

---

## Documentation Status

| Program | README | Architecture | Security | API Docs |
|---------|--------|--------------|----------|----------|
| OwnershipToken | ✅ | ✅ | ✅ | ✅ |
| Escrow | ✅ | ✅ | ✅ | ✅ |
| Governance | ✅ | ✅ | ✅ | ✅ |
| MultiSig | ✅ | ✅ | ✅ | ✅ |

---

## Upgrade Strategy

### Upgrade Authority

All programs will use a MultiSig wallet as upgrade authority with:
- **Threshold**: 3 of 5 signatures
- **Timelock**: 48 hours
- **Owners**: [TBD]

### Upgrade Process

1. **Proposal**: Submit upgrade proposal to MultiSig
2. **Review**: Team reviews changes
3. **Approval**: 3 of 5 owners approve
4. **Timelock**: Wait 48 hours
5. **Execution**: Deploy upgrade
6. **Verification**: Verify upgrade successful
7. **Monitoring**: Monitor for issues

### Emergency Upgrades

For critical security issues:
- Timelock can be bypassed with 5 of 5 signatures
- Circuit breaker can pause programs immediately
- Emergency response plan activated

---

**Document Version**: 1.0  
**Last Updated**: 2024  
**Next Review**: After devnet deployment  
**Owner**: Development Team
