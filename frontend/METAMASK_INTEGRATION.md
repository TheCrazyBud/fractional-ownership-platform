# MetaMask & Ethereum Wallet Integration

## Overview

The Co-Ownership Marketplace now supports both **Solana** and **Ethereum** wallets, allowing users to connect with MetaMask and other Ethereum-compatible wallets alongside existing Solana wallet support.

## Features

### Multi-Chain Wallet Support
- **Solana Wallets**: Phantom, Solflare, Torus, Ledger
- **Ethereum Wallets**: MetaMask, WalletConnect, and any injected Ethereum provider

### Wallet Selection UI
Users can choose their preferred blockchain when connecting:
- Visual wallet selector modal
- Clear indication of wallet type (Solana vs Ethereum)
- Seamless switching between wallet types

### Authentication Flow
1. User clicks "Connect Wallet"
2. Selects blockchain type (Solana or Ethereum)
3. Connects wallet through respective provider
4. Signs authentication message
5. Receives JWT token for API access

## Technical Implementation

### Dependencies
```json
{
  "wagmi": "^2.x",
  "viem": "^2.x",
  "@tanstack/react-query": "^5.x"
}
```

### Components

#### `EthereumWalletProvider.tsx`
Wraps the application with Wagmi and React Query providers for Ethereum wallet functionality.

```typescript
import { EthereumWalletProvider } from './components/EthereumWalletProvider';
```

#### `WalletProvider.tsx`
Updated to support both Solana and Ethereum wallets by nesting providers.

#### `WalletSelector.tsx`
New component providing a user-friendly interface to choose between Solana and Ethereum wallets.

#### `WalletConnectionStatus.tsx`
Updated to display connection status for both wallet types with appropriate branding.

### Hooks

#### `useEthereumWalletAuth.ts`
Handles Ethereum wallet authentication:
- Connects to MetaMask/Ethereum wallets
- Signs authentication messages
- Manages JWT tokens
- Handles logout

```typescript
const { isAuthenticated, walletAddress, authenticate, logout } = useEthereumWalletAuth();
```

#### `useWalletAuth.ts`
Existing hook for Solana wallet authentication (unchanged).

### Navigation Updates

The Navigation component now:
- Detects which wallet type is connected
- Displays wallet type indicator (Solana/Ethereum)
- Shows appropriate wallet address
- Provides unified disconnect functionality

## Backend Compatibility

The backend already supports multiple blockchain addresses through the `wallet_addresses` table:

```sql
CREATE TABLE wallet_addresses (
    id UUID PRIMARY KEY,
    user_id UUID REFERENCES users(id),
    address VARCHAR(255) NOT NULL,
    chain VARCHAR(50) NOT NULL,  -- 'SOLANA', 'ETHEREUM', 'BITCOIN'
    verified BOOLEAN DEFAULT FALSE,
    added_at TIMESTAMP NOT NULL
);
```

### API Endpoints

#### Authenticate Wallet
```
POST /api/auth/wallet
{
  "walletAddress": "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb",
  "message": "Sign this message to authenticate...",
  "signature": "0x..."
}
```

#### Add Wallet Address
```
POST /api/users/:id/wallets
{
  "address": "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb",
  "chain": "ETHEREUM",
  "signature": "0x..."
}
```

## Environment Variables

### Optional: WalletConnect Project ID
```env
NEXT_PUBLIC_WALLETCONNECT_PROJECT_ID=your_project_id_here
```

Get a project ID from [WalletConnect Cloud](https://cloud.walletconnect.com/)

### Ethereum Network Configuration
The app supports both Mainnet and Sepolia testnet. Configure in `EthereumWalletProvider.tsx`:

```typescript
chains: [mainnet, sepolia]
```

## User Experience

### Wallet Selection Flow
1. User clicks "Connect Wallet" button
2. Modal appears with two options:
   - **Solana Wallets** (purple gradient)
   - **Ethereum Wallets** (blue gradient)
3. User selects preferred blockchain
4. Wallet connection modal opens
5. User approves connection in wallet
6. Authentication message is signed
7. User is authenticated and can use the platform

### Visual Indicators
- Green dot: Wallet connected and authenticated
- Wallet type label: "Solana" or "Ethereum"
- Shortened address display: `0x74...bEb`
- KYC status badge (if applicable)

## Testing

### Test with MetaMask
1. Install MetaMask browser extension
2. Create or import an Ethereum wallet
3. Visit the platform at `http://localhost:3000`
4. Click "Connect Wallet"
5. Select "Ethereum Wallets"
6. Approve connection in MetaMask
7. Sign authentication message
8. Verify connection status in navigation bar

### Test with Phantom (Solana)
1. Install Phantom browser extension
2. Create or import a Solana wallet
3. Visit the platform
4. Click "Connect Wallet"
5. Select "Solana Wallets"
6. Choose Phantom from wallet list
7. Approve connection and sign message

## Multi-Chain Payments

The platform already supports multi-chain payments:
- **Bitcoin**: BTC payments
- **Ethereum**: ETH and ERC-20 tokens
- **Solana**: SOL and SPL tokens

Users can connect with their preferred wallet and make payments on their chosen blockchain.

## Security Considerations

### Message Signing
- Each authentication requires a fresh signature
- Messages include timestamp to prevent replay attacks
- Signatures are verified on the backend

### Token Storage
- JWT tokens stored separately for each wallet type
- `eth_auth_token` for Ethereum wallets
- `auth_token` for Solana wallets
- Tokens cleared on logout

### Wallet Verification
- Signature verification proves wallet ownership
- Backend validates signatures before issuing tokens
- Wallet addresses stored with chain identifier

## Future Enhancements

### Planned Features
- [ ] Support for additional Ethereum wallets (Coinbase Wallet, Rainbow)
- [ ] Multi-wallet connection (connect both Solana and Ethereum simultaneously)
- [ ] Wallet switching without disconnecting
- [ ] ENS name resolution for Ethereum addresses
- [ ] Solana Name Service (SNS) support
- [ ] Hardware wallet support for Ethereum (Ledger, Trezor)

### Network Support
- [ ] Polygon/Matic support
- [ ] Arbitrum support
- [ ] Optimism support
- [ ] Base support

## Troubleshooting

### MetaMask Not Detected
- Ensure MetaMask extension is installed
- Refresh the page after installing
- Check browser console for errors

### Connection Fails
- Verify MetaMask is unlocked
- Check network connection
- Try disconnecting and reconnecting
- Clear browser cache and localStorage

### Authentication Fails
- Ensure you're signing the correct message
- Check that wallet has sufficient gas for signing (free operation)
- Verify backend is running and accessible

### Wrong Network
- MetaMask may be on wrong network
- Switch to Mainnet or Sepolia in MetaMask
- Platform will work with configured networks

## Support

For issues or questions:
1. Check browser console for error messages
2. Verify wallet extension is up to date
3. Test with a different wallet
4. Contact support with error details

## Resources

- [Wagmi Documentation](https://wagmi.sh/)
- [MetaMask Documentation](https://docs.metamask.io/)
- [WalletConnect Documentation](https://docs.walletconnect.com/)
- [Viem Documentation](https://viem.sh/)
