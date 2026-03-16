'use client';

import { useState } from 'react';
import WaitlistForm from './WaitlistForm';

interface WaitlistCTAProps {
  variant: 'modal' | 'inline' | 'banner';
  position?: 'top' | 'middle' | 'bottom' | 'sticky';
  onSuccess?: (data: any) => void;
  onError?: (error: Error) => void;
}

export default function WaitlistCTA({
  variant,
  position = 'middle',
  onSuccess,
  onError,
}: WaitlistCTAProps) {
  const [isModalOpen, setIsModalOpen] = useState(false);
  const [showSuccess, setShowSuccess] = useState(false);

  const handleSuccess = (data: any) => {
    setShowSuccess(true);
    setIsModalOpen(false);
    onSuccess?.(data);

    // Hide success message after 5 seconds
    setTimeout(() => setShowSuccess(false), 5000);
  };

  const handleError = (error: Error) => {
    onError?.(error);
  };

  if (variant === 'banner') {
    return (
      <div className="bg-gradient-to-r from-blue-600 to-purple-600 py-16">
        <div className="container mx-auto px-4 text-center">
          <h2 className="text-3xl md:text-4xl font-bold text-white mb-4">
            Ready to Start Investing?
          </h2>
          <p className="text-xl text-white/90 mb-8 max-w-2xl mx-auto">
            Join thousands of investors building wealth through fractional ownership
          </p>
          <button
            onClick={() => setIsModalOpen(true)}
            className="px-8 py-4 bg-white text-blue-600 font-semibold rounded-lg hover:bg-gray-100 transition-colors shadow-lg"
          >
            Join the Waitlist
          </button>
        </div>

        {isModalOpen && (
          <div className="fixed inset-0 bg-black/50 flex items-center justify-center z-50 p-4">
            <div className="bg-white rounded-xl max-w-md w-full p-8 relative">
              <button
                onClick={() => setIsModalOpen(false)}
                className="absolute top-4 right-4 text-gray-400 hover:text-gray-600"
              >
                <svg className="w-6 h-6" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M6 18L18 6M6 6l12 12" />
                </svg>
              </button>
              <WaitlistForm
                onSubmit={handleSuccess}
                onCancel={() => setIsModalOpen(false)}
              />
            </div>
          </div>
        )}
      </div>
    );
  }

  if (variant === 'inline') {
    return (
      <div className="container mx-auto px-4">
        <div className="max-w-2xl mx-auto bg-gradient-to-br from-blue-50 to-purple-50 rounded-2xl p-8 md:p-12">
          <div className="text-center mb-8">
            <h2 className="text-3xl md:text-4xl font-bold text-gray-900 mb-4">
              Join the Waitlist
            </h2>
            <p className="text-lg text-gray-600">
              Be among the first to access exclusive investment opportunities
            </p>
          </div>

          {showSuccess ? (
            <div className="bg-green-50 border border-green-200 rounded-lg p-6 text-center">
              <svg className="w-16 h-16 text-green-500 mx-auto mb-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 12l2 2 4-4m6 2a9 9 0 11-18 0 9 9 0 0118 0z" />
              </svg>
              <h3 className="text-2xl font-bold text-gray-900 mb-2">You're on the list!</h3>
              <p className="text-gray-600">Check your email for confirmation and next steps.</p>
            </div>
          ) : (
            <WaitlistForm onSubmit={handleSuccess} onError={handleError} />
          )}
        </div>
      </div>
    );
  }

  return null;
}
