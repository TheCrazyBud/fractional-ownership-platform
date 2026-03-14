# OwnershipToken Program

## Overview

The OwnershipToken program is a Solana program built with Anchor that manages fractional ownership of assets through SPL tokens. It implements ownership representation, transfer restrictions, voting power calculation, and revenue distribution for the Universal Co-Ownership Marketplace Platform.

## Features

### 1. Asset Initialization
- Create new assets with unique IDs
- Define total ownership fractions
- Set holding period requirements
- Configure accredited investor restrictions
- Mint SPL tokens representing ownership

### 2. Token Minting
- Mint ownership tokens to initial owners
- Track minted vs total fractions
- Record ownership with acquisition timestamps
- Emit events for indexing

### 3. Transfer with Restrictions
- Enforce holding period before transfers
- Verify accredited investor status when required
- Update ownership records automatically
- Prevent transfers during asset pause

### 4. Voting Power Calculation
- Calculate proportional voting power (basis points)
- Snapshot-based voting power
- Immutable voting records

### 5. Revenue Distribution
- Proportional revenue distribution to token holders
- Verify distribution amounts match ownership
- Transfer revenue tokens via CPI
- Emit distribution events

### 6. Compliance Management
- Initialize compliance records for users
- Track KYC verification status
- Record accredited investor status
- Set expiration dates for compliance records

### 7. Emergency Controls
- Pause/unpause asset operations
- Circuit breaker functionality
- Authority-controlled emergency stops

## Account Structure

### Asset
- `authority`: Pubkey - Asset manager
- `asset_id`: String - Unique identifier (max 64 chars)
- `total_fractions`: u64 - Total ownership fractions
- `minted_fractions`: u64 - Currently minted fractions
- `asset_uri`: String - Metadata URI (max 200 chars)
- `mint`: Pubkey - SPL Token mint address
- `holding_period_days`: u64 - Days before transfer allowed
- `requires_accredited`: bool - Accredited investor requirement
- `created_at`: i64 - Creation timestamp
- `paused`: bool - Emergency pause state
- `bump`: u8 - PDA bump seed

### OwnershipRecord
- `asset`: Pubkey - Associated asset
- `owner`: Pubkey - Token holder
- `amount`: u64 - Number of tokens owned
- `acquired_at`: i64 - Acquisition timestamp
- `bump`: u8 - PDA bump seed

### ComplianceRecord
- `user`: Pubkey - User account
- `is_accredited`: bool - Accredited investor status
- `kyc_verified`: bool - KYC verification status
- `created_at`: i64 - Creation timestamp
- `expires_at`: i64 - Expiration timestamp
- `bump`: u8 - PDA bump seed

## Instructions

### initialize_asset
Initialize a new asset with ownership token representation.

**Parameters:**
- `asset_id`: String - Unique asset identifier
- `total_fractions`: u64 - Total ownership fractions
- `asset_uri`: String - Metadata URI
- `holding_period_days`: u64 - Holding period requirement
- `requires_accredited`: bool - Accredited investor requirement

**Requirements:** 2.1, 2.2

### mint_tokens
Mint ownership tokens to a recipient.

**Parameters:**
- `amount`: u64 - Number of tokens to mint

**Requirements:** 2.2, 2.4

### transfer_with_restrictions
Transfer tokens with compliance checks.

**Parameters:**
- `amount`: u64 - Number of tokens to transfer

**Checks:**
- Holding period met
- Accredited investor status (if required)
- Asset not paused

**Requirements:** 2.5, 2.7

### get_voting_power
Calculate voting power for a token holder.

**Returns:** u64 - Voting power in basis points (10000 = 100%)

**Requirements:** 2.3, 6.3

### distribute_revenue
Distribute revenue proportionally to token holders.

**Parameters:**
- `total_revenue`: u64 - Total revenue to distribute
- `recipient_amount`: u64 - Amount for this recipient

**Requirements:** 8.2, 8.3, 8.4

### initialize_compliance
Initialize compliance record for a user.

**Parameters:**
- `is_accredited`: bool - Accredited investor status
- `kyc_verified`: bool - KYC verification status
- `expires_at`: i64 - Expiration timestamp

**Requirements:** 4.2, 4.7

### pause_asset / unpause_asset
Emergency circuit breaker controls.

**Requirements:** 12.5

## Events

- `AssetInitialized` - Asset created
- `TokensMinted` - Tokens minted to recipient
- `TokensTransferred` - Tokens transferred between owners
- `RevenueDistributed` - Revenue distributed to owner
- `AssetPaused` / `AssetUnpaused` - Emergency pause state changed

## Error Codes

- `InvalidFractionCount` - Fraction count must be > 0
- `AssetIdTooLong` - Asset ID exceeds 64 characters
- `AssetUriTooLong` - Asset URI exceeds 200 characters
- `AssetPaused` - Operation blocked due to pause
- `ExceedsTotalFractions` - Minting would exceed total
- `HoldingPeriodNotMet` - Transfer before holding period
- `AccreditedInvestorRequired` - Recipient not accredited
- `InsufficientBalance` - Not enough tokens to transfer
- `InvalidOwner` - Owner mismatch
- `MathOverflow` - Arithmetic overflow
- `InvalidDistributionAmount` - Distribution amount incorrect
- `AlreadyPaused` / `NotPaused` - Invalid pause state

## Testing

Run tests with:
```bash
cargo test --manifest-path programs/ownership-token/Cargo.toml
```

Current tests validate:
- Parameter validation logic
- Minting constraints
- Holding period calculations
- Voting power calculations
- Revenue distribution calculations

## Security Considerations

1. **PDA Seeds**: All accounts use deterministic PDA derivation
2. **Authority Checks**: All privileged operations verify authority
3. **Math Safety**: All arithmetic uses checked operations
4. **Reentrancy**: CPI calls follow checks-effects-interactions pattern
5. **Circuit Breaker**: Emergency pause functionality for critical issues

## Future Enhancements

- Property-based tests (Task 3.2, 3.3)
- Anchor integration tests with Solana runtime
- Formal verification of critical functions
- Gas optimization
- Upgrade mechanism with timelock

## Requirements Mapping

This program implements the following requirements from the design document:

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

## License

See workspace root LICENSE file.
