'use client';

import { useWallet } from '@solana/wallet-adapter-react';
import { useCallback, useEffect, useState } from 'react';
import bs58 from 'bs58';
import { api } from './api';

interface AuthState {
  isAuthenticated: boolean;
  token: string | null;
  isLoading: boolean;
  error: string | null;
}

export function useWalletAuth() {
  const { publicKey, signMessage, connected, disconnect } = useWallet();
  const [authState, setAuthState] = useState<AuthState>({
    isAuthenticated: false,
    token: null,
    isLoading: false,
    error: null,
  });

  // Check for existing token on mount and when wallet connects
  useEffect(() => {
    const token = localStorage.getItem('auth_token');
    const walletAddress = localStorage.getItem('wallet_address');
    
    console.log('[useWalletAuth] Checking auth state:', {
      hasToken: !!token,
      storedAddress: walletAddress,
      currentAddress: publicKey?.toBase58(),
      connected,
    });
    
    if (token && walletAddress && publicKey && walletAddress === publicKey.toBase58()) {
      console.log('[useWalletAuth] Restoring authenticated state');
      setAuthState({
        isAuthenticated: true,
        token,
        isLoading: false,
        error: null,
      });
    } else if (!publicKey && token) {
      // Wallet disconnected but token exists - clear it
      console.log('[useWalletAuth] Wallet disconnected, clearing token');
      localStorage.removeItem('auth_token');
      localStorage.removeItem('wallet_address');
      setAuthState({
        isAuthenticated: false,
        token: null,
        isLoading: false,
        error: null,
      });
    }
  }, [publicKey, connected]);

  // Authenticate with wallet signature (with fallback for testing)
  const authenticate = useCallback(async () => {
    console.log('[useWalletAuth] authenticate() called');
    
    if (!publicKey) {
      console.log('[useWalletAuth] Cannot authenticate - wallet not connected');
      setAuthState(prev => ({
        ...prev,
        error: 'Wallet not connected',
      }));
      return false;
    }

    console.log('[useWalletAuth] Starting authentication for:', publicKey.toBase58());
    console.log('[useWalletAuth] signMessage available:', !!signMessage);
    setAuthState(prev => ({ ...prev, isLoading: true, error: null }));

    try {
      let signature = 'no-signature-testing';
      let message = `Authenticate wallet: ${publicKey.toBase58()}`;

      // Try to get signature if wallet supports it
      if (signMessage) {
        try {
          console.log('[useWalletAuth] Wallet supports signMessage, requesting signature...');
          message = `Sign this message to authenticate with Co-Ownership Marketplace.\n\nWallet: ${publicKey.toBase58()}\nTimestamp: ${Date.now()}`;
          const encodedMessage = new TextEncoder().encode(message);
          
          console.log('[useWalletAuth] Waiting for user to sign message in wallet popup...');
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

      console.log('[useWalletAuth] Sending authentication request to backend...');
      // Send authentication request to backend
      const response = await api.auth.authenticateWallet({
        walletAddress: publicKey.toBase58(),
        message,
        signature,
      });

      const { token } = response as { token: string };
      console.log('[useWalletAuth] Token received from backend');

      // Store token and wallet address
      localStorage.setItem('auth_token', token);
      localStorage.setItem('wallet_address', publicKey.toBase58());
      console.log('[useWalletAuth] Token stored in localStorage');

      setAuthState({
        isAuthenticated: true,
        token,
        isLoading: false,
        error: null,
      });

      console.log('[useWalletAuth] Authentication successful!');
      return true;
    } catch (error) {
      console.error('[useWalletAuth] Authentication error:', error);
      setAuthState({
        isAuthenticated: false,
        token: null,
        isLoading: false,
        error: error instanceof Error ? error.message : 'Authentication failed',
      });
      return false;
    }
  }, [publicKey, signMessage]);

  // Logout function
  const logout = useCallback(async () => {
    localStorage.removeItem('auth_token');
    localStorage.removeItem('wallet_address');
    setAuthState({
      isAuthenticated: false,
      token: null,
      isLoading: false,
      error: null,
    });
    
    // Disconnect wallet
    if (connected) {
      await disconnect();
    }
  }, [connected, disconnect]);

  // Note: Auto-authentication removed to prevent infinite loops
  // Users should manually authenticate after connecting

  return {
    ...authState,
    authenticate,
    logout,
    walletAddress: publicKey?.toBase58() || null,
  };
}
