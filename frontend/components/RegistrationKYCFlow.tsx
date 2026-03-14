'use client';

import { useState } from 'react';
import { RegistrationForm } from './RegistrationForm';
import { KYCModal } from './KYCModal';

interface RegistrationKYCFlowProps {
  isOpen: boolean;
  onClose: () => void;
  onComplete?: () => void;
}

type FlowStep = 'registration' | 'kyc' | 'complete';

export function RegistrationKYCFlow({ isOpen, onClose, onComplete }: RegistrationKYCFlowProps) {
  const [currentStep, setCurrentStep] = useState<FlowStep>('registration');
  const [userId, setUserId] = useState<string | null>(null);

  const handleRegistrationSuccess = (newUserId: string) => {
    setUserId(newUserId);
    setCurrentStep('kyc');
  };

  const handleKYCComplete = () => {
    setCurrentStep('complete');
    onComplete?.();
  };

  const handleClose = () => {
    // Reset state when closing
    setCurrentStep('registration');
    setUserId(null);
    onClose();
  };

  if (!isOpen) return null;

  // If we're on KYC step, show the KYC modal
  if (currentStep === 'kyc' && userId) {
    return (
      <KYCModal
        isOpen={true}
        onClose={handleClose}
        userId={userId}
        onVerificationComplete={handleKYCComplete}
      />
    );
  }

  // Registration step or complete step
  return (
    <div className="fixed inset-0 z-50 overflow-y-auto">
      {/* Backdrop */}
      <div 
        className="fixed inset-0 bg-black bg-opacity-50 transition-opacity"
        onClick={handleClose}
      />
      
      {/* Modal */}
      <div className="flex min-h-full items-center justify-center p-4">
        <div className="relative bg-white rounded-lg shadow-xl max-w-md w-full">
          {/* Close Button */}
          <button
            onClick={handleClose}
            className="absolute top-4 right-4 text-gray-400 hover:text-gray-600 transition-colors z-10"
          >
            <svg className="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M6 18L18 6M6 6l12 12" />
            </svg>
          </button>

          {/* Content */}
          <div className="p-6">
            {currentStep === 'registration' && (
              <RegistrationForm
                onSuccess={handleRegistrationSuccess}
                onCancel={handleClose}
              />
            )}

            {currentStep === 'complete' && (
              <div className="text-center py-8">
                <div className="text-green-600 text-6xl mb-4">✓</div>
                <h2 className="text-2xl font-bold text-gray-900 mb-2">
                  Welcome to Co-Ownership Marketplace!
                </h2>
                <p className="text-gray-600 mb-6">
                  Your account is set up and verified. You can now start investing in fractional ownership.
                </p>
                <button
                  onClick={handleClose}
                  className="bg-blue-600 hover:bg-blue-700 text-white font-semibold py-3 px-8 rounded-lg transition-colors"
                >
                  Get Started
                </button>
              </div>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
