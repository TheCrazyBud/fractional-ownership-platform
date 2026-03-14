'use client';

import { useState, useEffect } from 'react';
import { useWalletModal } from '@solana/wallet-adapter-react-ui';
import { useConnect } from 'wagmi';

export default function WalletSelector() {
  const [showSelector, setShowSelector] = useState(false);
  const [hasEthereumWallet, setHasEthereumWallet] = useState(false);
  const [hasSolanaWallet, setHasSolanaWallet] = useState(false);
  const { setVisible: setSolanaModalVisible } = useWalletModal();
  const { connectors, connect } = useConnect();

  // Detect available wallets on mount
  useEffect(() => {
    // Check for Ethereum wallets (MetaMask, etc.)
    const checkEthereumWallet = () => {
      if (typeof window !== 'undefined') {
        const hasEth = !!(window as any).ethereum;
        setHasEthereumWallet(hasEth);
        console.log('Ethereum wallet detected:', hasEth, 'window.ethereum:', (window as any).ethereum);
      }
    };

    // Check for Solana wallets (Phantom, etc.)
    const checkSolanaWallet = () => {
      if (typeof window !== 'undefined') {
        const hasSol = !!(window as any).solana || !!(window as any).phantom;
        setHasSolanaWallet(hasSol);
        console.log('Solana wallet detected:', hasSol);
      }
    };

    // Initial check
    checkEthereumWallet();
    checkSolanaWallet();

    // Log available connectors
    console.log('Available wagmi connectors:', connectors.map(c => ({ 
      id: c.id, 
      name: c.name, 
      type: c.type 
    })));

    // Retry multiple times to catch late-loading extensions
    const timers: NodeJS.Timeout[] = [];
    
    // Check after 500ms
    timers.push(setTimeout(() => {
      checkEthereumWallet();
      checkSolanaWallet();
    }, 500));
    
    // Check after 1000ms
    timers.push(setTimeout(() => {
      checkEthereumWallet();
      checkSolanaWallet();
    }, 1000));
    
    // Check after 2000ms
    timers.push(setTimeout(() => {
      checkEthereumWallet();
      checkSolanaWallet();
    }, 2000));

    return () => timers.forEach(timer => clearTimeout(timer));
  }, [connectors]);

  const handleSolanaConnect = () => {
    setSolanaModalVisible(true);
    setShowSelector(false);
  };

  const handleEthereumConnect = async () => {
    try {
      // Check if Ethereum provider is available
      if (typeof window !== 'undefined' && !(window as any).ethereum) {
        alert('No Ethereum wallet detected. Please install MetaMask or another Ethereum wallet extension and refresh the page.');
        window.open('https://metamask.io/download/', '_blank');
        return;
      }

      // Find injected connector (MetaMask, Coinbase Wallet, etc.)
      // Try multiple possible connector IDs
      const injectedConnector = connectors.find(c => 
        c.id === 'injected' || 
        c.id === 'metaMask' || 
        c.type === 'injected' ||
        c.name?.toLowerCase().includes('injected') ||
        c.name?.toLowerCase().includes('metamask')
      );
      
      if (!injectedConnector) {
        console.error('Available connectors:', connectors.map(c => ({ id: c.id, name: c.name, type: c.type })));
        
        // If we have connectors but can't find the right one, try the first one
        if (connectors.length > 0) {
          console.log('Attempting to use first available connector:', connectors[0]);
          setShowSelector(false);
          await connect({ connector: connectors[0] });
          return;
        }
        
        alert('No Ethereum wallet connector available. Please refresh the page and try again.');
        return;
      }

      setShowSelector(false);
      
      // Try to connect - wagmi will handle provider detection
      // The injected connector will automatically detect MetaMask, Coinbase Wallet, etc.
      await connect({ connector: injectedConnector });
    } catch (error: any) {
      console.error('Ethereum wallet connection error:', error);
      
      // Check if it's a user rejection
      if (error?.message?.includes('User rejected') || error?.code === 4001) {
        alert('Connection cancelled. Please try again when ready.');
        return;
      }
      
      // Check if no provider is available
      if (error?.message?.includes('Connector not found') || 
          error?.message?.includes('No provider')) {
        alert('No Ethereum wallet detected. Please install MetaMask or another Ethereum wallet extension and refresh the page.');
        window.open('https://metamask.io/download/', '_blank');
        return;
      }
      
      alert('Failed to connect to Ethereum wallet. Please try again.');
    }
  };

  return (
    <>
      <button
        onClick={() => setShowSelector(true)}
        className="bg-gradient-to-r from-purple-600 to-blue-600 text-white px-6 py-2 rounded-lg hover:from-purple-700 hover:to-blue-700 transition-all duration-200 font-medium shadow-lg"
      >
        Connect Wallet
      </button>

      {showSelector && (
        <div className="fixed inset-0 bg-black bg-opacity-50 flex items-center justify-center z-50">
          <div className="bg-white rounded-xl p-6 max-w-md w-full mx-4 shadow-2xl">
            <div className="flex justify-between items-center mb-6">
              <h2 className="text-2xl font-bold text-gray-900">Select Wallet Type</h2>
              <button
                onClick={() => setShowSelector(false)}
                className="text-gray-400 hover:text-gray-600 transition-colors"
              >
                <svg className="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M6 18L18 6M6 6l12 12" />
                </svg>
              </button>
            </div>

            <div className="space-y-4">
              {/* Solana Wallets */}
              <button
                onClick={handleSolanaConnect}
                className="w-full flex items-center justify-between p-4 border-2 border-gray-200 rounded-lg hover:border-purple-500 hover:bg-purple-50 transition-all duration-200 group"
              >
                <div className="flex items-center space-x-4">
                  <div className="w-12 h-12 bg-gradient-to-br from-purple-500 to-pink-500 rounded-lg flex items-center justify-center">
                    <svg className="w-8 h-8 text-white" fill="currentColor" viewBox="0 0 24 24">
                      <path d="M20.3 7.7l-2-2c-.4-.4-1-.4-1.4 0L12 10.6 7.1 5.7c-.4-.4-1-.4-1.4 0l-2 2c-.4.4-.4 1 0 1.4L8.6 14l-4.9 4.9c-.4.4-.4 1 0 1.4l2 2c.4.4 1 .4 1.4 0L12 17.4l4.9 4.9c.4.4 1 .4 1.4 0l2-2c.4-.4.4-1 0-1.4L15.4 14l4.9-4.9c.4-.4.4-1 0-1.4z"/>
                    </svg>
                  </div>
                  <div className="text-left">
                    <h3 className="font-semibold text-gray-900 group-hover:text-purple-600">Solana Wallets</h3>
                    <p className="text-sm text-gray-500">Phantom, Solflare, Torus, Ledger</p>
                    {hasSolanaWallet && (
                      <p className="text-xs text-green-600 mt-1">✓ Wallet detected</p>
                    )}
                  </div>
                </div>
                <svg className="w-6 h-6 text-gray-400 group-hover:text-purple-600" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 5l7 7-7 7" />
                </svg>
              </button>

              {/* Ethereum Wallets */}
              <button
                onClick={handleEthereumConnect}
                className="w-full flex items-center justify-between p-4 border-2 border-gray-200 rounded-lg hover:border-blue-500 hover:bg-blue-50 transition-all duration-200 group"
              >
                <div className="flex items-center space-x-4">
                  <div className="w-12 h-12 bg-gradient-to-br from-blue-500 to-cyan-500 rounded-lg flex items-center justify-center">
                    <svg className="w-8 h-8 text-white" fill="currentColor" viewBox="0 0 24 24">
                      <path d="M11.944 17.97L4.58 13.62 11.943 24l7.37-10.38-7.372 4.35h.003zM12.056 0L4.69 12.223l7.365 4.354 7.365-4.35L12.056 0z"/>
                    </svg>
                  </div>
                  <div className="text-left">
                    <h3 className="font-semibold text-gray-900 group-hover:text-blue-600">Ethereum Wallets</h3>
                    <p className="text-sm text-gray-500">MetaMask, WalletConnect</p>
                    {hasEthereumWallet && (
                      <p className="text-xs text-green-600 mt-1">✓ Wallet detected</p>
                    )}
                  </div>
                </div>
                <svg className="w-6 h-6 text-gray-400 group-hover:text-blue-600" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 5l7 7-7 7" />
                </svg>
              </button>
            </div>

            <p className="mt-6 text-xs text-gray-500 text-center">
              Choose the blockchain network you want to connect with. You can switch between them anytime.
            </p>
          </div>
        </div>
      )}
    </>
  );
}
