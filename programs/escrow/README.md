# Escrow Program for Secondary Market

This Solana program implements an escrow mechanism for the secondary market trading of ownership tokens. It enables co-owners to safely buy and sell their fractional ownership stakes.

## Overview

The escrow program provides a trustless way for users to trade ownership tokens by:
1. Locking seller's tokens in an escrow account (PDA)
2. Accepting payment from buyers
3. Distributing proceeds to sellers (minus platform fees)
4. Transferring tokens from escrow to buyers

## Requirements Implemented

- **Requirement 5.1**: Create sell orders in the secondary market
- **Requirement 5.2**: Lock ownership tokens in escrow smart contract
- **Requirement 5.4**: Verify buyer payment
- **Requirement 5.5**: Transfer ownership tokens from escrow to buyer
- **Requirement 5.6**: Release payment to seller minus transaction fee, and cancel orders

## Architecture

### State Structures

#### SellOrder
Represents a sell order in the secondary market.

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

**PDA Derivation**: `["sell_order", seller_pubkey, order_id]`

### Instructions

#### 1. create_sell_order

Creates a new sell order and locks tokens in escrow.

**Parameters:**
- `order_id: u64` - Unique identifier for the order
- `amount: u64` - Number of tokens to sell
- `price_per_token: u64` - Price per token in smallest unit

**Accounts:**
- `sell_order` - PDA account to store order data (init)
- `asset` - Asset account reference
- `mint` - Ownership token mint
- `seller_token_account` - Seller's token account (mut)
- `escrow_token_account` - Escrow PDA token account (init)
- `payment_token` - Payment token mint or System Program
- `seller` - Seller signer (mut, pays for account creation)
- `token_program` - SPL Token program
- `system_program` - System program
- `rent` - Rent sysvar

**Process:**
1. Validates amount and price are greater than 0
2. Verifies seller has sufficient token balance
3. Transfers tokens from seller to escrow account
4. Initializes SellOrder state
5. Emits `SellOrderCreated` event

**Errors:**
- `InvalidAmount` - Amount must be > 0
- `InvalidPrice` - Price must be > 0
- `InsufficientBalance` - Seller doesn't have enough tokens
- `InvalidOwner` - Token account owner mismatch
- `InvalidMint` - Token account mint mismatch

#### 2. fill_buy_order

Fills a buy order by purchasing tokens from escrow.

**Parameters:**
- `order_id: u64` - Order identifier for PDA derivation
- `platform_fee_bps: u16` - Platform fee in basis points (e.g., 250 = 2.5%)

**Accounts:**
- `sell_order` - Sell order PDA (mut)
- `escrow_token_account` - Escrow holding tokens (mut)
- `buyer_token_account` - Buyer's token account (mut)
- `buyer_payment_account` - Buyer's payment token account (optional, for SPL tokens)
- `seller_payment_account` - Seller's payment token account (optional, for SPL tokens)
- `platform_payment_account` - Platform fee account (optional, for SPL tokens)
- `seller` - Seller account to receive SOL payment (mut)
- `platform_fee_account` - Platform fee account for SOL (mut)
- `buyer` - Buyer signer (mut, pays for tokens)
- `token_program` - SPL Token program
- `system_program` - System program

**Process:**
1. Verifies order is active
2. Calculates total payment and platform fee
3. Transfers payment from buyer:
   - For SOL: Direct system program transfers
   - For SPL tokens: Token program transfers
4. Distributes payment:
   - Seller receives: `total_payment - platform_fee`
   - Platform receives: `platform_fee`
5. Transfers ownership tokens from escrow to buyer
6. Marks order as inactive
7. Emits `BuyOrderFilled` event

**Payment Calculation:**
```
total_payment = amount × price_per_token
platform_fee = total_payment × platform_fee_bps / 10000
seller_proceeds = total_payment - platform_fee
```

**Errors:**
- `OrderNotActive` - Order has been filled or cancelled
- `InvalidFee` - Fee must be ≤ 10000 basis points
- `MathOverflow` - Calculation overflow
- `MissingPaymentAccount` - Required payment account not provided
- `InvalidEscrowAccount` - Escrow account mismatch

#### 3. cancel_order

Cancels a sell order and returns tokens to seller.

**Parameters:**
- `order_id: u64` - Order identifier for PDA derivation

**Accounts:**
- `sell_order` - Sell order PDA (mut)
- `escrow_token_account` - Escrow holding tokens (mut)
- `seller_token_account` - Seller's token account (mut)
- `seller` - Seller signer (mut)
- `token_program` - SPL Token program

**Process:**
1. Verifies order is active
2. Verifies caller is the seller
3. Transfers tokens from escrow back to seller
4. Marks order as inactive
5. Emits `OrderCancelled` event

