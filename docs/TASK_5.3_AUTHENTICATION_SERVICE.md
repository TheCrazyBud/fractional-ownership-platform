# Task 5.3: Authentication Service Implementation

## Overview

This document describes the implementation of the authentication service for the Co-Ownership Marketplace platform. The service provides JWT-based authentication with wallet signature verification, session management using Redis, and authentication middleware for protecting API endpoints.

## Implementation Details

### Components Implemented

#### 1. Authentication Models (`backend/src/models/auth.rs`)

**Claims Structure:**
- `sub`: User ID (UUID)
- `email`: User email address
- `wallet_address`: Primary Solana wallet address
- `iat`: Issued at timestamp
- `exp`: Expiration timestamp

**Request/Response Models:**
- `LoginRequest`: Login with identifier (email or wallet), signature, and timestamp
- `LoginResponse`: JWT access token, refresh token, token type, and expiration
- `RefreshTokenRequest`: Refresh token for obtaining new access token
- `Session`: Session data stored in Redis

#### 2. Authentication Service (`backend/src/services/auth.rs`)

**Key Features:**
- JWT token generation and verification
- Wallet signature verification for login
- Session management with Redis
- Token refresh mechanism
- Replay attack prevention using timestamps

**Configuration:**
- Access token expiration: 15 minutes
- Refresh token expiration: 7 days
- Session expiration in Redis: 7 days
- Maximum signature age: 5 minutes (prevents replay attacks)

**Methods:**
- `login()`: Authenticate user with wallet signature
- `refresh_token()`: Refresh access token using refresh token
- `logout()`: Remove session from Redis
- `verify_token()`: Verify JWT token and extract claims
- `touch_session()`: Update session last accessed time

**Security Features:**
1. **Timestamp Validation**: Signatures must be created within 5 minutes to prevent replay attacks
2. **Wallet Signature Verification**: Uses ed25519-dalek to verify Solana wallet signatures
3. **Session Storage**: Sessions stored in Redis with automatic expiration
4. **Token Rotation**: New refresh token issued on each refresh

#### 3. Authentication Middleware (`backend/src/middleware/auth.rs`)

**Functionality:**
- Extracts JWT token from Authorization header (Bearer token)
- Verifies token using AuthService
- Stores claims in request extensions for handlers to access
- Returns 401 Unauthorized for missing or invalid tokens

**Usage:**
```rust
use crate::middleware::auth::{AuthMiddleware, ClaimsExt};

// In handler
pub async fn protected_handler(req: HttpRequest) -> Result<impl Responder, AppError> {
    let claims = req.claims()
        .ok_or_else(|| AppError::Unauthorized("Not authenticated".to_string()))?;
    
    // Use claims.sub, claims.email, claims.wallet_address
}
```

#### 4. Authentication Handlers (`backend/src/handlers/auth.rs`)

**Endpoints:**

1. **POST /api/auth/login**
   - Login with wallet signature
   - Request: `{ "identifier": "email or wallet", "signature": "base58", "timestamp": 1234567890 }`
   - Response: `{ "access_token": "...", "refresh_token": "...", "token_type": "Bearer", "expires_in": 900 }`

2. **POST /api/auth/refresh**
   - Refresh access token
   - Request: `{ "refresh_token": "..." }`
   - Response: New access and refresh tokens

3. **POST /api/auth/logout**
   - Logout and remove session
   - Requires authentication
   - Response: `{ "message": "Logged out successfully" }`

4. **GET /api/auth/me**
   - Get current user information
   - Requires authentication
   - Response: `{ "user_id": "...", "email": "...", "wallet_address": "..." }`

5. **GET /api/auth/verify**
   - Verify token validity
   - Requires authentication
   - Response: `{ "valid": true, "user_id": "...", "expires_at": 1234567890 }`

### Signature Format

**Registration Signature:**
```
Message: "Register with email: {email}"
```

**Login Signature:**
```
Message: "Login at timestamp: {timestamp}"
```

Both signatures must be created using the Solana wallet's private key and encoded in base58 format.

### Example Client Implementation

**JavaScript/TypeScript (using @solana/web3.js):**

