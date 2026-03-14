'use client';

import { useAccount, useSignMessage, useDisconnect } from 'wagmi';
import { useCallback, useEffect, useState } from 'react';
import { api } from './api';

interface AuthState {
  isAuthenticated: boolean;
  token: string | null;
  isLoading: boolean;
  error: string | null;
}

export function useEthereumWalletAuth() {
  const { address, isConnected } = useAccount();
  const { signMessageAsync } = useSignMessage();
  const { disconnect } = useDisconnect();
  
  const [authState, setAuthState] = useState<AuthState>({
    isAuthenticated: false,
    token: null,
    isLoading: false,
    error: null,
  });

  // Check for existing token on mount
  useEffect(() => {
    const token = localStorage.getItem('eth_auth_token');
    const walletAddress = localStorage.getItem('eth_wallet_address');
    
    if (token && walletAddress && address && walletAddress.toLowerCase() === address.toLowerCase()) {
      setAuthState({
        isAuthenticated: true,
        token,
        isLoading: false,
        error: null,
      });
    }
  }, [address]);

  // Authenticate with wallet signature
  const authenticate = useCallback(async () => {
    if (!address || !signMessageAsync) {
      setAuthState(prev => ({
        ...prev,
        error: 'Wallet not connected or does not support message signing',
      }));
      return false;
    }

    setAuthState(prev => ({ ...prev, isLoading: true, error: null }));

    try {
      // Create a message to sign
      const message = `Sign this message to authenticate with Co-Ownership Marketplace.\n\nWallet: ${address}\nTimestamp: ${Date.now()}`;
      
      // Request signature from wallet
      const signature = await signMessageAsync({ message });

      // Send authentication request to backend
      const response = await api.auth.authenticateWallet({
        walletAddress: address,
        message,
        signature,
      });

      const { token } = response as { token: string };

      // Store token and wallet address
      localStorage.setItem('eth_auth_token', token);
      localStorage.setItem('eth_wallet_address', address);

      setAuthState({
        isAuthenticated: true,
        token,
        isLoading: false,
        error: null,
      });

      return true;
    } catch (error) {
      console.error('Ethereum authentication error:', error);
      setAuthState({
        isAuthenticated: false,
        token: null,
        isLoading: false,
        error: error instanceof Error ? error.message : 'Authentication failed',
      });
      return false;
    }
  }, [address, signMessageAsync]);

  // Logout function
  const logout = useCallback(async () => {
    localStorage.removeItem('eth_auth_token');
    localStorage.removeItem('eth_wallet_address');
    setAuthState({
      isAuthenticated: false,
      token: null,
      isLoading: false,
      error: null,
    });
    
    // Disconnect wallet
    if (isConnected) {
      disconnect();
    }
  }, [isConnected, disconnect]);

  // Note: Auto-authentication removed to prevent infinite loops
  // Users should manually authenticate after connecting

  return {
    ...authState,
    authenticate,
    logout,
    walletAddress: address || null,
  };
}
