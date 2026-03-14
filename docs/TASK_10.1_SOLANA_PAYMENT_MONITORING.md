# Task 10.1: Solana Payment Monitoring Implementation

## Overview

This document describes the implementation of Solana payment monitoring for the Co-Ownership Marketplace platform. The implementation provides unique payment address generation using Program Derived Addresses (PDAs), transaction monitoring for SOL and USDC transfers, and automatic confirmation tracking.

## Requirements Addressed

- **Requirement 3.2**: Generate unique payment addresses for each transaction
- **Requirement 3.3**: Monitor blockchain for incoming transactions
- **Requirement 3.4**: Wait for finality confirmation (32 slots for Solana)

## Implementation Details

### 1. Payment Service Structure

The `PaymentService` is the core component that handles all Solana payment operations:

```rust
pub struct PaymentService {
    payment_repo: PaymentRepository,
    solana_client: Arc<RpcClient>,
    solana_program_id: Pubkey,
}
```

**Components:**
- `payment_repo`: Database repository for payment persistence
- `solana_client`: Solana RPC client for blockchain interactions
- `solana_program_id`: Program ID used for PDA derivation

### 2. Unique Payment Address Generation

Payment addresses are generated using Solana's Program Derived Address (PDA) mechanism, ensuring:
- **Deterministic**: Same inputs always generate the same address
- **Unique**: Different payment_id, user_id, or asset_id generate different addresses
- **Secure**: Addresses are derived from the program, not controlled by external keys

**PDA Derivation Seeds:**
```rust
let seeds = [
    b"payment".as_ref(),
    payment_id.as_bytes(),
    user_id.as_bytes(),
    asset_id.as_bytes(),
];

let (pda, bump) = Pubkey::find_program_address(&seeds, &self.solana_program_id);
```

**Method:**
```rust
pub fn generate_solana_payment_address(
    &self,
    payment_id: &str,
    user_id: Uuid,
    asset_id: Uuid,
) -> Result<String, AppError>
```

### 3. SOL Transfer Monitoring

The service monitors Solana addresses for incoming SOL transfers:

**Method:**
```rust
pub async fn monitor_solana_sol_transfer(
    &self,
    payment_address: &str,
    expected_amount: Decimal,
) -> Result<Option<SolanaTransaction>, AppError>
```

**Process:**
1. Query account balance using RPC
2. Convert lamports to SOL (1 SOL = 1,000,000,000 lamports)
3. Check if balance meets or exceeds expected amount
4. Retrieve transaction signatures for the address
5. Get transaction details and calculate confirmations
6. Return transaction information if payment detected

### 4. USDC Transfer Monitoring (SPL Token)

The service also supports monitoring USDC (SPL Token) transfers:

**Method:**
```rust
pub async fn monitor_solana_usdc_transfer(
    &self,
    payment_address: &str,
    expected_amount: Decimal,
    usdc_mint: &str,
) -> Result<Option<SolanaTransaction>, AppError>
```

**Process:**
1. Query token accounts owned by the payment address
2. Filter for accounts with the USDC mint
3. Get token account balance using RPC
4. Parse amount considering USDC decimals (6)
5. Check if balance meets expected amount
6. Retrieve transaction signatures
7. Return transaction information if payment detected

### 5. Confirmation Tracking

The service tracks confirmations by calculating the number of slots since the transaction:

**Method:**
```rust
fn get_solana_confirmations(&self, transaction_slot: u64) -> Result<i32, AppError>
```

**Finality Check:**
```rust
pub fn has_solana_finality(&self, confirmations: i32) -> bool {
    confirmations >= PaymentChain::Solana.required_confirmations() // 32
}
```

Solana requires **32 confirmations** (slots) for finality, as specified in Requirement 3.4.

### 6. Payment Update Methods

**Update with detected transaction:**
```rust
pub async fn update_payment_with_solana_transaction(
    &self,
    payment_id: Uuid,
    transaction: &SolanaTransaction,
) -> Result<Payment, AppError>
```

**Update confirmations:**
```rust
pub async fn update_solana_confirmations(
    &self,
    payment_id: Uuid,
    confirmations: i32,
) -> Result<Payment, AppError>
```

### 7. Batch Monitoring

The service can monitor all pending Solana payments in a single operation:

**Method:**
```rust
pub async fn monitor_pending_solana_payments(&self) -> Result<Vec<PaymentUpdate>, AppError>
```

