'use client';

import { useEffect, useRef, useState } from 'react';
import { KYCStatus } from '@/lib/types';

interface KYCVerificationProps {
  accessToken: string;
  applicantId: string;
  onComplete?: () => void;
  onError?: (error: string) => void;
}

export function KYCVerification({
  accessToken,
  applicantId,
  onComplete,
  onError,
}: KYCVerificationProps) {
  const containerRef = useRef<HTMLDivElement>(null);
  const [isLoading, setIsLoading] = useState(true);
  const [sdkError, setSdkError] = useState<string | null>(null);

  useEffect(() => {
    // Load Sumsub SDK script
    const script = document.createElement('script');
    script.src = 'https://static.sumsub.com/idensic/static/sns-websdk-builder.js';
    script.async = true;
    
    script.onload = () => {
      initializeSumsubSDK();
    };

    script.onerror = () => {
      const error = 'Failed to load Sumsub SDK';
      setSdkError(error);
      setIsLoading(false);
      onError?.(error);
    };

    document.body.appendChild(script);

    return () => {
      // Cleanup script on unmount
      if (document.body.contains(script)) {
        document.body.removeChild(script);
      }
    };
  }, [accessToken, applicantId]);

  const initializeSumsubSDK = () => {
    if (!containerRef.current) return;

    try {
      // @ts-ignore - Sumsub SDK is loaded dynamically
      const snsWebSdkInstance = window.snsWebSdk
        .init(accessToken, () => {
          // Token expiration handler - refresh token if needed
          return Promise.resolve(accessToken);
        })
        .withConf({
          lang: 'en',
          theme: 'light',
          i18n: {
            document: {
              subTitles: {
                IDENTITY: 'Upload a document that proves your identity',
              },
            },
          },
        })
        .withOptions({
          addViewportTag: false,
          adaptIframeHeight: true,
        })
        .on('idCheck.onStepCompleted', (payload: any) => {
          console.log('Step completed:', payload);
        })
        .on('idCheck.onError', (error: any) => {
          console.error('Sumsub error:', error);
          const errorMessage = error?.message || 'Verification error occurred';
          setSdkError(errorMessage);
          onError?.(errorMessage);
        })
        .on('idCheck.applicantStatus', (payload: any) => {
          console.log('Applicant status:', payload);
          
          // Check if verification is complete
          if (payload?.reviewStatus === 'completed') {
            onComplete?.();
          }
        })
        .on('idCheck.onApplicantLoaded', () => {
          setIsLoading(false);
        })
        .build();

      // Mount the SDK to the container
      snsWebSdkInstance.launch(containerRef.current);
    } catch (error) {
      console.error('Error initializing Sumsub SDK:', error);
      const errorMessage = error instanceof Error ? error.message : 'Failed to initialize verification';
      setSdkError(errorMessage);
      setIsLoading(false);
      onError?.(errorMessage);
    }
  };

  return (
    <div className="w-full">
      {isLoading && (
        <div className="flex items-center justify-center py-12">
          <div className="text-center">
            <div className="animate-spin rounded-full h-12 w-12 border-b-2 border-blue-600 mx-auto mb-4"></div>
            <p className="text-gray-600">Loading verification widget...</p>
          </div>
        </div>
      )}
      
      {sdkError && (
        <div className="bg-red-50 border border-red-200 rounded-lg p-4 mb-4">
          <div className="flex items-start">
            <span className="text-red-600 text-xl mr-3">⚠</span>
            <div>
              <h3 className="text-red-800 font-semibold mb-1">Verification Error</h3>
              <p className="text-red-700 text-sm">{sdkError}</p>
            </div>
          </div>
        </div>
      )}
      
      <div 
        ref={containerRef} 
        id="sumsub-websdk-container"
        className="w-full min-h-[600px]"
      />
    </div>
  );
}
