// Wallet storage utilities

import { WalletType } from './types';

const STORAGE_KEYS = {
  ACTIVE_WALLET: 'active_wallet_type',
  SOLANA_TOKEN: 'solana_auth_token',
  SOLANA_ADDRESS: 'solana_wallet_address',
  ETH_TOKEN: 'eth_auth_token',
  ETH_ADDRESS: 'eth_wallet_address',
} as const;

// Old keys that need to be cleaned up
// Note: 'auth_token' is NOT in this list because we actively use it for API compatibility
const OLD_STORAGE_KEYS = [
  'wallet_address',
  'eth_auth_token',
  'eth_wallet_address',
  'solana_auth',
  'eth_auth',
  'active_wallet',
];

// Clean up old storage keys on module load
if (typeof window !== 'undefined') {
  OLD_STORAGE_KEYS.forEach(key => {
    if (localStorage.getItem(key)) {
      console.log(`[Storage] Cleaning up old key: ${key}`);
      localStorage.removeItem(key);
    }
  });
}

export const walletStorage = {
  // Active wallet type
  getActiveWallet(): WalletType | null {
    if (typeof window === 'undefined') return null;
    const type = localStorage.getItem(STORAGE_KEYS.ACTIVE_WALLET);
    return type as WalletType | null;
  },

  setActiveWallet(type: WalletType | null): void {
    if (typeof window === 'undefined') return;
    if (type) {
      localStorage.setItem(STORAGE_KEYS.ACTIVE_WALLET, type);
    } else {
      localStorage.removeItem(STORAGE_KEYS.ACTIVE_WALLET);
    }
  },

  // Solana wallet
  getSolanaAuth(): { token: string; address: string } | null {
    if (typeof window === 'undefined') return null;
    const token = localStorage.getItem(STORAGE_KEYS.SOLANA_TOKEN);
    const address = localStorage.getItem(STORAGE_KEYS.SOLANA_ADDRESS);
    if (token && address) return { token, address };
    return null;
  },

  setSolanaAuth(token: string, address: string): void {
    if (typeof window === 'undefined') return;
    localStorage.setItem(STORAGE_KEYS.SOLANA_TOKEN, token);
    localStorage.setItem(STORAGE_KEYS.SOLANA_ADDRESS, address);
    // Also set the token for API calls
    localStorage.setItem('auth_token', token);
    console.log('[Storage] Solana auth saved. Token:', token.substring(0, 20) + '...');
    console.log('[Storage] Verification - auth_token in localStorage:', localStorage.getItem('auth_token')?.substring(0, 20) + '...');
  },

  clearSolanaAuth(): void {
    if (typeof window === 'undefined') return;
    localStorage.removeItem(STORAGE_KEYS.SOLANA_TOKEN);
    localStorage.removeItem(STORAGE_KEYS.SOLANA_ADDRESS);
  },

  // Ethereum wallet
  getEthAuth(): { token: string; address: string } | null {
    if (typeof window === 'undefined') return null;
    const token = localStorage.getItem(STORAGE_KEYS.ETH_TOKEN);
    const address = localStorage.getItem(STORAGE_KEYS.ETH_ADDRESS);
    if (token && address) return { token, address };
    return null;
  },

  setEthAuth(token: string, address: string): void {
    if (typeof window === 'undefined') return;
    localStorage.setItem(STORAGE_KEYS.ETH_TOKEN, token);
    localStorage.setItem(STORAGE_KEYS.ETH_ADDRESS, address);
    // Also set the token for API calls
    localStorage.setItem('auth_token', token);
    console.log('[Storage] Ethereum auth saved. Token:', token.substring(0, 20) + '...');
    console.log('[Storage] Verification - auth_token in localStorage:', localStorage.getItem('auth_token')?.substring(0, 20) + '...');
  },

  clearEthAuth(): void {
    if (typeof window === 'undefined') return;
    localStorage.removeItem(STORAGE_KEYS.ETH_TOKEN);
    localStorage.removeItem(STORAGE_KEYS.ETH_ADDRESS);
  },

  // Clear all wallet data
  clearAll(): void {
    if (typeof window === 'undefined') return;
    Object.values(STORAGE_KEYS).forEach(key => {
      localStorage.removeItem(key);
    });
    // Also clear the auth_token used by API
    localStorage.removeItem('auth_token');
  },
};