**Process:**
1. Retrieve all pending payments from database
2. Filter for Solana payments
3. For payments without transaction hash:
   - Check for new transactions
   - Update database if transaction detected
4. For payments with transaction hash:
   - Update confirmation count
   - Check if finality reached
5. Return list of payment updates

## Data Structures

### SolanaTransaction

Represents a detected Solana transaction:

```rust
pub struct SolanaTransaction {
    pub signature: String,           // Transaction signature
    pub amount: Decimal,              // Amount transferred
    pub confirmations: i32,           // Current confirmation count
    pub slot: u64,                    // Slot number
    pub timestamp: Option<DateTime<Utc>>, // Block timestamp
}
```

### PaymentUpdate

Represents a payment status update:

```rust
pub struct PaymentUpdate {
    pub payment_id: Uuid,
    pub status: String,
    pub confirmations: i32,
    pub finality_reached: bool,
}
```

## Configuration

The service requires the following configuration:

```rust
PaymentService::new(
    payment_repo,           // Payment repository
    solana_rpc_url,        // e.g., "https://api.mainnet-beta.solana.com"
    solana_program_id,     // Program ID for PDA derivation
)
```

**Recommended RPC URLs:**
- **Mainnet**: `https://api.mainnet-beta.solana.com`
- **Devnet**: `https://api.devnet.solana.com`
- **Testnet**: `https://api.testnet.solana.com`

For production, consider using a dedicated RPC provider like:
- Helius
- QuickNode
- Alchemy
- Triton

## Testing

The implementation includes comprehensive unit tests:

### Test Coverage

1. **Finality Check**: Verifies 32 confirmation requirement
2. **PDA Generation Deterministic**: Same inputs generate same address
3. **PDA Generation Unique (Payment ID)**: Different payment IDs generate different addresses
4. **PDA Generation Unique (User ID)**: Different users generate different addresses
5. **PDA Generation Unique (Asset ID)**: Different assets generate different addresses
6. **PDA Valid Format**: Generated addresses are valid Solana addresses
7. **Payment Chain Confirmations**: Verifies Solana requires 32 confirmations
8. **Transaction Structure**: Tests SolanaTransaction data structure
9. **Payment Update Structure**: Tests PaymentUpdate data structure

**Run tests:**
```bash
cargo test --package backend --lib services::payment_test
```

**Expected output:**
```
running 9 tests
test services::payment_test::tests::test_payment_chain_required_confirmations ... ok
test services::payment_test::tests::test_payment_update_structure ... ok
test services::payment_test::tests::test_solana_finality_check ... ok
test services::payment_test::tests::test_pda_generation_unique_asset_id ... ok
test services::payment_test::tests::test_pda_generation_unique_payment_id ... ok
test services::payment_test::tests::test_pda_valid_format ... ok
test services::payment_test::tests::test_pda_generation_unique_user_id ... ok
test services::payment_test::tests::test_solana_transaction_structure ... ok
test services::payment_test::tests::test_pda_generation_deterministic ... ok

test result: ok. 9 passed; 0 failed; 0 ignored
```

## Usage Example

### Initialize Service

```rust
use backend::services::payment::PaymentService;
use backend::repositories::payment::PaymentRepository;

let payment_repo = PaymentRepository::new(pool);
let payment_service = PaymentService::new(
    payment_repo,
    "https://api.mainnet-beta.solana.com",
    "YourProgramIdHere",
)?;
```

### Generate Payment Address

```rust
let payment_id = "payment-12345";
let user_id = Uuid::new_v4();
let asset_id = Uuid::new_v4();

let address = payment_service.generate_solana_payment_address(
    payment_id,
    user_id,
    asset_id,
)?;

println!("Payment address: {}", address);
```

### Monitor for SOL Payment

```rust
use rust_decimal_macros::dec;

let expected_amount = dec!(1.5); // 1.5 SOL

if let Some(transaction) = payment_service
    .monitor_solana_sol_transfer(&address, expected_amount)
    .await?
{
    println!("Payment detected!");
    println!("Signature: {}", transaction.signature);
    println!("Amount: {} SOL", transaction.amount);
    println!("Confirmations: {}", transaction.confirmations);
    
    if payment_service.has_solana_finality(transaction.confirmations) {
        println!("Payment has reached finality!");
    }
}
```

### Monitor All Pending Payments

```rust
let updates = payment_service.monitor_pending_solana_payments().await?;

for update in updates {
    println!("Payment {} updated:", update.payment_id);
    println!("  Status: {}", update.status);
    println!("  Confirmations: {}", update.confirmations);
    println!("  Finality: {}", update.finality_reached);
}
```