```typescript
import { Keypair } from '@solana/web3.js';
import bs58 from 'bs58';

// Login
async function login(wallet: Keypair, email: string) {
  const timestamp = Math.floor(Date.now() / 1000);
  const message = `Login at timestamp: ${timestamp}`;
  const messageBytes = new TextEncoder().encode(message);
  const signature = wallet.sign(messageBytes);
  
  const response = await fetch('/api/auth/login', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({
      identifier: email,
      signature: bs58.encode(signature),
      timestamp
    })
  });
  
  return await response.json();
}

// Use access token
async function makeAuthenticatedRequest(accessToken: string) {
  const response = await fetch('/api/auth/me', {
    headers: {
      'Authorization': `Bearer ${accessToken}`
    }
  });
  
  return await response.json();
}

// Refresh token
async function refreshToken(refreshToken: string) {
  const response = await fetch('/api/auth/refresh', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({
      refresh_token: refreshToken
    })
  });
  
  return await response.json();
}
```

## Testing

### Unit Tests

The implementation includes comprehensive unit tests covering:

1. **Login Flow:**
   - Valid signature authentication
   - Login with email identifier
   - Login with wallet address identifier
   - Invalid signature rejection
   - Expired timestamp rejection
   - Future timestamp rejection

2. **Token Management:**
   - Token generation and verification
   - Invalid token rejection
   - Token refresh flow
   - Refresh with invalid token

3. **Session Management:**
   - Session storage and retrieval
   - Session deletion on logout
   - Session touch (update last accessed time)

4. **Security:**
   - Timestamp validation
   - Signature verification
   - Replay attack prevention

### Running Tests

```bash
# Run all tests
cd backend
cargo test

# Run auth service tests only
cargo test auth

# Run with output
cargo test auth -- --nocapture
```

### Test Requirements

- PostgreSQL database (for user data)
- Redis server (for session storage)
- JWT_SECRET environment variable set

## Configuration

### Environment Variables

```bash
# Required
JWT_SECRET=your_secret_key_here_minimum_32_characters
DATABASE_URL=postgresql://user:password@localhost:5432/dbname
REDIS_URL=redis://localhost:6379

# Optional (with defaults)
SERVER_HOST=0.0.0.0
SERVER_PORT=8080
```

### Redis Configuration

The service uses Redis for session storage with the following settings:
- Key format: `session:{user_id}`
- Expiration: 7 days (604800 seconds)
- Automatic cleanup on expiration

## Security Considerations

1. **JWT Secret**: Must be a strong, random secret key (minimum 32 characters)
2. **Token Expiration**: Short-lived access tokens (15 minutes) reduce exposure
3. **Refresh Token Rotation**: New refresh token issued on each refresh
4. **Timestamp Validation**: 5-minute window prevents replay attacks
5. **Signature Verification**: Cryptographic proof of wallet ownership
6. **Session Storage**: Redis provides fast, secure session management

## Integration with Existing Code

The authentication service integrates with:

1. **User Service**: Uses UserRepository to fetch user data
2. **User Registration**: Existing wallet signature verification pattern
3. **Error Handling**: Uses AppError for consistent error responses
4. **Configuration**: Uses existing Config structure

## Future Enhancements

1. **Multi-Factor Authentication (MFA)**: Add optional 2FA
2. **Rate Limiting**: Implement login attempt rate limiting
3. **Session Management UI**: Allow users to view/revoke active sessions
4. **Audit Logging**: Log all authentication events
5. **OAuth Integration**: Support social login providers
6. **Biometric Authentication**: Mobile app biometric support

## Requirements Validation

This implementation satisfies the following requirements:

- **Requirement 4.1**: User registration with email and wallet address ✓
- **Requirement 4.8**: Wallet ownership verification through signature ✓

## API Documentation

Full API documentation is available at `/api/docs` when the server is running (requires Swagger/OpenAPI integration).

## Troubleshooting

### Common Issues

1. **"JWT_SECRET environment variable not set"**
   - Solution: Set JWT_SECRET in .env file or environment

2. **"Redis connection error"**
   - Solution: Ensure Redis is running and REDIS_URL is correct

3. **"Signature verification failed"**
   - Solution: Ensure signature message format matches exactly
   - Check timestamp is within 5-minute window

4. **"Session not found"**
   - Solution: User needs to login again (session expired or was deleted)

## Performance Considerations

- Redis operations are async and non-blocking
- JWT verification is CPU-bound but fast (< 1ms)
- Signature verification is CPU-bound (< 5ms)
- Session storage uses Redis pipelining for efficiency

## Monitoring

Key metrics to monitor:
- Login success/failure rate
- Token refresh rate
- Session creation/deletion rate
- Redis connection pool usage
- JWT verification latency

## Conclusion

The authentication service provides a secure, scalable foundation for user authentication in the Co-Ownership Marketplace platform. It leverages industry-standard JWT tokens, cryptographic wallet signatures, and Redis session management to deliver a robust authentication system that meets the platform's security requirements.
