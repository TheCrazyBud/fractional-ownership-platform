# Task 5.5: User Profile Endpoints Implementation

## Overview

This document describes the implementation of user profile management endpoints for the Co-Ownership Marketplace platform. These endpoints allow users to view and update their profiles, manage wallet addresses, and retrieve their asset ownership portfolio.

## Implemented Endpoints

### 1. GET /api/users/:id
**Description:** Get user profile by ID (public information)

**Authentication:** Not required

**Response:**
```json
{
  "id": "uuid",
  "email": "user@example.com",
  "kyc_status": "APPROVED",
  "jurisdiction_country": "US",
  "jurisdiction_state": "CA",
  "wallet_addresses": [
    {
      "id": "uuid",
      "address": "7EqQdEULxWcraVx3mXKFjc84LhCkMGZCkRuDpvcMwJeK",
      "chain": "SOLANA",
      "verified": true,
      "added_at": "2024-01-01T00:00:00Z"
    }
  ],
  "created_at": "2024-01-01T00:00:00Z",
  "last_login_at": "2024-01-02T00:00:00Z"
}
```

### 2. PATCH /api/users/:id
**Description:** Update user profile (authenticated, own profile only)

**Authentication:** Required (JWT Bearer token)

**Authorization:** User can only update their own profile

**Request Body:**
```json
{
  "jurisdiction_country": "US",
  "jurisdiction_state": "CA"
}
```

**Response:** Same as GET /api/users/:id

### 3. POST /api/users/:id/wallets
**Description:** Add a new wallet address to user account

**Authentication:** Required (JWT Bearer token)

**Authorization:** User can only add wallets to their own account

**Request Body:**
```json
{
  "address": "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb",
  "chain": "ETHEREUM",
  "signature": "signature_proving_ownership"
}
```

**Supported Chains:**
- `SOLANA` - Solana blockchain addresses
- `ETHEREUM` - Ethereum blockchain addresses
- `BITCOIN` - Bitcoin blockchain addresses

**Response:**
```json
{
  "id": "uuid",
  "address": "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb",
  "chain": "ETHEREUM",
  "verified": true,
  "added_at": "2024-01-01T00:00:00Z"
}
```

**Validation:**
- Solana addresses: Base58 encoded, 32-44 characters, decodes to 32 bytes
- Ethereum addresses: 0x prefix + 40 hex characters
- Bitcoin addresses: Legacy (1...), Script (3...), or SegWit (bc1...)
- Signature verification is performed for Solana addresses
- Duplicate addresses are rejected

### 4. DELETE /api/users/:id/wallets/:wallet_id
**Description:** Remove a wallet address from user account

**Authentication:** Required (JWT Bearer token)

**Authorization:** User can only remove wallets from their own account

**Response:** 204 No Content

**Validation:**
- Cannot remove the last wallet address (at least one must remain)
- Wallet must belong to the authenticated user

### 5. GET /api/users/:id/portfolio
**Description:** Get user's asset ownership portfolio

**Authentication:** Required (JWT Bearer token)

**Authorization:** User can only view their own portfolio

**Response:**
```json
{
  "user_id": "uuid",
  "total_value_usd": "0.00",
  "assets": [],
  "total_revenue": "0.00",
  "total_fees_paid": "0.00"
}
```

**Note:** The portfolio endpoint currently returns an empty portfolio. Full implementation will be completed when asset and payment services are integrated in later tasks.

## Service Layer Changes

### UserService Extensions

Added the following methods to `UserService`:

1. **update_profile** - Updates user jurisdiction information
2. **add_wallet_address** - Adds and verifies a new wallet address
3. **remove_wallet_address** - Removes a wallet address with validation
4. **get_wallet_addresses** - Retrieves all wallet addresses for a user
5. **get_portfolio** - Retrieves user's asset ownership portfolio (stub implementation)

### Wallet Address Validation

Implemented validation functions for multiple blockchain address formats:

- **is_valid_solana_address** - Validates Solana base58 addresses
- **is_valid_ethereum_address** - Validates Ethereum hex addresses
- **is_valid_bitcoin_address** - Validates Bitcoin addresses (Legacy, P2SH, SegWit)