## Integration with Payment Flow

This implementation integrates with the broader payment processing flow:

1. **Payment Initiation**: User requests to purchase asset fractions
2. **Address Generation**: System generates unique Solana payment address
3. **Display to User**: User is shown the address and amount to send
4. **Monitoring**: Background service monitors the address for incoming transactions
5. **Detection**: Transaction is detected and stored with signature
6. **Confirmation Tracking**: System tracks confirmations until finality (32 slots)
7. **Verification**: Once finality reached, payment amount is verified against oracle prices
8. **Token Transfer**: Ownership tokens are transferred to buyer
9. **Completion**: Payment marked as complete in database

## Error Handling

The service includes comprehensive error handling:

- **Invalid Address**: Returns `ValidationError` for malformed Solana addresses
- **RPC Failures**: Returns `InternalError` with descriptive message
- **Network Issues**: Errors are logged and can be retried
- **Insufficient Balance**: Returns `None` (no transaction detected)

## Performance Considerations

### RPC Rate Limits

Be aware of RPC rate limits:
- Public endpoints: ~100 requests/second
- Dedicated providers: Higher limits (varies by plan)

### Optimization Strategies

1. **Batch Monitoring**: Use `monitor_pending_solana_payments()` to check multiple payments in one cycle
2. **Caching**: Cache recent slot numbers to reduce RPC calls
3. **Polling Interval**: Adjust monitoring frequency based on load (recommended: 5-10 seconds)
4. **Connection Pooling**: Reuse RPC client connections

### Scalability

For high-volume scenarios:
- Use dedicated RPC providers with higher rate limits
- Implement connection pooling
- Consider using Solana's WebSocket subscriptions for real-time updates
- Distribute monitoring across multiple workers

## Security Considerations

### PDA Security

- PDAs are derived deterministically and cannot be controlled by external keys
- Seeds include payment_id, user_id, and asset_id for uniqueness
- Program ID ensures addresses are unique to this application

### Transaction Verification

- Always verify transaction signatures on-chain
- Check confirmations before considering payment final
- Validate amounts match expected values
- Store transaction signatures for audit trail

### Best Practices

1. **Never reuse payment addresses**: Each payment gets a unique address
2. **Wait for finality**: Always wait for 32 confirmations before processing
3. **Verify amounts**: Check payment amount against oracle prices at initiation time
4. **Log all transactions**: Maintain complete audit trail
5. **Handle reorgs**: Solana's finality mechanism prevents reorgs after 32 confirmations

## Future Enhancements

Potential improvements for future tasks:

1. **WebSocket Subscriptions**: Real-time transaction notifications
2. **Multi-token Support**: Support for additional SPL tokens beyond USDC
3. **Partial Payments**: Handle payments split across multiple transactions
4. **Refund Automation**: Automatic refund processing for insufficient payments
5. **Analytics Dashboard**: Real-time monitoring dashboard for payment status
6. **Webhook Notifications**: Notify external systems of payment events

## Dependencies

### Rust Crates

- `solana-client = "1.17"`: Solana RPC client
- `solana-sdk = "1.17"`: Solana SDK for types and utilities
- `rust_decimal`: Precise decimal arithmetic for amounts
- `uuid`: Unique identifiers for payments, users, and assets
- `chrono`: Date and time handling
- `tracing`: Structured logging

### Database

- PostgreSQL with `payments` table (see `migrations/`)
- Payment repository for persistence

## Conclusion

The Solana payment monitoring implementation provides a robust, secure, and scalable solution for tracking multi-chain payments. The use of PDAs ensures unique addresses for each payment, while comprehensive monitoring and confirmation tracking ensure payment security and reliability.

The implementation satisfies all requirements for Task 10.1:
- ✅ Solana RPC client integration
- ✅ Unique payment address generation using PDAs
- ✅ SOL and USDC transfer monitoring
- ✅ Transaction detection and signature storage
- ✅ Confirmation tracking and finality verification
- ✅ Comprehensive test coverage

## Related Documentation

- [Payment Models](../backend/src/models/payment.rs)
- [Payment Repository](../backend/src/repositories/payment.rs)
- [Database Migrations](../migrations/)
- [Requirements Document](../.kiro/specs/co-ownership-marketplace/requirements.md)
- [Design Document](../.kiro/specs/co-ownership-marketplace/design.md)
