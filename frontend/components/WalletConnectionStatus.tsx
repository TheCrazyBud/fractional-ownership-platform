'use client';

import { useWallet } from '@solana/wallet-adapter-react';
import { useAccount } from 'wagmi';
import { useWalletAuth } from '@/lib/useWalletAuth';
import { useEthereumWalletAuth } from '@/lib/useEthereumWalletAuth';
import { useEffect, useState, useRef } from 'react';
import { walletStateManager } from '@/lib/walletState';

export default function WalletConnectionStatus() {
  // Solana wallet
  const { connected: solanaConnected, connecting: solanaConnecting } = useWallet();
  const { isAuthenticated: solanaAuth, isLoading: solanaLoading, error: solanaError, authenticate: solanaAuthenticate } = useWalletAuth();
  
  // Ethereum wallet
  const { isConnected: ethConnected, isConnecting: ethConnecting } = useAccount();
  const { isAuthenticated: ethAuth, isLoading: ethLoading, error: ethError, authenticate: ethAuthenticate } = useEthereumWalletAuth();
  
  const [walletType, setWalletType] = useState<'solana' | 'ethereum' | null>(null);
  const hasTriggeredAuth = useRef(false);

  // Determine which wallet is active and update global state
  useEffect(() => {
    if (solanaConnected && !ethConnected) {
      setWalletType('solana');
      walletStateManager.setActiveWallet('solana');
      hasTriggeredAuth.current = false;
    } else if (ethConnected && !solanaConnected) {
      setWalletType('ethereum');
      walletStateManager.setActiveWallet('ethereum');
      hasTriggeredAuth.current = false;
    } else if (!solanaConnected && !ethConnected) {
      setWalletType(null);
      walletStateManager.setActiveWallet(null);
      hasTriggeredAuth.current = false;
    }
    // If both are connected, prioritize the one that was set first (walletType)
  }, [solanaConnected, ethConnected]);

  // Automatic authentication disabled
  // useEffect(() => {
  //   if (hasTriggeredAuth.current) return;

  //   // Only authenticate for the active wallet type
  //   // Prioritize the wallet that was connected first (based on walletType state)
  //   if (walletType === 'solana' && solanaConnected && !solanaAuth && !solanaLoading) {
  //     hasTriggeredAuth.current = true;
  //     const timer = setTimeout(() => {
  //       solanaAuthenticate();
  //     }, 500);
  //     return () => clearTimeout(timer);
  //   } else if (walletType === 'ethereum' && ethConnected && !ethAuth && !ethLoading) {
  //     hasTriggeredAuth.current = true;
  //     const timer = setTimeout(() => {
  //       ethAuthenticate();
  //     }, 500);
  //     return () => clearTimeout(timer);
  //   }
  // }, [walletType, solanaConnected, solanaAuth, solanaLoading, ethConnected, ethAuth, ethLoading, solanaAuthenticate, ethAuthenticate]);

  const connected = solanaConnected || ethConnected;
  const connecting = solanaConnecting || ethConnecting;
  const isAuthenticated = solanaAuth || ethAuth;
  const isLoading = solanaLoading || ethLoading;
  const error = solanaError || ethError;
  const authenticate = walletType === 'solana' ? solanaAuthenticate : ethAuthenticate;
  const walletName = walletType === 'solana' ? 'Solana' : 'Ethereum';

  if (!connected && !connecting) {
    return null;
  }

  if (connecting) {
    return (
      <div className="fixed bottom-4 right-4 bg-blue-50 border border-blue-200 rounded-lg p-4 shadow-lg max-w-sm">
        <div className="flex items-center space-x-3">
          <div className="animate-spin rounded-full h-5 w-5 border-b-2 border-blue-600"></div>
          <div>
            <p className="text-sm font-medium text-blue-900">Connecting {walletName} wallet...</p>
            <p className="text-xs text-blue-700">Please approve the connection in your wallet</p>
          </div>
        </div>
      </div>
    );
  }

  if (connected && isLoading) {
    return (
      <div className="fixed bottom-4 right-4 bg-blue-50 border border-blue-200 rounded-lg p-4 shadow-lg max-w-sm">
        <div className="flex items-center space-x-3">
          <div className="animate-spin rounded-full h-5 w-5 border-b-2 border-blue-600"></div>
          <div>
            <p className="text-sm font-medium text-blue-900">Authenticating...</p>
            <p className="text-xs text-blue-700">Please sign the message in your {walletName} wallet</p>
          </div>
        </div>
      </div>
    );
  }

  if (connected && isAuthenticated) {
    return (
      <div className="fixed bottom-4 right-4 bg-green-50 border border-green-200 rounded-lg p-4 shadow-lg max-w-sm animate-fade-in">
        <div className="flex items-center space-x-3">
          <div className="flex-shrink-0">
            <svg className="h-5 w-5 text-green-600" fill="currentColor" viewBox="0 0 20 20">
              <path fillRule="evenodd" d="M10 18a8 8 0 100-16 8 8 0 000 16zm3.707-9.293a1 1 0 00-1.414-1.414L9 10.586 7.707 9.293a1 1 0 00-1.414 1.414l2 2a1 1 0 001.414 0l4-4z" clipRule="evenodd" />
            </svg>
          </div>
          <div>
            <p className="text-sm font-medium text-green-900">{walletName} wallet connected!</p>
            <p className="text-xs text-green-700">You're ready to use the platform</p>
          </div>
        </div>
      </div>
    );
  }

  if (error) {
    return (
      <div className="fixed bottom-4 right-4 bg-red-50 border border-red-200 rounded-lg p-4 shadow-lg max-w-sm">
        <div className="flex items-center space-x-3">
          <div className="flex-shrink-0">
            <svg className="h-5 w-5 text-red-600" fill="currentColor" viewBox="0 0 20 20">
              <path fillRule="evenodd" d="M10 18a8 8 0 100-16 8 8 0 000 16zM8.707 7.293a1 1 0 00-1.414 1.414L8.586 10l-1.293 1.293a1 1 0 101.414 1.414L10 11.414l1.293 1.293a1 1 0 001.414-1.414L11.414 10l1.293-1.293a1 1 0 00-1.414-1.414L10 8.586 8.707 7.293z" clipRule="evenodd" />
            </svg>
          </div>
          <div>
            <p className="text-sm font-medium text-red-900">Authentication failed</p>
            <p className="text-xs text-red-700">{error}</p>
            <button
              onClick={() => {
                hasTriggeredAuth.current = false;
                authenticate();
              }}
              className="mt-2 text-xs text-red-600 hover:text-red-800 font-medium"
            >
              Try again
            </button>
          </div>
        </div>
      </div>
    );
  }

  return null;
}