**Errors:**
- `OrderNotActive` - Order already filled or cancelled
- `UnauthorizedCancellation` - Only seller can cancel
- `InvalidOwner` - Token account owner mismatch
- `InvalidMint` - Token account mint mismatch

## Security Features

### 1. Token Locking Mechanism
- Tokens are transferred to a PDA-controlled escrow account
- Only the sell_order PDA can authorize token transfers from escrow
- Prevents seller from double-spending tokens

### 2. Access Control
- Only the seller can cancel their own orders
- Escrow authority is derived deterministically from order parameters
- No admin keys or centralized control

### 3. Payment Distribution
- Atomic payment and token transfer
- Platform fee calculated and distributed in same transaction
- Prevents partial execution or fund loss

### 4. State Management
- Orders marked inactive after fill or cancel
- Prevents double-filling or double-cancellation
- Clear order lifecycle

## Events

### SellOrderCreated
```rust
pub struct SellOrderCreated {
    pub order_id: u64,
    pub seller: Pubkey,
    pub asset: Pubkey,
    pub amount: u64,
    pub price_per_token: u64,
    pub payment_token: Pubkey,
}
```

### BuyOrderFilled
```rust
pub struct BuyOrderFilled {
    pub order: Pubkey,
    pub buyer: Pubkey,
    pub seller: Pubkey,
    pub amount: u64,
    pub total_payment: u64,
    pub platform_fee: u64,
    pub seller_proceeds: u64,
}
```

### OrderCancelled
```rust
pub struct OrderCancelled {
    pub order: Pubkey,
    pub seller: Pubkey,
    pub amount: u64,
}
```

## Usage Example

### Creating a Sell Order

```typescript
const orderIdBN = new BN(Date.now()); // Unique order ID
const amountBN = new BN(10); // Sell 10 tokens
const pricePerTokenBN = new BN(1_000_000_000); // 1 SOL per token

const [sellOrderPDA] = PublicKey.findProgramAddressSync(
  [
    Buffer.from("sell_order"),
    seller.publicKey.toBuffer(),
    orderIdBN.toArrayLike(Buffer, "le", 8),
  ],
  escrowProgramId
);

const [escrowTokenAccount] = PublicKey.findProgramAddressSync(
  [Buffer.from("escrow"), sellOrderPDA.toBuffer()],
  escrowProgramId
);

await program.methods
  .createSellOrder(orderIdBN, amountBN, pricePerTokenBN)
  .accounts({
    sellOrder: sellOrderPDA,
    asset: assetPDA,
    mint: mintPubkey,
    sellerTokenAccount: sellerTokenAccount,
    escrowTokenAccount: escrowTokenAccount,
    paymentToken: SystemProgram.programId, // SOL payment
    seller: seller.publicKey,
  })
  .signers([seller])
  .rpc();
```

### Filling a Buy Order

```typescript
const platformFeeBps = 250; // 2.5% platform fee

await program.methods
  .fillBuyOrder(orderIdBN, platformFeeBps)
  .accounts({
    sellOrder: sellOrderPDA,
    escrowTokenAccount: escrowTokenAccount,
    buyerTokenAccount: buyerTokenAccount,
    seller: sellerPubkey,
    platformFeeAccount: platformFeePubkey,
    buyer: buyer.publicKey,
  })
  .signers([buyer])
  .rpc();
```

### Cancelling an Order

```typescript
await program.methods
  .cancelOrder(orderIdBN)
  .accounts({
    sellOrder: sellOrderPDA,
    escrowTokenAccount: escrowTokenAccount,
    sellerTokenAccount: sellerTokenAccount,
    seller: seller.publicKey,
  })
  .signers([seller])
  .rpc();
```

## Testing

The program includes comprehensive tests covering:
- Sell order creation and token locking
- Buy order fulfillment with payment distribution
- Order cancellation and token return
- Error cases (inactive orders, unauthorized access)
- Platform fee calculations

Run tests with:
```bash
anchor test
```

## Integration with Ownership Token Program

The escrow program works in conjunction with the ownership-token program:

1. **Token Compatibility**: Uses SPL tokens created by ownership-token program
2. **Transfer Restrictions**: Respects holding periods and accredited investor requirements
3. **Compliance**: Buyers must pass KYC/AML checks (enforced by backend)
4. **DAO Updates**: Backend updates ownership records after trades

## Future Enhancements

Potential improvements for future versions:
- Partial order fills (buy less than full amount)
- Order book matching engine
- Time-limited orders with automatic expiration
- Bid/ask order types
- Batch order processing
- Cross-chain payment support via bridges

## License

See workspace LICENSE file.
