# Wallet Connection Implementation

## Overview

This document describes the wallet connection implementation for the Co-Ownership Marketplace platform. The implementation uses Solana Wallet Adapter to support multiple Solana wallets including Phantom, Solflare, Torus, and Ledger.

## Components

### 1. WalletProvider (`components/WalletProvider.tsx`)

The main provider component that wraps the entire application and provides wallet connection functionality.

**Features:**
- Configures Solana network (devnet/mainnet-beta)
- Supports custom RPC endpoints
- Includes multiple wallet adapters (Phantom, Solflare, Torus, Ledger)
- Enables auto-connect functionality
- Provides wallet modal UI

**Configuration:**
- Network: Controlled by `NEXT_PUBLIC_SOLANA_NETWORK` environment variable
- RPC URL: Controlled by `NEXT_PUBLIC_SOLANA_RPC_URL` environment variable

### 2. useWalletAuth Hook (`lib/useWalletAuth.ts`)

Custom React hook that handles wallet authentication and JWT token management.

**Features:**
- Automatic authentication when wallet connects
- Wallet signature verification
- JWT token storage in localStorage
- Token persistence across page reloads
- Logout functionality with wallet disconnection

**API:**
```typescript
const {
  isAuthenticated,    // Boolean indicating if user is authenticated
  token,              // JWT token string or null
  isLoading,          // Boolean indicating authentication in progress
  error,              // Error message or null
  authenticate,       // Function to manually trigger authentication
  logout,             // Function to logout and disconnect wallet
  walletAddress,      // Connected wallet address or null
} = useWalletAuth();
```

**Authentication Flow:**
1. User connects wallet using WalletMultiButton
2. Hook detects wallet connection
3. Creates a message with wallet address and timestamp
4. Requests signature from wallet
5. Sends signature to backend for verification
6. Stores JWT token in localStorage
7. Sets authenticated state

### 3. Navigation Component (`components/Navigation.tsx`)

Updated navigation bar with wallet connection button and status display.

**Features:**
- WalletMultiButton for connecting/disconnecting wallet
- Displays connected wallet address (truncated)
- Shows authentication status with green indicator
- Responsive design

### 4. WalletConnectionStatus Component (`components/WalletConnectionStatus.tsx`)

Toast-style notifications for wallet connection status.

**Features:**
- Shows connecting status
- Shows authenticating status
- Shows success message when authenticated
- Shows error messages with retry button
- Auto-dismisses success messages
- Fixed position at bottom-right of screen

### 5. API Integration (`lib/api.ts`)

Updated API client with authentication support.

**Features:**
- Automatically includes JWT token in request headers
- Auth API endpoints for wallet authentication
- Token verification endpoint
- Logout endpoint

**Auth API:**
```typescript
api.auth.authenticateWallet({
  walletAddress: string,
  message: string,
  signature: string,
})

api.auth.verifyToken()

api.auth.logout()
```

## Environment Variables

```bash
# Solana Network Configuration
NEXT_PUBLIC_SOLANA_NETWORK=devnet          # or mainnet-beta
NEXT_PUBLIC_SOLANA_RPC_URL=https://api.devnet.solana.com

# API Configuration
NEXT_PUBLIC_API_URL=http://localhost:8080/api
```

## Installation

The following packages are required:

```bash
npm install @solana/wallet-adapter-base \
            @solana/wallet-adapter-react \
            @solana/wallet-adapter-react-ui \
            @solana/wallet-adapter-wallets \
            @solana/web3.js \
            bs58
```

## Usage

### Basic Wallet Connection

```typescript
import { useWallet } from '@solana/wallet-adapter-react';

function MyComponent() {
  const { connected, publicKey } = useWallet();
  
  return (
    <div>
      {connected ? (
        <p>Connected: {publicKey?.toBase58()}</p>
      ) : (
        <p>Not connected</p>
      )}
    </div>
  );
}
```

### Authenticated Requests