## Repository Layer Changes

### UserRepository Extensions

Added the following method to `UserRepository`:

1. **remove_wallet_address** - Deletes a wallet address by ID

## Error Handling

Added new error variant to `AppError`:

- **Forbidden** - HTTP 403 for authorization failures

This error is used when a user attempts to modify another user's profile or wallet addresses.

## Authentication & Authorization

### Protected Endpoints

The following endpoints are protected with JWT authentication middleware:

- PATCH /api/users/:id
- POST /api/users/:id/wallets
- DELETE /api/users/:id/wallets/:wallet_id
- GET /api/users/:id/portfolio

### Authorization Checks

Each protected endpoint verifies that the authenticated user's ID matches the target user ID in the URL. This ensures users can only:

- Update their own profile
- Add wallets to their own account
- Remove wallets from their own account
- View their own portfolio

## Testing

### Unit Tests

Added unit tests for wallet address validation:

- `test_is_valid_ethereum_address` - Tests Ethereum address validation
- `test_is_valid_bitcoin_address` - Tests Bitcoin address validation

Existing tests for Solana address validation were already present.

## Dependencies

### Fixed Dependency Issues

During implementation, fixed compatibility issues with `rust_decimal` and `sqlx`:

1. Added `decimal` feature to sqlx in workspace Cargo.toml
2. Fixed `Payment` model to use string fields for enums instead of `try_from` attributes
3. Fixed `SESSION_EXPIRATION_SECONDS` type from `usize` to `u64` for Redis compatibility

## Future Enhancements

### Portfolio Implementation

The portfolio endpoint currently returns an empty portfolio. Full implementation requires:

1. Integration with OwnershipRepository to query user's ownership records
2. Integration with AssetRepository to fetch asset details
3. Integration with PaymentRepository to calculate purchase prices
4. Integration with RevenueRepository to calculate revenue received
5. Price oracle integration to calculate current asset values

This will be implemented in later tasks when the payment and revenue distribution services are complete.

### Additional Features

Potential future enhancements:

1. Email verification and update
2. Profile picture upload
3. Two-factor authentication
4. Account deletion/deactivation
5. Activity log/audit trail
6. Notification preferences management

## API Usage Examples

### Update Profile

```bash
curl -X PATCH http://localhost:8080/api/users/123e4567-e89b-12d3-a456-426614174000 \
  -H "Authorization: Bearer <jwt_token>" \
  -H "Content-Type: application/json" \
  -d '{
    "jurisdiction_country": "US",
    "jurisdiction_state": "CA"
  }'
```

### Add Ethereum Wallet

```bash
curl -X POST http://localhost:8080/api/users/123e4567-e89b-12d3-a456-426614174000/wallets \
  -H "Authorization: Bearer <jwt_token>" \
  -H "Content-Type: application/json" \
  -d '{
    "address": "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb",
    "chain": "ETHEREUM",
    "signature": "0x..."
  }'
```

### Remove Wallet

```bash
curl -X DELETE http://localhost:8080/api/users/123e4567-e89b-12d3-a456-426614174000/wallets/456e7890-e89b-12d3-a456-426614174001 \
  -H "Authorization: Bearer <jwt_token>"
```

### Get Portfolio

```bash
curl -X GET http://localhost:8080/api/users/123e4567-e89b-12d3-a456-426614174000/portfolio \
  -H "Authorization: Bearer <jwt_token>"
```

## Security Considerations

1. **JWT Authentication** - All sensitive endpoints require valid JWT tokens
2. **Authorization Checks** - Users can only access/modify their own data
3. **Wallet Signature Verification** - Solana wallet ownership is verified through cryptographic signatures
4. **Input Validation** - All wallet addresses are validated before storage
5. **Duplicate Prevention** - System prevents adding duplicate wallet addresses
6. **Minimum Wallet Requirement** - Users must maintain at least one wallet address

## Conclusion

Task 5.5 has been successfully implemented with all required endpoints for user profile management. The implementation follows the existing code patterns, includes proper authentication and authorization, and provides a foundation for future portfolio features.
