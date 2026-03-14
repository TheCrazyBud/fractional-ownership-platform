'use client';

import { useCallback, useEffect, useState } from 'react';
import { api } from './api';
import { KYCStatus, KYCInitiationResponse, KYCStatusResponse } from './types';

interface KYCState {
  status: KYCStatus | null;
  applicantId: string | null;
  accessToken: string | null;
  sdkUrl: string | null;
  isLoading: boolean;
  error: string | null;
  verifiedAt: string | null;
  rejectionReason: string | null;
}

export function useKYC(userId: string | null) {
  const [kycState, setKYCState] = useState<KYCState>({
    status: null,
    applicantId: null,
    accessToken: null,
    sdkUrl: null,
    isLoading: false,
    error: null,
    verifiedAt: null,
    rejectionReason: null,
  });

  // Fetch KYC status
  const fetchKYCStatus = useCallback(async () => {
    if (!userId) return;

    setKYCState(prev => ({ ...prev, isLoading: true, error: null }));

    try {
      const response = await api.compliance.getKYCStatus(userId) as KYCStatusResponse;
      
      setKYCState(prev => ({
        ...prev,
        status: response.kyc_status,
        applicantId: response.applicant_id || null,
        verifiedAt: response.verified_at || null,
        rejectionReason: response.rejection_reason || null,
        isLoading: false,
      }));
    } catch (error) {
      console.error('Error fetching KYC status:', error);
      setKYCState(prev => ({
        ...prev,
        isLoading: false,
        error: error instanceof Error ? error.message : 'Failed to fetch KYC status',
      }));
    }
  }, [userId]);

  // Initiate KYC verification
  const initiateKYC = useCallback(async (levelName?: string) => {
    if (!userId) {
      setKYCState(prev => ({
        ...prev,
        error: 'User ID is required to initiate KYC',
      }));
      return false;
    }

    setKYCState(prev => ({ ...prev, isLoading: true, error: null }));

    try {
      const response = await api.compliance.initiateKYC({
        user_id: userId,
        level_name: levelName,
      }) as KYCInitiationResponse;

      setKYCState(prev => ({
        ...prev,
        applicantId: response.applicant_id,
        accessToken: response.access_token,
        sdkUrl: response.sdk_url,
        status: KYCStatus.PENDING,
        isLoading: false,
      }));

      return true;
    } catch (error) {
      console.error('Error initiating KYC:', error);
      setKYCState(prev => ({
        ...prev,
        isLoading: false,
        error: error instanceof Error ? error.message : 'Failed to initiate KYC',
      }));
      return false;
    }
  }, [userId]);

  // Refresh KYC status (for polling)
  const refreshStatus = useCallback(() => {
    return fetchKYCStatus();
  }, [fetchKYCStatus]);

  // Load KYC status on mount
  useEffect(() => {
    if (userId) {
      fetchKYCStatus();
    }
  }, [userId, fetchKYCStatus]);

  return {
    ...kycState,
    initiateKYC,
    refreshStatus,
    isApproved: kycState.status === KYCStatus.APPROVED,
    isPending: kycState.status === KYCStatus.PENDING,
    isRejected: kycState.status === KYCStatus.REJECTED,
    needsKYC: !kycState.status || kycState.status === KYCStatus.EXPIRED,
  };
}
