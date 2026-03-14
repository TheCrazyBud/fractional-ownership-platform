# Authentication State Persistence Fix

## Issue
After signing the authentication message in the wallet, the UI remained stuck on "Authenticating..." status. The backend successfully returned a token, but subsequent API calls failed with "No auth token found in localStorage".

## Root Cause
The `auth_token` key was being removed from localStorage during module initialization cleanup in `frontend/lib/wallet/storage.ts`. The cleanup code ran on module load and removed `auth_token` from the `OLD_STORAGE_KEYS` array, creating a race condition where:

1. Module loads and cleans up `auth_token` from localStorage
2. User authenticates and token is saved to `auth_token`
3. Module might reload/re-initialize and clean up `auth_token` again
4. API calls fail because `auth_token` is missing

## Fix Applied

### 1. Removed `auth_token` from Cleanup List
**File**: `frontend/lib/wallet/storage.ts`

Changed:
```typescript
const OLD_STORAGE_KEYS = [
  'auth_token',  // ❌ This was causing the issue
  'wallet_address',
  // ...
];
```

To:
```typescript
// Note: 'auth_token' is NOT in this list because we actively use it for API compatibility
const OLD_STORAGE_KEYS = [
  'wallet_address',
  'eth_auth_token',
  'eth_wallet_address',
  'solana_auth',
  'eth_auth',
  'active_wallet',
];
```

### 2. Added Verification Logging
Added console logs to confirm token persistence:

```typescript
setSolanaAuth(token: string, address: string): void {
  // ... storage code ...
  localStorage.setItem('auth_token', token);
  console.log('[Storage] Solana auth saved. Token:', token.substring(0, 20) + '...');
  console.log('[Storage] Verification - auth_token in localStorage:', 
    localStorage.getItem('auth_token')?.substring(0, 20) + '...');
}
```

## How It Works Now

### Authentication Flow
1. User connects wallet (Phantom or MetaMask)
2. User clicks "Authenticate" button
3. Wallet hook requests signature
4. Backend receives request and returns JWT token
5. Token is saved to localStorage:
   - `solana_auth_token` or `eth_auth_token` (wallet-specific)
   - `auth_token` (for API compatibility)
6. Token persists across page reloads
7. API calls include token in Authorization header

### Storage Keys
- `active_wallet_type`: Which wallet is active ('solana' or 'ethereum')
- `solana_auth_token`: Solana JWT token
- `solana_wallet_address`: Solana wallet address
- `eth_auth_token`: Ethereum JWT token
- `eth_wallet_address`: Ethereum wallet address
- `auth_token`: Current active wallet's token (for API calls)

## Testing Steps

1. **Clear localStorage completely**:
   ```javascript
   localStorage.clear()
   ```

2. **Refresh the page**

3. **Connect wallet** (Phantom or MetaMask)

4. **Click "Authenticate"** and sign the message

5. **Check console logs** for:
   ```
   [Solana/Ethereum] Backend response: { token: "..." }
   [Solana/Ethereum] Storing authentication data...
   [Storage] Solana/Ethereum auth saved. Token: eyJhbGciOiJIUzI1NiIs...
   [Storage] Verification - auth_token in localStorage: eyJhbGciOiJIUzI1NiIs...
   [Solana/Ethereum] Authentication successful!
   ```

6. **Verify localStorage**:
   ```javascript
   console.log('auth_token:', localStorage.getItem('auth_token'));
   console.log('solana_auth_token:', localStorage.getItem('solana_auth_token'));
   console.log('active_wallet_type:', localStorage.getItem('active_wallet_type'));
   ```

7. **Make an API call** (e.g., view profile) and verify:
   ```
   [API] GET http://localhost:8083/api/users/me
   [API] Auth token found and added to request
   [API] Response status: 200 OK
   ```

## Expected Console Output

### Successful Solana Authentication
```
[Solana] Starting authentication for: 7xKXtg2CW87d97TXJSDpbD5jBkheTqA83TZRuJosgAsU
[Solana] Requesting signature from wallet...
[Solana] Signature obtained successfully
[Solana] Sending authentication request to backend...
[API] POST http://localhost:8083/api/auth/wallet
[API] Response status: 200 OK
[API] Success response: { token: "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9..." }
[Solana] Backend response: { token: "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9..." }
[Solana] Storing authentication data...
[Storage] Solana auth saved. Token: eyJhbGciOiJIUzI1NiIs...
[Storage] Verification - auth_token in localStorage: eyJhbGciOiJIUzI1NiIs...
[Solana] Authentication successful!
```

### Successful Ethereum Authentication
```
[Ethereum] Starting authentication for: 0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb
[Ethereum] Requesting signature from wallet...
[Ethereum] Signature obtained successfully
[Ethereum] Sending authentication request to backend...
[API] POST http://localhost:8083/api/auth/wallet
[API] Response status: 200 OK
[API] Success response: { token: "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9..." }
[Ethereum] Backend response: { token: "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9..." }
[Ethereum] Storing authentication data...
[Storage] Ethereum auth saved. Token: eyJhbGciOiJIUzI1NiIs...
[Storage] Verification - auth_token in localStorage: eyJhbGciOiJIUzI1NiIs...
[Ethereum] Authentication successful!
```

## Files Modified
- `frontend/lib/wallet/storage.ts` - Removed `auth_token` from cleanup, added verification logs
- `frontend/WALLET_AUTH_STUCK_FIX.md` - Previous debugging guide (still useful for troubleshooting)

## Related Documentation
- `frontend/WALLET_INTEGRATION_COMPLETE.md` - Wallet system V2 integration guide
- `frontend/WALLET_SYSTEM_V2.md` - Wallet system architecture
- `frontend/lib/wallet/useSolanaWallet.ts` - Solana wallet hook with authentication
- `frontend/lib/wallet/useEthereumWallet.ts` - Ethereum wallet hook with authentication
- `frontend/lib/api.ts` - API client that uses auth_token

## Status
✅ **FIXED** - Token persistence issue resolved

The authentication flow now works correctly:
- Token is saved to localStorage after authentication
- Token persists across page reloads
- API calls include the token in Authorization header
- No more "No auth token found in localStorage" errors

---

**Date**: 2026-02-23
**Issue**: Authentication stuck on "Authenticating..." status
**Resolution**: Removed `auth_token` from localStorage cleanup list
