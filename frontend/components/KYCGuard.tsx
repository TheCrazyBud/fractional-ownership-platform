'use client';

import { ReactNode, useState } from 'react';
import { useKYC } from '@/lib/useKYC';
import { KYCModal } from './KYCModal';
import { KYCStatusBadge } from './KYCStatusBadge';

interface KYCGuardProps {
  userId: string | null;
  children: ReactNode;
  fallback?: ReactNode;
  showBadge?: boolean;
}

export function KYCGuard({ userId, children, fallback, showBadge = true }: KYCGuardProps) {
  const { isApproved, status, isLoading } = useKYC(userId);
  const [showKYCModal, setShowKYCModal] = useState(false);

  if (isLoading) {
    return (
      <div className="flex items-center justify-center py-8">
        <div className="text-center">
          <div className="animate-spin rounded-full h-8 w-8 border-b-2 border-blue-600 mx-auto mb-2"></div>
          <p className="text-gray-600 text-sm">Checking verification status...</p>
        </div>
      </div>
    );
  }

  if (isApproved) {
    return <>{children}</>;
  }

  // Not approved - show fallback or default message
  const defaultFallback = (
    <div className="bg-yellow-50 border border-yellow-200 rounded-lg p-6">
      <div className="flex items-start">
        <span className="text-yellow-600 text-3xl mr-4">🔒</span>
        <div className="flex-1">
          <div className="flex items-center justify-between mb-2">
            <h3 className="text-lg font-semibold text-yellow-900">
              Identity Verification Required
            </h3>
            {showBadge && <KYCStatusBadge status={status} />}
          </div>
          <p className="text-yellow-800 mb-4">
            To access this feature, you need to complete identity verification (KYC). 
            This helps us comply with regulations and keep the platform secure.
          </p>
          <button
            onClick={() => setShowKYCModal(true)}
            className="bg-yellow-600 hover:bg-yellow-700 text-white font-semibold py-2 px-6 rounded-lg transition-colors"
          >
            Start Verification
          </button>
        </div>
      </div>

      {userId && (
        <KYCModal
          isOpen={showKYCModal}
          onClose={() => setShowKYCModal(false)}
          userId={userId}
          onVerificationComplete={() => {
            setShowKYCModal(false);
            // The component will re-render with isApproved=true
          }}
        />
      )}
    </div>
  );

  return <>{fallback || defaultFallback}</>;
}
