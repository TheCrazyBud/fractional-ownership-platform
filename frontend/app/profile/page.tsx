'use client';

import { useState } from 'react';
import { useWallet } from '@/lib/wallet';
import { useKYC } from '@/lib/useKYC';
import { KYCStatusBadge } from '@/components/KYCStatusBadge';
import { KYCModal } from '@/components/KYCModal';
import { RegistrationKYCFlow } from '@/components/RegistrationKYCFlow';

export default function ProfilePage() {
  const { address, isConnected, isAuthenticated } = useWallet();
  const [showKYCModal, setShowKYCModal] = useState(false);
  const [showRegistration, setShowRegistration] = useState(false);
  
  // For demo purposes, we'll use the wallet address as user ID
  // In production, this should come from the authenticated user session
  const userId = address || null;
  
  const {
    status,
    isLoading,
    error,
    verifiedAt,
    rejectionReason,
    isApproved,
    isPending,
    isRejected,
    needsKYC,
    refreshStatus,
  } = useKYC(userId);

  if (!isConnected) {
    return (
      <div className="container mx-auto px-4 py-8">
        <div className="max-w-2xl mx-auto">
          <div className="bg-blue-50 border border-blue-200 rounded-lg p-8 text-center">
            <h2 className="text-2xl font-bold text-blue-900 mb-2">Connect Your Wallet</h2>
            <p className="text-blue-700">
              Please connect your wallet to view your profile and manage your account.
            </p>
          </div>
        </div>
      </div>
    );
  }

  return (
    <div className="container mx-auto px-4 py-8">
      <div className="max-w-4xl mx-auto">
        <h1 className="text-3xl font-bold mb-6">Profile & Settings</h1>
        
        {/* Wallet Information */}
        <div className="bg-white rounded-lg shadow-md p-6 mb-6">
          <h2 className="text-xl font-semibold mb-4">Wallet Information</h2>
          <div className="space-y-3">
            <div>
              <label className="block text-sm font-medium text-gray-700 mb-1">
                Wallet Address
              </label>
              <div className="bg-gray-50 border border-gray-300 rounded-lg px-4 py-3 text-sm font-mono text-gray-800 break-all">
                {address}
              </div>
            </div>
            <div>
              <label className="block text-sm font-medium text-gray-700 mb-1">
                Connection Status
              </label>
              <div className="flex items-center gap-2">
                <span className={`inline-flex items-center px-3 py-1 rounded-full text-sm font-medium ${
                  isAuthenticated 
                    ? 'bg-green-100 text-green-800' 
                    : 'bg-gray-100 text-gray-800'
                }`}>
                  {isAuthenticated ? '✓ Authenticated' : 'Not Authenticated'}
                </span>
              </div>
            </div>
          </div>
        </div>

        {/* KYC Verification Status */}
        <div className="bg-white rounded-lg shadow-md p-6 mb-6">
          <div className="flex items-center justify-between mb-4">
            <h2 className="text-xl font-semibold">Identity Verification (KYC)</h2>
            {status && <KYCStatusBadge status={status} />}
          </div>

          {isLoading && (
            <div className="flex items-center justify-center py-8">
              <div className="text-center">
                <div className="animate-spin rounded-full h-8 w-8 border-b-2 border-blue-600 mx-auto mb-2"></div>
                <p className="text-gray-600 text-sm">Loading verification status...</p>
              </div>
            </div>
          )}

          {error && (
            <div className="bg-red-50 border border-red-200 rounded-lg p-4 mb-4">
              <p className="text-red-800 text-sm">{error}</p>
            </div>
          )}

          {!isLoading && (
            <div className="space-y-4">
              {/* Approved State */}
              {isApproved && (
                <div className="bg-green-50 border border-green-200 rounded-lg p-4">
                  <div className="flex items-start">
                    <span className="text-green-600 text-2xl mr-3">✓</span>
                    <div className="flex-1">
                      <h3 className="text-green-900 font-semibold mb-1">
                        Identity Verified
                      </h3>
                      <p className="text-green-700 text-sm mb-2">
                        Your identity has been successfully verified. You have full access to all platform features.
                      </p>
                      {verifiedAt && (
                        <p className="text-green-600 text-xs">
                          Verified on {new Date(verifiedAt).toLocaleDateString()}
                        </p>
                      )}
                    </div>
                  </div>
                </div>
              )}

              {/* Pending State */}
              {isPending && (
                <div className="bg-yellow-50 border border-yellow-200 rounded-lg p-4">
                  <div className="flex items-start">
                    <span className="text-yellow-600 text-2xl mr-3">⏳</span>
                    <div className="flex-1">
                      <h3 className="text-yellow-900 font-semibold mb-1">
                        Verification In Progress
                      </h3>
                      <p className="text-yellow-700 text-sm mb-3">
                        Your documents are being reviewed. This usually takes a few minutes to a few hours.
                      </p>
                      <button
                        onClick={refreshStatus}
                        className="text-blue-600 hover:text-blue-700 font-medium text-sm"
                      >
                        Refresh Status
                      </button>
                    </div>
                  </div>
                </div>
              )}

              {/* Rejected State */}
              {isRejected && (
                <div className="bg-red-50 border border-red-200 rounded-lg p-4">
                  <div className="flex items-start">
                    <span className="text-red-600 text-2xl mr-3">✗</span>
                    <div className="flex-1">
                      <h3 className="text-red-900 font-semibold mb-1">
                        Verification Unsuccessful
                      </h3>
                      <p className="text-red-700 text-sm mb-2">
                        Unfortunately, we were unable to verify your identity.
                      </p>
                      {rejectionReason && (
                        <p className="text-red-600 text-sm mb-3">
                          <strong>Reason:</strong> {rejectionReason}
                        </p>
                      )}
                      <button
                        onClick={() => setShowKYCModal(true)}
                        className="bg-blue-600 hover:bg-blue-700 text-white font-semibold py-2 px-4 rounded-lg text-sm transition-colors"
                      >
                        Try Again
                      </button>
                    </div>
                  </div>
                </div>
              )}

              {/* Not Started State */}
              {needsKYC && (
                <div className="bg-blue-50 border border-blue-200 rounded-lg p-4">
                  <div className="flex items-start">
                    <span className="text-blue-600 text-2xl mr-3">🔒</span>
                    <div className="flex-1">
                      <h3 className="text-blue-900 font-semibold mb-1">
                        Verification Required
                      </h3>
                      <p className="text-blue-700 text-sm mb-3">
                        Complete identity verification to unlock all platform features including asset purchases and trading.
                      </p>
                      <button
                        onClick={() => setShowKYCModal(true)}
                        className="bg-blue-600 hover:bg-blue-700 text-white font-semibold py-2 px-4 rounded-lg text-sm transition-colors"
                      >
                        Start Verification
                      </button>
                    </div>
                  </div>
                </div>
              )}

              {/* Feature Access Info */}
              <div className="border-t border-gray-200 pt-4">
                <h3 className="text-sm font-semibold text-gray-900 mb-2">
                  What you can do with verification:
                </h3>
                <ul className="space-y-1 text-sm text-gray-700">
                  <li className="flex items-start">
                    <span className={`mr-2 ${isApproved ? 'text-green-600' : 'text-gray-400'}`}>
                      {isApproved ? '✓' : '○'}
                    </span>
                    <span>Purchase fractional ownership in assets</span>
                  </li>
                  <li className="flex items-start">
                    <span className={`mr-2 ${isApproved ? 'text-green-600' : 'text-gray-400'}`}>
                      {isApproved ? '✓' : '○'}
                    </span>
                    <span>Trade ownership fractions on the secondary market</span>
                  </li>
                  <li className="flex items-start">
                    <span className={`mr-2 ${isApproved ? 'text-green-600' : 'text-gray-400'}`}>
                      {isApproved ? '✓' : '○'}
                    </span>
                    <span>Participate in governance and voting</span>
                  </li>
                  <li className="flex items-start">
                    <span className={`mr-2 ${isApproved ? 'text-green-600' : 'text-gray-400'}`}>
                      {isApproved ? '✓' : '○'}
                    </span>
                    <span>Receive revenue distributions</span>
                  </li>
                </ul>
              </div>
            </div>
          )}
        </div>

        {/* Account Actions */}
        <div className="bg-white rounded-lg shadow-md p-6">
          <h2 className="text-xl font-semibold mb-4">Account Actions</h2>
          <div className="space-y-3">
            <button
              onClick={refreshStatus}
              disabled={isLoading}
              className="w-full text-left px-4 py-3 border border-gray-300 rounded-lg hover:bg-gray-50 transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
            >
              <div className="flex items-center justify-between">
                <span className="font-medium text-gray-900">Refresh Verification Status</span>
                <span className="text-gray-400">→</span>
              </div>
            </button>
            
            {!needsKYC && (
              <button
                onClick={() => setShowKYCModal(true)}
                className="w-full text-left px-4 py-3 border border-gray-300 rounded-lg hover:bg-gray-50 transition-colors"
              >
                <div className="flex items-center justify-between">
                  <span className="font-medium text-gray-900">View Verification Details</span>
                  <span className="text-gray-400">→</span>
                </div>
              </button>
            )}
          </div>
        </div>
      </div>

      {/* KYC Modal */}
      {userId && (
        <KYCModal
          isOpen={showKYCModal}
          onClose={() => setShowKYCModal(false)}
          userId={userId}
          onVerificationComplete={() => {
            setShowKYCModal(false);
            refreshStatus();
          }}
        />
      )}

      {/* Registration Flow */}
      <RegistrationKYCFlow
        isOpen={showRegistration}
        onClose={() => setShowRegistration(false)}
        onComplete={() => {
          setShowRegistration(false);
          refreshStatus();
        }}
      />
    </div>
  );
}
