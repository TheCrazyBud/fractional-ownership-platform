# MultiSig Program

A Solana program implementing multi-signature wallet functionality for the Universal Co-Ownership Marketplace Platform. This program enables multiple parties to jointly control administrative operations, requiring a threshold number of approvals before executing transactions.

## Overview

The MultiSig program provides secure multi-party control over critical operations in the co-ownership marketplace. It implements a threshold signature scheme where M-of-N owners must approve a transaction before it can be executed.

## Features

- **Flexible Threshold**: Configure any M-of-N signature requirement (e.g., 2-of-3, 3-of-5)
- **Transaction Queue**: Submit transactions for approval before execution
- **Confirmation Management**: Owners can confirm or revoke their approvals
- **Owner Management**: Add/remove owners and change threshold (via multisig execution)
- **Secure Execution**: Transactions execute only after reaching the threshold

## Architecture

### State Accounts

#### MultiSigAccount
Stores the configuration and state of a multisig wallet:
- `owners`: List of public keys authorized to approve transactions
- `threshold`: Number of confirmations required to execute
- `transaction_count`: Sequential counter for transaction IDs
- `bump`: PDA bump seed

#### Transaction
Represents a pending transaction awaiting approval:
- `multisig`: The multisig account this belongs to
- `transaction_id`: Unique sequential ID
- `program_id`: Target program to execute
- `accounts`: Account metadata for the transaction
- `data`: Instruction data to pass to the target program
- `confirmations`: Boolean array tracking which owners have confirmed
- `executed`: Whether the transaction has been executed
- `bump`: PDA bump seed

### Instructions

#### 1. Initialize
Creates a new multisig wallet.

**Parameters:**
- `owners`: Vec<Pubkey> - List of owner public keys
- `threshold`: u64 - Number of confirmations required

**Accounts:**
- `multisig`: The multisig account to initialize (PDA)
- `payer`: The account paying for initialization
- `system_program`: System program

**Validation:**
- At least one owner required
- Threshold must be > 0 and <= owner count
- Maximum 10 owners
- No duplicate owners

**Example:**
```rust
let owners = vec![owner1.pubkey(), owner2.pubkey(), owner3.pubkey()];
let threshold = 2;

multisig::initialize(ctx, owners, threshold)?;
```

#### 2. Submit Transaction
Submits a new transaction for approval. The proposer automatically confirms.

**Parameters:**
- `program_id`: Pubkey - Target program to call
- `accounts`: Vec<TransactionAccount> - Accounts for the transaction
- `data`: Vec<u8> - Instruction data

**Accounts:**
- `multisig`: The multisig account
- `transaction`: The transaction account to create (PDA)
- `proposer`: The owner submitting the transaction (signer)
- `system_program`: System program

**Validation:**
- Proposer must be an owner

**Example:**
```rust
let tx_accounts = vec![
    TransactionAccount {
        pubkey: target_account,
        is_signer: true,
        is_writable: true,
    }
];

multisig::submit_transaction(
    ctx,
    target_program_id,
    tx_accounts,
    instruction_data
)?;
```

#### 3. Confirm Transaction
Confirms a pending transaction.

**Parameters:** None (uses context)

**Accounts:**
- `multisig`: The multisig account
- `transaction`: The transaction to confirm
- `owner`: The owner confirming (signer)

**Validation:**
- Signer must be an owner
- Transaction not already executed
- Owner hasn't already confirmed

**Example:**
```rust
multisig::confirm_transaction(ctx)?;
```

#### 4. Revoke Confirmation
Revokes a previous confirmation.

**Parameters:** None (uses context)

**Accounts:**
- `multisig`: The multisig account
- `transaction`: The transaction to revoke confirmation for
- `owner`: The owner revoking (signer)

**Validation:**
- Signer must be an owner
- Transaction not already executed
- Owner has previously confirmed

**Example:**
```rust
multisig::revoke_confirmation(ctx)?;
```

#### 5. Execute Transaction
Executes a transaction that has reached the threshold.

**Parameters:** None (uses context)

**Accounts:**
- `multisig`: The multisig account
- `transaction`: The transaction to execute
- `executor`: The account executing (can be anyone)
- `remaining_accounts`: Accounts required by the target instruction

**Validation:**
- Transaction not already executed
- Confirmation count >= threshold

**Execution:**
- Builds instruction from transaction data
- Invokes target program via CPI with multisig PDA as signer
- Marks transaction as executed

**Example:**
```rust
multisig::execute_transaction(ctx)?;
```

#### 6. Add Owner
Adds a new owner to the multisig. Must be called via multisig execution.

**Parameters:**
- `new_owner`: Pubkey - The owner to add

**Accounts:**
- `multisig`: The multisig account