```typescript
import { useWalletAuth } from '@/lib/useWalletAuth';
import { api } from '@/lib/api';

function MyComponent() {
  const { isAuthenticated } = useWalletAuth();
  
  const fetchData = async () => {
    if (!isAuthenticated) {
      console.error('Not authenticated');
      return;
    }
    
    try {
      const data = await api.user.getProfile('user-id');
      console.log(data);
    } catch (error) {
      console.error('Error fetching data:', error);
    }
  };
  
  return (
    <button onClick={fetchData} disabled={!isAuthenticated}>
      Fetch Data
    </button>
  );
}
```

### Manual Authentication

```typescript
import { useWalletAuth } from '@/lib/useWalletAuth';

function MyComponent() {
  const { authenticate, isLoading, error } = useWalletAuth();
  
  const handleAuth = async () => {
    const success = await authenticate();
    if (success) {
      console.log('Authentication successful');
    } else {
      console.error('Authentication failed:', error);
    }
  };
  
  return (
    <button onClick={handleAuth} disabled={isLoading}>
      {isLoading ? 'Authenticating...' : 'Authenticate'}
    </button>
  );
}
```

## Backend Integration

The frontend expects the following backend endpoints:

### POST /api/auth/wallet

Authenticate a wallet signature and return a JWT token.

**Request:**
```json
{
  "walletAddress": "string",
  "message": "string",
  "signature": "string (base58 encoded)"
}
```

**Response:**
```json
{
  "token": "string (JWT token)",
  "user": {
    "id": "string",
    "walletAddress": "string",
    "email": "string",
    "kycStatus": "string"
  }
}
```

### GET /api/auth/verify

Verify the current JWT token.

**Headers:**
```
Authorization: Bearer <token>
```

**Response:**
```json
{
  "valid": true,
  "user": {
    "id": "string",
    "walletAddress": "string"
  }
}
```

### POST /api/auth/logout

Logout and invalidate the current token.

**Headers:**
```
Authorization: Bearer <token>
```

**Response:**
```json
{
  "success": true
}
```

## Security Considerations

1. **Message Signing**: Each authentication request includes a timestamp to prevent replay attacks
2. **Token Storage**: JWT tokens are stored in localStorage (consider using httpOnly cookies for production)
3. **Token Expiration**: Backend should implement token expiration and refresh mechanisms
4. **HTTPS**: Always use HTTPS in production to protect tokens in transit
5. **Signature Verification**: Backend must verify wallet signatures using Solana's ed25519 signature verification

## Supported Wallets

- **Phantom**: Most popular Solana wallet
- **Solflare**: Feature-rich Solana wallet
- **Torus**: Social login wallet
- **Ledger**: Hardware wallet support

## Styling

The wallet adapter UI uses the default styles from `@solana/wallet-adapter-react-ui/styles.css`. These can be customized by overriding the CSS classes in your global styles.

## Testing

To test the wallet connection:

1. Install a Solana wallet extension (e.g., Phantom)
2. Switch to devnet in the wallet settings
3. Get devnet SOL from a faucet
4. Connect wallet using the "Connect Wallet" button
5. Approve the signature request
6. Verify authentication status in the navigation bar

## Troubleshooting

### Wallet not connecting
- Ensure wallet extension is installed and unlocked
- Check that the wallet is on the correct network (devnet/mainnet)
- Clear browser cache and localStorage

### Authentication failing
- Verify backend is running and accessible
- Check backend logs for signature verification errors
- Ensure message format matches backend expectations

### Token not persisting
- Check localStorage is enabled in browser
- Verify token is being stored correctly
- Check for localStorage quota exceeded errors

## Future Enhancements

1. **Token Refresh**: Implement automatic token refresh before expiration
2. **Multi-wallet Support**: Allow users to connect multiple wallets
3. **Session Management**: Add session timeout and idle detection
4. **Biometric Auth**: Add biometric authentication for mobile
5. **Hardware Wallet**: Improve hardware wallet UX with better error messages
6. **Wallet Switching**: Handle wallet switching gracefully
7. **Network Switching**: Detect and handle network changes

## References

- [Solana Wallet Adapter Documentation](https://github.com/solana-labs/wallet-adapter)
- [Solana Web3.js Documentation](https://solana-labs.github.io/solana-web3.js/)
- [JWT Best Practices](https://tools.ietf.org/html/rfc8725)
