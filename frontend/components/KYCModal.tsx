'use client';

import { useState, useEffect } from 'react';
import { KYCVerification } from './KYCVerification';
import { KYCStatusBadge } from './KYCStatusBadge';
import { useKYC } from '@/lib/useKYC';
import { KYCStatus } from '@/lib/types';

interface KYCModalProps {
  isOpen: boolean;
  onClose: () => void;
  userId: string;
  onVerificationComplete?: () => void;
}

export function KYCModal({ isOpen, onClose, userId, onVerificationComplete }: KYCModalProps) {
  const {
    status,
    applicantId,
    accessToken,
    isLoading,
    error,
    verifiedAt,
    rejectionReason,
    initiateKYC,
    refreshStatus,
    isApproved,
    isPending,
    isRejected,
    needsKYC,
  } = useKYC(userId);

  const [showVerification, setShowVerification] = useState(false);
  const [pollingInterval, setPollingInterval] = useState<NodeJS.Timeout | null>(null);

  // Start polling for status updates when verification is in progress
  useEffect(() => {
    if (showVerification && isPending) {
      const interval = setInterval(() => {
        refreshStatus();
      }, 10000); // Poll every 10 seconds

      setPollingInterval(interval);

      return () => {
        clearInterval(interval);
      };
    } else if (pollingInterval) {
      clearInterval(pollingInterval);
      setPollingInterval(null);
    }
  }, [showVerification, isPending, refreshStatus]);

  // Handle verification completion
  useEffect(() => {
    if (isApproved && showVerification) {
      onVerificationComplete?.();
      setTimeout(() => {
        onClose();
      }, 2000);
    }
  }, [isApproved, showVerification, onVerificationComplete, onClose]);

  const handleStartVerification = async () => {
    const success = await initiateKYC('basic-kyc-level');
    if (success) {
      setShowVerification(true);
    }
  };

  const handleVerificationComplete = () => {
    // Refresh status to get latest
    refreshStatus();
  };

  const handleVerificationError = (errorMessage: string) => {
    console.error('Verification error:', errorMessage);
  };

  if (!isOpen) return null;

  return (
    <div className="fixed inset-0 z-50 overflow-y-auto">
      {/* Backdrop */}
      <div 
        className="fixed inset-0 bg-black bg-opacity-50 transition-opacity"
        onClick={onClose}
      />
      
      {/* Modal */}
      <div className="flex min-h-full items-center justify-center p-4">
        <div className="relative bg-white rounded-lg shadow-xl max-w-4xl w-full max-h-[90vh] overflow-y-auto">
          {/* Header */}
          <div className="sticky top-0 bg-white border-b border-gray-200 px-6 py-4 flex items-center justify-between">
            <div>
              <h2 className="text-2xl font-bold text-gray-900">Identity Verification</h2>
              <p className="text-sm text-gray-600 mt-1">Complete KYC to access all platform features</p>
            </div>
            <button
              onClick={onClose}
              className="text-gray-400 hover:text-gray-600 transition-colors"
            >
              <svg className="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M6 18L18 6M6 6l12 12" />
              </svg>
            </button>
          </div>

          {/* Content */}
          <div className="px-6 py-6">
            {/* Current Status */}
            <div className="mb-6">
              <div className="flex items-center justify-between mb-2">
                <span className="text-sm font-medium text-gray-700">Current Status:</span>
                <KYCStatusBadge status={status} />
              </div>
              
              {verifiedAt && (
                <p className="text-sm text-gray-600">
                  Verified on {new Date(verifiedAt).toLocaleDateString()}
                </p>
              )}
              
              {rejectionReason && (
                <div className="mt-2 bg-red-50 border border-red-200 rounded-lg p-3">
                  <p className="text-sm text-red-800">
                    <strong>Rejection Reason:</strong> {rejectionReason}
                  </p>
                </div>
              )}
            </div>

            {/* Error Display */}
            {error && (
              <div className="mb-6 bg-red-50 border border-red-200 rounded-lg p-4">
                <div className="flex items-start">
                  <span className="text-red-600 text-xl mr-3">⚠</span>
                  <div>
                    <h3 className="text-red-800 font-semibold mb-1">Error</h3>
                    <p className="text-red-700 text-sm">{error}</p>
                  </div>
                </div>
              </div>
            )}

            {/* Loading State */}
            {isLoading && !showVerification && (
              <div className="flex items-center justify-center py-12">
                <div className="text-center">
                  <div className="animate-spin rounded-full h-12 w-12 border-b-2 border-blue-600 mx-auto mb-4"></div>
                  <p className="text-gray-600">Loading...</p>
                </div>
              </div>
            )}

            {/* Approved State */}
            {isApproved && !isLoading && (
              <div className="bg-green-50 border border-green-200 rounded-lg p-6 text-center">
                <div className="text-green-600 text-5xl mb-4">✓</div>
                <h3 className="text-xl font-semibold text-green-900 mb-2">
                  Verification Complete!
                </h3>
                <p className="text-green-700">
                  Your identity has been verified. You can now access all platform features.
                </p>
              </div>
            )}

            {/* Start Verification */}
            {needsKYC && !showVerification && !isLoading && (
              <div className="space-y-6">
                <div className="bg-blue-50 border border-blue-200 rounded-lg p-6">
                  <h3 className="text-lg font-semibold text-blue-900 mb-3">
                    Why do we need to verify your identity?
                  </h3>
                  <ul className="space-y-2 text-blue-800 text-sm">
                    <li className="flex items-start">
                      <span className="mr-2">•</span>
                      <span>Comply with global regulatory requirements (KYC/AML)</span>
                    </li>
                    <li className="flex items-start">
                      <span className="mr-2">•</span>
                      <span>Protect you and other users from fraud</span>
                    </li>
                    <li className="flex items-start">
                      <span className="mr-2">•</span>
                      <span>Enable secure asset purchases and trading</span>
                    </li>
                    <li className="flex items-start">
                      <span className="mr-2">•</span>
                      <span>Ensure platform security and trust</span>
                    </li>
                  </ul>
                </div>

                <div className="bg-gray-50 border border-gray-200 rounded-lg p-6">
                  <h3 className="text-lg font-semibold text-gray-900 mb-3">
                    What you'll need:
                  </h3>
                  <ul className="space-y-2 text-gray-700 text-sm">
                    <li className="flex items-start">
                      <span className="mr-2">📄</span>
                      <span>Government-issued ID (passport, driver's license, or national ID)</span>
                    </li>
                    <li className="flex items-start">
                      <span className="mr-2">📸</span>
                      <span>A device with a camera for selfie verification</span>
                    </li>
                    <li className="flex items-start">
                      <span className="mr-2">⏱️</span>
                      <span>About 5-10 minutes to complete the process</span>
                    </li>
                  </ul>
                </div>

                <button
                  onClick={handleStartVerification}
                  disabled={isLoading}
                  className="w-full bg-blue-600 hover:bg-blue-700 text-white font-semibold py-3 px-6 rounded-lg transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
                >
                  {isLoading ? 'Starting...' : 'Start Verification'}
                </button>
              </div>
            )}

            {/* Pending/In Progress */}
            {isPending && !showVerification && !isLoading && (
              <div className="bg-yellow-50 border border-yellow-200 rounded-lg p-6 text-center">
                <div className="text-yellow-600 text-5xl mb-4">⏳</div>
                <h3 className="text-xl font-semibold text-yellow-900 mb-2">
                  Verification In Progress
                </h3>
                <p className="text-yellow-700 mb-4">
                  Your documents are being reviewed. This usually takes a few minutes to a few hours.
                </p>
                <button
                  onClick={refreshStatus}
                  className="text-blue-600 hover:text-blue-700 font-medium text-sm"
                >
                  Refresh Status
                </button>
              </div>
            )}

            {/* Rejected State */}
            {isRejected && !showVerification && !isLoading && (
              <div className="space-y-4">
                <div className="bg-red-50 border border-red-200 rounded-lg p-6 text-center">
                  <div className="text-red-600 text-5xl mb-4">✗</div>
                  <h3 className="text-xl font-semibold text-red-900 mb-2">
                    Verification Unsuccessful
                  </h3>
                  <p className="text-red-700 mb-4">
                    Unfortunately, we were unable to verify your identity.
                  </p>
                </div>
                
                <button
                  onClick={handleStartVerification}
                  disabled={isLoading}
                  className="w-full bg-blue-600 hover:bg-blue-700 text-white font-semibold py-3 px-6 rounded-lg transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
                >
                  Try Again
                </button>
              </div>
            )}

            {/* Verification Widget */}
            {showVerification && accessToken && applicantId && (
              <div className="mt-4">
                <KYCVerification
                  accessToken={accessToken}
                  applicantId={applicantId}
                  onComplete={handleVerificationComplete}
                  onError={handleVerificationError}
                />
              </div>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
