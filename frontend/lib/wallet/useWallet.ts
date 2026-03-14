'use client';

import { useSolanaWallet } from './useSolanaWallet';
import { useEthereumWallet } from './useEthereumWallet';
import { WalletType } from './types';
import { walletStorage } from './storage';

/**
 * Unified wallet hook that manages both Solana and Ethereum wallets
 * Only one wallet can be active at a time
 */
export function useWallet() {
  const solana = useSolanaWallet();
  const ethereum = useEthereumWallet();

  // Determine active wallet
  const activeWallet: WalletType | null = 
    solana.isConnected ? 'solana' :
    ethereum.isConnected ? 'ethereum' :
    walletStorage.getActiveWallet();

  // Get active wallet state
  const active = activeWallet === 'solana' ? solana : 
                 activeWallet === 'ethereum' ? ethereum : 
                 null;

  return {
    // Active wallet info
    activeWallet,
    address: active?.address || null,
    isConnected: active?.isConnected || false,
    isConnecting: active?.isConnecting || false,
    isAuthenticated: active?.isAuthenticated || false,
    isAuthenticating: active?.isAuthenticating || false,
    token: active?.token || null,
    error: active?.error || null,

    // Actions for active wallet
    authenticate: active?.authenticate || (async () => false),
    disconnect: active?.disconnect || (async () => {}),

    // Individual wallet states (for wallet selector)
    solana,
    ethereum,
  };
}
