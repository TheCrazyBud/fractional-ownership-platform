'use client';

import { useWallet } from '@solana/wallet-adapter-react';
import { useCallback, useEffect, useState } from 'react';
import bs58 from 'bs58';
import { api } from '../api';
import { walletStorage } from './storage';
import { WalletHook } from './types';

export function useSolanaWallet(): WalletHook {
  const { publicKey, signMessage, connected, disconnect: solanaDisconnect, connecting } = useWallet();
  
  const [state, setState] = useState({
    isAuthenticated: false,
    isAuthenticating: false,
    token: null as string | null,
    error: null as string | null,
  });

  // Restore authentication state on mount
  useEffect(() => {
    if (!publicKey) return;

    const auth = walletStorage.getSolanaAuth();
    if (auth && auth.address === publicKey.toBase58()) {
      setState(prev => ({
        ...prev,
        isAuthenticated: true,
        token: auth.token,
        error: null,
      }));
    }
  }, [publicKey]);

  // Clear auth if wallet disconnects
  useEffect(() => {
    if (!connected && state.isAuthenticated) {
      walletStorage.clearSolanaAuth();
      setState({
        isAuthenticated: false,
        isAuthenticating: false,
        token: null,
        error: null,
      });
    }
  }, [connected, state.isAuthenticated]);

  const authenticate = useCallback(async (): Promise<boolean> => {
    if (!publicKey) {
      console.error('[Solana] Cannot authenticate: wallet not connected');
      setState(prev => ({ ...prev, error: 'Wallet not connected' }));
      return false;
    }

    console.log('[Solana] Starting authentication for:', publicKey.toBase58());
    setState(prev => ({ ...prev, isAuthenticating: true, error: null }));

    try {
      let signature = 'no-signature-testing';
      let message = `Authenticate wallet: ${publicKey.toBase58()}`;

      // Try to get signature if wallet supports it
      if (signMessage) {
        try {
          console.log('[Solana] Requesting signature from wallet...');
          message = `Sign this message to authenticate with Co-Ownership Marketplace.\n\nWallet: ${publicKey.toBase58()}\nTimestamp: ${Date.now()}`;
          const encodedMessage = new TextEncoder().encode(message);
          const signatureBytes = await signMessage(encodedMessage);
          signature = bs58.encode(signatureBytes);
          console.log('[Solana] Signature obtained successfully');
        } catch (signError) {
          console.warn('[Solana] Signature request failed, using fallback:', signError);
        }
      }

      console.log('[Solana] Sending authentication request to backend...');
      const response = await api.auth.authenticateWallet({
        walletAddress: publicKey.toBase58(),
        message,
        signature,
      });

      console.log('[Solana] Backend response:', response);

      const { token } = response as { token: string };
      
      if (!token) {
        throw new Error('No token received from backend');
      }

      console.log('[Solana] Storing authentication data...');
      walletStorage.setSolanaAuth(token, publicKey.toBase58());
      walletStorage.setActiveWallet('solana');

      console.log('[Solana] Authentication successful!');
      setState({
        isAuthenticated: true,
        isAuthenticating: false,
        token,
        error: null,
      });

      return true;
    } catch (error) {
      console.error('[Solana] Authentication error:', error);
      setState({
        isAuthenticated: false,
        isAuthenticating: false,
        token: null,
        error: error instanceof Error ? error.message : 'Authentication failed',
      });
      return false;
    }
  }, [publicKey, signMessage]);

  const disconnect = useCallback(async () => {
    walletStorage.clearSolanaAuth();
    setState({
      isAuthenticated: false,
      isAuthenticating: false,
      token: null,
      error: null,
    });
    
    if (connected) {
      await solanaDisconnect();
    }
  }, [connected, solanaDisconnect]);

  const connect = useCallback(async (): Promise<boolean> => {
    // Connection is handled by Solana wallet adapter modal
    // This is just a placeholder for interface consistency
    return connected;
  }, [connected]);

  return {
    type: 'solana',
    address: publicKey?.toBase58() || null,
    isConnected: connected,
    isConnecting: connecting,
    isAuthenticated: state.isAuthenticated,
    isAuthenticating: state.isAuthenticating,
    token: state.token,
    error: state.error,
    connect,
    disconnect,
    authenticate,
  };
}
