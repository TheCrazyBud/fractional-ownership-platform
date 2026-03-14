'use client';

import { useAccount, useConnect, useDisconnect, useSignMessage } from 'wagmi';
import { useCallback, useEffect, useState } from 'react';
import { api } from '../api';
import { walletStorage } from './storage';
import { WalletHook } from './types';

export function useEthereumWallet(): WalletHook {
  const { address, isConnected, isConnecting } = useAccount();
  const { signMessageAsync } = useSignMessage();
  const { disconnect: ethDisconnect } = useDisconnect();
  const { connect: ethConnect, connectors } = useConnect();
  
  const [state, setState] = useState({
    isAuthenticated: false,
    isAuthenticating: false,
    token: null as string | null,
    error: null as string | null,
  });

  // Restore authentication state on mount
  useEffect(() => {
    if (!address) return;

    const auth = walletStorage.getEthAuth();
    if (auth && auth.address.toLowerCase() === address.toLowerCase()) {
      setState(prev => ({
        ...prev,
        isAuthenticated: true,
        token: auth.token,
        error: null,
      }));
    }
  }, [address]);

  // Clear auth if wallet disconnects
  useEffect(() => {
    if (!isConnected && state.isAuthenticated) {
      walletStorage.clearEthAuth();
      setState({
        isAuthenticated: false,
        isAuthenticating: false,
        token: null,
        error: null,
      });
    }
  }, [isConnected, state.isAuthenticated]);

  const authenticate = useCallback(async (): Promise<boolean> => {
    if (!address) {
      console.error('[Ethereum] Cannot authenticate: wallet not connected');
      setState(prev => ({ ...prev, error: 'Wallet not connected' }));
      return false;
    }

    console.log('[Ethereum] Starting authentication for:', address);
    setState(prev => ({ ...prev, isAuthenticating: true, error: null }));

    try {
      let signature = 'no-signature-testing';
      let message = `Authenticate wallet: ${address}`;

      // Try to get signature if available
      if (signMessageAsync) {
        try {
          console.log('[Ethereum] Requesting signature from wallet...');
          message = `Sign this message to authenticate with Co-Ownership Marketplace.\n\nWallet: ${address}\nTimestamp: ${Date.now()}`;
          signature = await signMessageAsync({ message });
          console.log('[Ethereum] Signature obtained successfully');
        } catch (signError) {
          console.warn('[Ethereum] Signature request failed, using fallback:', signError);
        }
      }

      console.log('[Ethereum] Sending authentication request to backend...');
      const response = await api.auth.authenticateWallet({
        walletAddress: address,
        message,
        signature,
      });

      console.log('[Ethereum] Backend response:', response);

      const { token } = response as { token: string };
      
      if (!token) {
        throw new Error('No token received from backend');
      }

      console.log('[Ethereum] Storing authentication data...');
      walletStorage.setEthAuth(token, address);
      walletStorage.setActiveWallet('ethereum');

      console.log('[Ethereum] Authentication successful!');
      setState({
        isAuthenticated: true,
        isAuthenticating: false,
        token,
        error: null,
      });

      return true;
    } catch (error) {
      console.error('[Ethereum] Authentication error:', error);
      setState({
        isAuthenticated: false,
        isAuthenticating: false,
        token: null,
        error: error instanceof Error ? error.message : 'Authentication failed',
      });
      return false;
    }
  }, [address, signMessageAsync]);

  const disconnect = useCallback(async () => {
    walletStorage.clearEthAuth();
    setState({
      isAuthenticated: false,
      isAuthenticating: false,
      token: null,
      error: null,
    });
    
    if (isConnected) {
      ethDisconnect();
    }
  }, [isConnected, ethDisconnect]);

  const connect = useCallback(async (): Promise<boolean> => {
    try {
      const injectedConnector = connectors.find(c => 
        c.id === 'injected' || 
        c.id === 'metaMask' || 
        c.type === 'injected'
      );

      if (!injectedConnector) {
        setState(prev => ({ ...prev, error: 'No Ethereum wallet found' }));
        return false;
      }

      await ethConnect({ connector: injectedConnector });
      return true;
    } catch (error) {
      console.error('[Ethereum] Connection error:', error);
      setState(prev => ({
        ...prev,
        error: error instanceof Error ? error.message : 'Connection failed',
      }));
      return false;
    }
  }, [connectors, ethConnect]);

  return {
    type: 'ethereum',
    address: address || null,
    isConnected,
    isConnecting,
    isAuthenticated: state.isAuthenticated,
    isAuthenticating: state.isAuthenticating,
    token: state.token,
    error: state.error,
    connect,
    disconnect,
    authenticate,
  };
}
