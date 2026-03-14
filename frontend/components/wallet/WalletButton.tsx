'use client';

import { useState } from 'react';
import { useWallet } from '@/lib/wallet';
import { useWalletModal } from '@solana/wallet-adapter-react-ui';

export default function WalletButton() {
  const { activeWallet, address, isConnected, isConnecting, disconnect } = useWallet();
  const [showMenu, setShowMenu] = useState(false);
  const { setVisible: setSolanaModalVisible } = useWalletModal();

  const handleConnect = () => {
    // Show wallet selector modal (will be created next)
    setSolanaModalVisible(true);
  };

  const handleDisconnect = async () => {
    await disconnect();
    setShowMenu(false);
  };

  const formatAddress = (addr: string) => {
    return `${addr.slice(0, 4)}...${addr.slice(-4)}`;
  };

  if (isConnecting) {
    return (
      <button
        disabled
        className="bg-gray-400 text-white px-6 py-2 rounded-lg cursor-not-allowed flex items-center space-x-2"
      >
        <div className="animate-spin rounded-full h-4 w-4 border-b-2 border-white"></div>
        <span>Connecting...</span>
      </button>
    );
  }

  if (isConnected && address) {
    return (
      <div className="relative">
        <button
          onClick={() => setShowMenu(!showMenu)}
          className="bg-gradient-to-r from-purple-600 to-blue-600 text-white px-6 py-2 rounded-lg hover:from-purple-700 hover:to-blue-700 transition-all duration-200 font-medium shadow-lg flex items-center space-x-2"
        >
          <div className="w-2 h-2 bg-green-400 rounded-full"></div>
          <span>{formatAddress(address)}</span>
          <span className="text-xs opacity-75">({activeWallet})</span>
        </button>

        {showMenu && (
          <>
            <div
              className="fixed inset-0 z-40"
              onClick={() => setShowMenu(false)}
            />
            <div className="absolute right-0 mt-2 w-48 bg-white rounded-lg shadow-xl z-50 py-2">
              <div className="px-4 py-2 border-b border-gray-200">
                <p className="text-xs text-gray-500">Connected with</p>
                <p className="text-sm font-medium text-gray-900 capitalize">{activeWallet}</p>
              </div>
              <button
                onClick={handleDisconnect}
                className="w-full text-left px-4 py-2 text-sm text-red-600 hover:bg-red-50 transition-colors"
              >
                Disconnect
              </button>
            </div>
          </>
        )}
      </div>
    );
  }

  return (
    <button
      onClick={handleConnect}
      className="bg-gradient-to-r from-purple-600 to-blue-600 text-white px-6 py-2 rounded-lg hover:from-purple-700 hover:to-blue-700 transition-all duration-200 font-medium shadow-lg"
    >
      Connect Wallet
    </button>
  );
}
