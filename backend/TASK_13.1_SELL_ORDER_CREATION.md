# Task 13.1: Sell Order Creation Implementation

## Overview

This document describes the implementation of Task 13.1: Implement sell order creation for the secondary market.

**Requirements:** 5.1, 5.2

## Implementation Summary

### Components Created

1. **Database Migration** (`migrations/20260127005000_create_market_orders.sql`)
   - Created `market_orders` table to store sell orders
   - Includes fields for order tracking, escrow details, and status
   - Indexes for efficient querying by seller, asset, and status

2. **Data Models** (`backend/src/models/market.rs`)
   - `MarketOrder`: Database model for market orders
   - `OrderStatus`: Enum for order states (Active, Filled, Cancelled)
   - `CreateSellOrderRequest`: API request model
   - `CreateSellOrderResponse`: API response model
   - `MarketOrderDetails`: Extended order details for API responses

3. **Repository** (`backend/src/repositories/market.rs`)
   - `MarketRepository`: Database operations for market orders
   - Methods:
     - `create_order`: Insert new order
     - `get_order`: Retrieve order by ID
     - `get_order_by_on_chain_address`: Find order by Solana PDA
     - `get_next_order_id`: Generate sequential order IDs per seller
     - `get_active_orders_for_asset`: List active orders for an asset
     - `get_orders_by_seller`: List all orders by a seller
     - `update_order_status`: Update order status (filled/cancelled)

4. **Service** (`backend/src/services/market.rs`)
   - `MarketService`: Business logic for market operations
   - `create_sell_order` method:
     - Validates asset exists
     - Validates seller owns sufficient tokens
     - Validates amount and price are positive
     - Generates next order ID
     - **TODO**: Calls Escrow program to lock tokens on-chain
     - Stores order in database

5. **Handler** (`backend/src/handlers/market.rs`)
   - `MarketHandler`: HTTP request handlers
   - Endpoints:
     - `POST /api/market/orders`: Create sell order
     - `GET /api/market/orders/:id`: Get order by ID
     - `GET /api/market/orders/asset/:asset_id`: Get orders for asset
     - `GET /api/market/orders/seller/:seller_address`: Get orders by seller

6. **Error Handling** (`backend/src/error.rs`)
   - Added `BlockchainError` variant to `AppError` enum
   - Returns HTTP 502 (Bad Gateway) for blockchain errors
   - Marked as retryable in error responses

## Validation Logic

The `create_sell_order` method implements the following validations per requirements 5.1 and 5.2:

### 1. Asset Validation
```rust
// Validates asset exists in database
let asset = self.asset_repo.get_asset(request.asset_id).await?
    .ok_or_else(|| AppError::NotFound("Asset not found".to_string()))?;
```

### 2. Ownership Validation
```rust
// Validates seller owns tokens for this asset
let ownership = self.ownership_repo.find(request.asset_id, seller_address).await?
    .ok_or_else(|| AppError::ValidationError("Seller does not own any tokens for this asset".to_string()))?;

// Validates seller has sufficient balance
if ownership.fraction_count < request.amount as i32 {
    return Err(AppError::ValidationError(format!(
        "Insufficient token balance. Seller owns {} tokens but trying to sell {}",
        ownership.fraction_count, request.amount
    )));
}
```

### 3. Amount and Price Validation
```rust
if request.amount <= 0 {
    return Err(AppError::ValidationError("Amount must be greater than 0".to_string()));
}

if request.price_per_token <= 0 {
    return Err(AppError::ValidationError("Price per token must be greater than 0".to_string()));
}
```

## Escrow Program Integration

### Current Status

The Escrow Solana program is already implemented in `programs/escrow` with the following instruction:

```rust
pub fn create_sell_order(
    ctx: Context<CreateSellOrder>,
    order_id: u64,
    amount: u64,
    price_per_token: u64,
) -> Result<()>
```

This instruction:
1. Validates the seller has sufficient tokens
2. Transfers tokens from seller to escrow PDA
3. Initializes the `SellOrder` account with order details
4. Emits a `SellOrderCreated` event

### Integration TODO

The service currently has a placeholder for the on-chain call:

```rust
// TODO: Call Solana Escrow program to create sell order and lock tokens
// This requires:
// 1. Building the transaction with the create_sell_order instruction
// 2. Having the seller sign the transaction (frontend responsibility)
// 3. Sending the transaction to Solana
// 4. Waiting for confirmation
```

**To complete the integration:**

1. Generate Anchor IDL for the escrow program:
   ```bash
   cd programs/escrow
   anchor build
   ```

2. Use the Anchor client to call the program:
   ```rust
   use anchor_client::{Client, Cluster};
   use solana_sdk::signature::Keypair;
   
   // Create client
   let client = Client::new(cluster, payer);
   let program = client.program(escrow_program_id)?;
   
   // Build transaction
   let tx = program
       .request()
       .accounts(/* account struct */)
       .args(/* instruction args */)
       .send()?;
   ```

3. Derive PDAs for sell order and escrow accounts:
   ```rust
   let (sell_order_pda, _) = Pubkey::find_program_address(
       &[b"sell_order", seller.as_ref(), &order_id.to_le_bytes()],
       &escrow_program_id,
   );
   
   let (escrow_token_account, _) = Pubkey::find_program_address(
       &[b"escrow", sell_order_pda.as_ref()],
       &escrow_program_id,
   );
   ```

4. Handle transaction signing:
   - Frontend signs transaction with user's wallet
   - Backend receives signed transaction
   - Backend submits to Solana and waits for confirmation

## API Usage

### Create Sell Order

