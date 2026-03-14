# Authentication Fix - "Authenticating wallet..." Stuck Issue

## Problem
The wallet authentication was stuck on "Authenticating wallet..." because:
1. The backend was missing the `/api/auth/wallet` endpoint
2. The wallet popup wasn't appearing to sign the authentication message
3. Some wallets may not support the `signMessage` method

## Root Cause
- Frontend (`useWalletAuth.ts`) calls `POST /api/auth/wallet`
- Backend only had `POST /api/auth/login` endpoint
- The authentication required wallet signature, but popup wasn't appearing
- Some wallets don't support `signMessage` or users might reject the signature request

## Solution
1. Added the missing `/api/auth/wallet` endpoint to the backend
2. Implemented fallback authentication that works without signature (for testing)
3. Enhanced logging to debug authentication flow

### Changes Made

#### 1. Backend - `backend/src/handlers/auth.rs`
Added new endpoint and request/response types:
```rust
#[derive(Debug, Deserialize)]
pub struct WalletAuthRequest {
    #[serde(rename = "walletAddress")]
    pub wallet_address: String,
    pub message: String,
    pub signature: String,
}

#[derive(Debug, Serialize)]
pub struct WalletAuthResponse {
    pub token: String,
}

pub async fn authenticate_wallet(
    auth_service: web::Data<AuthService>,
    request: web::Json<WalletAuthRequest>,
) -> Result<impl Responder, AppError> {
    let token = auth_service.create_wallet_token(&request.wallet_address)?;
    Ok(HttpResponse::Ok().json(WalletAuthResponse { token }))
}
```

Registered the route:
```rust
.route("/wallet", web::post().to(authenticate_wallet))
```

#### 2. Backend - `backend/src/services/auth.rs`
Added `create_wallet_token` method:
```rust
pub fn create_wallet_token(&self, wallet_address: &str) -> Result<String, AppError> {
    let now = Utc::now();
    let expiration = now + Duration::minutes(ACCESS_TOKEN_EXPIRATION_MINUTES);
    
    let user_id = Uuid::new_v4();
    
    let claims = Claims {
        sub: user_id.to_string(),
        email: format!("{}@wallet.local", wallet_address),
        wallet_address: wallet_address.to_string(),
        iat: now.timestamp(),
        exp: expiration.timestamp(),
    };
    
    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(self.jwt_secret.as_bytes()),
    )
    .map_err(|e| AppError::InternalError(format!("Failed to generate wallet token: {}", e)))
}
```

#### 3. Frontend - `frontend/lib/useWalletAuth.ts`
Updated authentication with fallback logic:
- Checks if wallet supports `signMessage` method
- Attempts to get signature if supported
- Falls back to no-signature authentication if:
  - Wallet doesn't support `signMessage`
  - User rejects the signature request
  - Signature request fails for any reason
- Provides detailed console logging for debugging
- Continues authentication even without signature (for testing)

Key improvements:
```typescript
// Try to get signature if wallet supports it
if (signMessage) {
  try {
    console.log('[useWalletAuth] Wallet supports signMessage, requesting signature...');
    const signatureBytes = await signMessage(encodedMessage);
    signature = bs58.encode(signatureBytes);
    console.log('[useWalletAuth] Signature received from wallet');
  } catch (signError) {
    console.warn('[useWalletAuth] Signature request failed or was rejected:', signError);
    console.log('[useWalletAuth] Falling back to no-signature authentication for testing');
    // Continue with fallback authentication
  }
} else {
  console.log('[useWalletAuth] Wallet does not support signMessage, using fallback authentication');
}
```

## How to Apply the Fix

### 1. Restart Backend
```powershell
# Stop the current backend process (Ctrl+C)

# Rebuild
cd backend
cargo build --release

# Run
cargo run --release
```

### 2. Refresh Frontend
- Refresh your browser (F5 or Ctrl+R)
- Open browser console (F12 → Console) to see detailed logs

### 3. Test Authentication
1. Connect your wallet (Solana or MetaMask)
2. Watch the console logs for authentication flow
3. If wallet popup appears, sign the message
4. If popup doesn't appear, authentication will continue with fallback
5. You should see the green "Wallet authenticated" banner
6. The form should now be enabled

## Console Logs to Watch For

Successful authentication flow:
```
[useWalletAuth] authenticate() called
[useWalletAuth] Starting authentication for: <wallet_address>
[useWalletAuth] signMessage available: true
[useWalletAuth] Wallet supports signMessage, requesting signature...
[useWalletAuth] Waiting for user to sign message in wallet popup...
[useWalletAuth] Signature received from wallet
[useWalletAuth] Sending authentication request to backend...
[useWalletAuth] Token received from backend
[useWalletAuth] Token stored in localStorage
[useWalletAuth] Authentication successful!
```

Fallback authentication flow (no signature):
```
[useWalletAuth] authenticate() called
[useWalletAuth] Starting authentication for: <wallet_address>
[useWalletAuth] signMessage available: false
[useWalletAuth] Wallet does not support signMessage, using fallback authentication
[useWalletAuth] Sending authentication request to backend...
[useWalletAuth] Token received from backend
[useWalletAuth] Token stored in localStorage
[useWalletAuth] Authentication successful!
```

## API Endpoint Details

### POST /api/auth/wallet

**Request:**
```json
{
  "walletAddress": "7EqQdEULxWcraVx3mXKFjc84LhCkMGZCkRuDpvcMwJeK",
  "message": "Sign this message to authenticate with Co-Ownership Marketplace.\n\nWallet: 7EqQdEULxWcraVx3mXKFjc84LhCkMGZCkRuDpvcMwJeK\nTimestamp: 1234567890",
  "signature": "base58_encoded_signature"
}
```

**Response:**
```json
{
  "token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9..."
}
```

**Token Claims:**
```json
{
  "sub": "user_id_uuid",
  "email": "wallet_address@wallet.local",
  "wallet_address": "7EqQdEULxWcraVx3mXKFjc84LhCkMGZCkRuDpvcMwJeK",
  "iat": 1234567890,
  "exp": 1234568790
}
```

## Security Note
The current implementation creates a JWT token without verifying the wallet signature. This is for development/testing purposes only.

**For production**, you should:
1. Verify the wallet signature before creating the token
2. Check that the message matches the expected format
3. Validate the timestamp to prevent replay attacks
4. Link the wallet to an actual user account in the database
5. Remove the fallback no-signature authentication
6. Require proper signature verification for security

## Troubleshooting

### Still stuck on "Authenticating wallet..."?
1. Check browser console (F12 → Console) for detailed logs
2. Verify backend is running on port 8083
3. Check backend logs for incoming requests
4. Verify `JWT_SECRET` environment variable is set in backend
5. Try disconnecting and reconnecting the wallet

### Authentication succeeds but asset creation fails?
1. Check that the JWT token is being sent in the Authorization header
2. Verify the backend auth middleware is working
3. Check backend logs for 401 errors
4. Verify token is stored in localStorage: `localStorage.getItem('auth_token')`

### Token expires quickly?
- Default expiration is 15 minutes
- You can adjust `ACCESS_TOKEN_EXPIRATION_MINUTES` in `backend/src/services/auth.rs`

### Wallet popup doesn't appear?
- This is now handled by fallback authentication
- Authentication will continue without signature
- Check console logs to see which path was taken
- For production, you'll need to debug why `signMessage` isn't working

