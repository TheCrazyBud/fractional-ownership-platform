# Wallet System V2 - Complete Rebuild

## Overview

This is a complete rebuild of the wallet connection system from scratch. The new system is cleaner, more maintainable, and fixes all previous issues.

## Architecture

### Core Modules

```
frontend/lib/wallet/
├── types.ts              # TypeScript types and interfaces
├── storage.ts            # LocalStorage management
├── useSolanaWallet.ts    # Solana wallet hook
├── useEthereumWallet.ts  # Ethereum wallet hook
├── useWallet.ts          # Unified wallet hook
└── index.ts              # Public exports

frontend/components/wallet/
├── WalletButton.tsx      # Connect/disconnect button
├── WalletStatus.tsx      # Status notifications
└── index.ts              # Public exports
```

### Key Features

1. **Dual Chain Support**
   - Solana (Phantom, Solflare, Torus, Ledger)
   - Ethereum (MetaMask, WalletConnect)

2. **Single Active Wallet**
   - Only one wallet can be connected at a time
   - Automatic conflict prevention
   - Clean wallet switching

3. **Authentication Flow**
   - Automatic authentication after connection
   - Signature-based auth with fallback
   - Token persistence in localStorage

4. **State Management**
   - Persistent authentication across page reloads
   - Automatic cleanup on disconnect
   - Separate storage for each chain

5. **Error Handling**
   - Clear error messages
   - Retry functionality
   - Graceful fallbacks

## Usage

### Basic Usage

```typescript
import { useWallet } from '@/lib/wallet';

function MyComponent() {
  const { 
    activeWallet,      // 'solana' | 'ethereum' | null
    address,           // Wallet address
    isConnected,       // Connection status
    isAuthenticated,   // Auth status
    token,             // JWT token
    authenticate,      // Manual auth function
    disconnect,        // Disconnect function
  } = useWallet();

  return (
    <div>
      {isConnected ? (
        <p>Connected: {address}</p>
      ) : (
        <p>Not connected</p>
      )}
    </div>
  );
}
```

### Individual Wallet Hooks

```typescript
import { useSolanaWallet, useEthereumWallet } from '@/lib/wallet';

function WalletSelector() {
  const solana = useSolanaWallet();
  const ethereum = useEthereumWallet();

  return (
    <div>
      <div>Solana: {solana.isConnected ? 'Connected' : 'Disconnected'}</div>
      <div>Ethereum: {ethereum.isConnected ? 'Connected' : 'Disconnected'}</div>
    </div>
  );
}
```

### Components

```typescript
import { WalletButton, WalletStatus } from '@/components/wallet';

function Layout() {
  return (
    <div>
      <nav>
        <WalletButton />
      </nav>
      <WalletStatus />
    </div>
  );
}
```

## Migration Guide

### Step 1: Update Imports

**Old:**
```typescript
import { useWalletAuth } from '@/lib/useWalletAuth';
import { useEthereumWalletAuth } from '@/lib/useEthereumWalletAuth';
import WalletConnectionStatus from '@/components/WalletConnectionStatus';
```

**New:**
```typescript
import { useWallet } from '@/lib/wallet';
import { WalletButton, WalletStatus } from '@/components/wallet';
```

### Step 2: Update Hook Usage

**Old:**
```typescript
const { isAuthenticated, token, authenticate } = useWalletAuth();
```

**New:**
```typescript
const { isAuthenticated, token, authenticate } = useWallet();
```

### Step 3: Update Components

**Old:**
```typescript
<WalletSelector />
<WalletConnectionStatus />
```

**New:**
```typescript
<WalletButton />
<WalletStatus />
```

### Step 4: Update Navigation

Replace the old wallet selector in `Navigation.tsx`:

```typescript
import { WalletButton } from '@/components/wallet';

// Replace old wallet connection code with:
<WalletButton />
```

### Step 5: Update Layout

Replace the old status component in `layout.tsx`:

```typescript
import { WalletStatus } from '@/components/wallet';

// Replace old WalletConnectionStatus with:
<WalletStatus />
```

## Storage Keys

The system uses the following localStorage keys:

- `active_wallet_type` - Currently active wallet ('solana' | 'ethereum')
- `solana_auth_token` - Solana JWT token
- `solana_wallet_address` - Solana wallet address
- `eth_auth_token` - Ethereum JWT token
- `eth_wallet_address` - Ethereum wallet address

## API Integration

The system expects the backend to have:

```
POST /api/auth/wallet
Request: {
  walletAddress: string,
  message: string,
  signature: string
}
Response: {
  token: string
}
```

## Testing

### Manual Testing Checklist

1. **Solana Wallet**
   - [ ] Connect Phantom wallet
   - [ ] Sign authentication message
   - [ ] Verify green success banner
   - [ ] Refresh page - should stay authenticated
   - [ ] Disconnect wallet
   - [ ] Verify localStorage cleared

2. **Ethereum Wallet**
   - [ ] Connect MetaMask
   - [ ] Sign authentication message
   - [ ] Verify green success banner
   - [ ] Refresh page - should stay authenticated
   - [ ] Disconnect wallet
   - [ ] Verify localStorage cleared

3. **Wallet Switching**
   - [ ] Connect Solana wallet
   - [ ] Disconnect
   - [ ] Connect Ethereum wallet
   - [ ] Verify no conflicts
   - [ ] Check only one wallet active

4. **Error Handling**
   - [ ] Reject signature request
   - [ ] Verify error message
   - [ ] Click "Try again"
   - [ ] Verify retry works

5. **Persistence**
   - [ ] Connect and authenticate
   - [ ] Refresh page
   - [ ] Verify still authenticated
   - [ ] Close and reopen browser
   - [ ] Verify still authenticated

## Troubleshooting

### Wallet not connecting

1. Check browser console for errors
2. Verify wallet extension is installed
3. Try refreshing the page
4. Clear localStorage and try again

### Authentication stuck

1. Check browser console logs
2. Verify backend is running
3. Check network tab for API calls
4. Try disconnecting and reconnecting

### Token not persisting

1. Check localStorage in dev tools
2. Verify wallet address matches
3. Clear all wallet data and reconnect

### Multiple wallets conflicting

1. Disconnect all wallets
2. Clear localStorage
3. Refresh page
4. Connect one wallet at a time

## Benefits Over Old System

1. **Cleaner Code**
   - Modular architecture
   - Clear separation of concerns
   - Easy to test and maintain

2. **Better State Management**
   - Single source of truth
   - Predictable state updates
   - No race conditions

3. **Improved UX**
   - Faster connection
   - Clearer status messages
   - Better error handling

4. **Easier Debugging**
   - Comprehensive logging
   - Clear error messages
   - Isolated components

5. **Future-Proof**
   - Easy to add new chains
   - Extensible architecture
   - Well-documented

## Next Steps

1. Update `Navigation.tsx` to use `WalletButton`
2. Update `layout.tsx` to use `WalletStatus`
3. Remove old wallet files:
   - `frontend/lib/useWalletAuth.ts`
   - `frontend/lib/useEthereumWalletAuth.ts`
   - `frontend/lib/walletState.ts`
   - `frontend/components/WalletConnectionStatus.tsx`
   - `frontend/components/WalletSelector.tsx`
4. Test thoroughly
5. Deploy

## Support

If you encounter issues:
1. Check browser console
2. Review this documentation
3. Check localStorage state
4. Verify backend is running
5. Test with different wallets

---

**Status:** ✅ Ready for integration
**Version:** 2.0.0
**Last Updated:** 2026-02-23