**Validation:**
- Maximum 10 owners not exceeded
- Owner doesn't already exist

**Example:**
```rust
// This must be submitted as a transaction to the multisig
multisig::add_owner(ctx, new_owner_pubkey)?;
```

#### 7. Remove Owner
Removes an owner from the multisig. Must be called via multisig execution.

**Parameters:**
- `owner_to_remove`: Pubkey - The owner to remove

**Accounts:**
- `multisig`: The multisig account

**Validation:**
- Owner exists
- Threshold still valid after removal

**Example:**
```rust
// This must be submitted as a transaction to the multisig
multisig::remove_owner(ctx, owner_to_remove)?;
```

#### 8. Change Threshold
Changes the confirmation threshold. Must be called via multisig execution.

**Parameters:**
- `new_threshold`: u64 - The new threshold value

**Accounts:**
- `multisig`: The multisig account

**Validation:**
- New threshold > 0 and <= owner count

**Example:**
```rust
// This must be submitted as a transaction to the multisig
multisig::change_threshold(ctx, 3)?;
```

## Usage Patterns

### Basic Workflow

1. **Initialize Multisig**
   ```rust
   let owners = vec![owner1, owner2, owner3];
   initialize(owners, 2);
   ```

2. **Submit Transaction**
   ```rust
   // Owner 1 submits (auto-confirms)
   submit_transaction(program_id, accounts, data);
   ```

3. **Confirm Transaction**
   ```rust
   // Owner 2 confirms (reaches threshold of 2)
   confirm_transaction();
   ```

4. **Execute Transaction**
   ```rust
   // Anyone can execute once threshold is reached
   execute_transaction();
   ```

### Owner Management

To modify the multisig configuration (add/remove owners, change threshold), you must:

1. Submit a transaction calling the management instruction
2. Get threshold confirmations
3. Execute the transaction

Example:
```rust
// Step 1: Submit add_owner transaction
let add_owner_ix = build_add_owner_instruction(new_owner);
submit_transaction(multisig_program_id, add_owner_accounts, add_owner_data);

// Step 2: Get confirmations
confirm_transaction(); // Owner 2
confirm_transaction(); // Owner 3

// Step 3: Execute
execute_transaction(); // New owner is now added
```

## Security Considerations

### Access Control
- Only owners can submit, confirm, or revoke transactions
- Only the multisig PDA can call owner management functions
- Threshold enforcement prevents unauthorized execution

### State Validation
- Duplicate owners prevented during initialization
- Invalid thresholds rejected
- Double-execution prevented
- Confirmation state validated

### PDA Security
- Multisig PDA derived from creator's pubkey
- Transaction PDAs derived from multisig + transaction ID
- Bump seeds stored for secure signing

## Requirements Validation

This program validates the following requirements:

- **Requirement 2.6**: Smart contracts include multisig wallet controls for administrative functions
- **Requirement 6.8**: Proposal execution uses multisig wallet for implementation
- **Requirement 12.2**: Multisig wallet approval (minimum 3 of 5 signatures) for contract upgrades

## Properties

**Property 9: Administrative Function Access Control**
*For any* administrative function call on the ownership contract, the call SHALL succeed only if it has the required number of multisig approvals.

This property is enforced by:
1. The `execute_transaction` instruction checking `can_execute(threshold)`
2. The `can_execute` method verifying `confirmation_count() >= threshold`
3. The transaction being marked as executed to prevent replay

## Testing

Run the test suite:
```bash
anchor test
```

Or with cargo:
```bash
cargo test-bpf -p multisig
```

## Integration

### With Ownership Token Program
```rust
// Submit a transaction to mint tokens
let mint_ix = build_mint_instruction(amount, recipient);
submit_transaction(ownership_token_program_id, mint_accounts, mint_data);
```

### With Governance Program
```rust
// Submit a transaction to execute a proposal
let execute_ix = build_execute_proposal_instruction(proposal_id);
submit_transaction(governance_program_id, execute_accounts, execute_data);
```

## Error Codes

- `InvalidThreshold`: Threshold must be > 0 and <= number of owners
- `NotAnOwner`: Signer is not an owner of this multisig
- `AlreadyConfirmed`: Transaction already confirmed by this owner
- `NotConfirmed`: Transaction not confirmed by this owner
- `AlreadyExecuted`: Transaction already executed
- `InsufficientConfirmations`: Not enough confirmations to execute
- `DuplicateOwner`: Duplicate owner addresses not allowed
- `TooManyOwners`: Maximum number of owners (10) exceeded

## Future Enhancements

- Time-based execution delays (timelock)
- Transaction expiration
- Emergency pause functionality
- Event emission for off-chain indexing
- Batch transaction execution
- Weighted voting (different owners have different voting power)

## License

See workspace license.