**Request:**
```http
POST /api/market/orders
Authorization: Bearer <jwt_token>
Content-Type: application/json

{
  "asset_id": "550e8400-e29b-41d4-a716-446655440000",
  "amount": 10,
  "price_per_token": 1000000,
  "payment_token": "sol"
}
```

**Response:**
```json
{
  "order": {
    "id": "660e8400-e29b-41d4-a716-446655440000",
    "order_id": 1,
    "seller_address": "7xKXtg2CW87d97TXJSDpbD5jBkheTqA83TZRuJosgAsU",
    "asset_id": "550e8400-e29b-41d4-a716-446655440000",
    "mint": "TokenMintAddress...",
    "escrow_account": "EscrowAccountAddress...",
    "amount": 10,
    "price_per_token": 1000000,
    "payment_token": "11111111111111111111111111111111",
    "status": "Active",
    "on_chain_order_address": "SellOrderPDAAddress...",
    "created_at": "2024-01-27T10:30:00Z",
    "updated_at": "2024-01-27T10:30:00Z",
    "filled_at": null,
    "cancelled_at": null
  },
  "transaction_signature": "5j7s6NiJS3JAkvgkoc18WVAsiSaci2pxB2A6ueCJP4tprA2TFg9wSyTLeYouxPBJEMzJinENTkpA52YStRW5Dia7"
}
```

### Get Order by ID

**Request:**
```http
GET /api/market/orders/660e8400-e29b-41d4-a716-446655440000
```

**Response:**
```json
{
  "id": "660e8400-e29b-41d4-a716-446655440000",
  "order_id": 1,
  "seller_address": "7xKXtg2CW87d97TXJSDpbD5jBkheTqA83TZRuJosgAsU",
  "asset_id": "550e8400-e29b-41d4-a716-446655440000",
  "mint": "TokenMintAddress...",
  "escrow_account": "EscrowAccountAddress...",
  "amount": 10,
  "price_per_token": 1000000,
  "payment_token": "11111111111111111111111111111111",
  "status": "Active",
  "on_chain_order_address": "SellOrderPDAAddress...",
  "created_at": "2024-01-27T10:30:00Z",
  "updated_at": "2024-01-27T10:30:00Z",
  "filled_at": null,
  "cancelled_at": null
}
```

### Get Orders for Asset

**Request:**
```http
GET /api/market/orders/asset/550e8400-e29b-41d4-a716-446655440000
```

**Response:**
```json
[
  {
    "id": "660e8400-e29b-41d4-a716-446655440000",
    "order_id": 1,
    "seller_address": "7xKXtg2CW87d97TXJSDpbD5jBkheTqA83TZRuJosgAsU",
    "asset_id": "550e8400-e29b-41d4-a716-446655440000",
    "amount": 10,
    "price_per_token": 1000000,
    "status": "Active",
    ...
  }
]
```

## Database Schema

```sql
CREATE TABLE market_orders (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    order_id BIGINT NOT NULL,
    seller_address VARCHAR(255) NOT NULL,
    asset_id UUID NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
    mint VARCHAR(255) NOT NULL,
    escrow_account VARCHAR(255) NOT NULL,
    amount BIGINT NOT NULL,
    price_per_token BIGINT NOT NULL,
    payment_token VARCHAR(255) NOT NULL,
    status VARCHAR(50) NOT NULL DEFAULT 'ACTIVE',
    on_chain_order_address VARCHAR(255) NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW(),
    filled_at TIMESTAMP,
    cancelled_at TIMESTAMP,
    UNIQUE(seller_address, order_id)
);
```

## Testing

### Unit Tests Needed

1. **Service Tests:**
   - Test asset validation (asset not found)
   - Test ownership validation (seller doesn't own tokens)
   - Test insufficient balance validation
   - Test amount validation (zero or negative)
   - Test price validation (zero or negative)
   - Test successful order creation

2. **Repository Tests:**
   - Test order creation
   - Test order retrieval by ID
   - Test order retrieval by on-chain address
   - Test next order ID generation
   - Test active orders query
   - Test orders by seller query
   - Test status updates

3. **Handler Tests:**
   - Test authentication requirement
   - Test request validation
   - Test successful order creation
   - Test error responses

### Integration Tests Needed

1. End-to-end sell order creation flow
2. Solana program integration (once implemented)
3. Database transaction rollback on blockchain failure

## Next Steps

1. **Complete Solana Integration:**
   - Implement actual Solana transaction building
   - Add transaction signing flow
   - Add confirmation waiting logic
   - Handle transaction failures and rollbacks

2. **Add Tests:**
   - Write unit tests for service validation logic
   - Write repository tests
   - Write handler tests
   - Write integration tests

3. **Implement Task 13.2:**
   - Buy order fulfillment
   - Payment processing
   - Token transfer from escrow
   - Order status updates

4. **Add Monitoring:**
   - Log order creation events
   - Track blockchain transaction status
   - Alert on failures

## Requirements Validation

### Requirement 5.1: Create Sell Order
✅ **Implemented:**
- POST /api/market/orders endpoint created
- Order stored in database with all required fields
- Order ID generation per seller
- Status tracking (Active, Filled, Cancelled)

### Requirement 5.2: Lock Tokens in Escrow
⚠️ **Partially Implemented:**
- Validation that seller owns tokens ✅
- Database storage of escrow details ✅
- Actual Solana program call 🔄 (TODO - requires Anchor client integration)

The core infrastructure is complete. The remaining work is to integrate the actual Solana transaction building and submission, which requires the Anchor IDL and proper transaction signing flow with the frontend.
