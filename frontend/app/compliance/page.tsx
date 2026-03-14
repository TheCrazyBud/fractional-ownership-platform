'use client';

import { useEffect, useState } from 'react';
import { useWallet } from '@/lib/wallet';
import { api } from '@/lib/api';
import { KYCStatusBadge } from '@/components/KYCStatusBadge';
import { KYCStatus } from '@/lib/types';

interface ComplianceStatus {
  kyc: {
    status: KYCStatus;
    verified_at?: string;
  };
  aml: {
    risk_level?: string;
    screened_at?: string;
  };
  sanctions: {
    is_sanctioned: boolean;
    screened_at?: string;
  };
  eligibility: {
    is_eligible: boolean;
    has_kyc: boolean;
    has_aml: boolean;
  };
}

export default function CompliancePage() {
  const [compliance, setCompliance] = useState<ComplianceStatus | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const { isAuthenticated, address } = useWallet();

  useEffect(() => {
    if (isAuthenticated && address) {
      loadCompliance();
    }
  }, [isAuthenticated, address]);

  const loadCompliance = async () => {
    try {
      setLoading(true);
      
      const [kycStatus, eligibility]: [any, any] = await Promise.all([
        api.compliance.getKYCStatus('me'),
        api.compliance.getEligibility('me')
      ]);

      // Try to get AML and sanctions status (may not exist yet)
      let amlRecords: any[] = [];
      let sanctionsStatus: any = null;
      
      try {
        amlRecords = await api.compliance.getAMLRecords('me') as any[];
      } catch (e) {
        // AML not done yet
      }

      try {
        sanctionsStatus = await api.compliance.getSanctionsStatus('me');
      } catch (e) {
        // Sanctions not done yet
      }

      setCompliance({
        kyc: {
          status: kycStatus.kyc_status as KYCStatus,
          verified_at: kycStatus.verified_at
        },
        aml: {
          risk_level: amlRecords[0]?.data?.risk_level,
          screened_at: amlRecords[0]?.created_at
        },
        sanctions: {
          is_sanctioned: sanctionsStatus?.is_sanctioned || false,
          screened_at: sanctionsStatus?.screened_at
        },
        eligibility: {
          is_eligible: eligibility.is_eligible,
          has_kyc: eligibility.has_kyc,
          has_aml: eligibility.has_aml
        }
      });
    } catch (err: any) {
      setError(err.message || 'Failed to load compliance status');
    } finally {
      setLoading(false);
    }
  };

  if (!isAuthenticated) {
    return (
      <div className="container mx-auto px-4 py-8">
        <div className="text-center">
          <h1 className="text-2xl font-bold mb-4">Compliance Status</h1>
          <p className="text-gray-600">Please connect your wallet to view compliance status</p>
        </div>
      </div>
    );
  }

  return (
    <div className="container mx-auto px-4 py-8">
      <h1 className="text-3xl font-bold mb-8">Compliance Status</h1>

      {loading && (
        <div className="text-center py-12">
          <div className="inline-block animate-spin rounded-full h-8 w-8 border-b-2 border-blue-600"></div>
          <p className="mt-4 text-gray-600">Loading compliance status...</p>
        </div>
      )}

      {error && (
        <div className="bg-red-50 border border-red-200 rounded-lg p-4 mb-6">
          <p className="text-red-800">{error}</p>
        </div>
      )}

      {!loading && !error && compliance && (
        <div className="space-y-6">
          {/* Overall Eligibility */}
          <div className={`rounded-lg p-6 ${
            compliance.eligibility.is_eligible
              ? 'bg-green-50 border border-green-200'
              : 'bg-yellow-50 border border-yellow-200'
          }`}>
            <div className="flex items-center justify-between">
              <div>
                <h2 className="text-xl font-semibold mb-2">Transaction Eligibility</h2>
                <p className={compliance.eligibility.is_eligible ? 'text-green-700' : 'text-yellow-700'}>
                  {compliance.eligibility.is_eligible
                    ? 'You are eligible to make transactions'
                    : 'Complete all compliance checks to enable transactions'}
                </p>
              </div>
              <div className={`text-4xl ${compliance.eligibility.is_eligible ? 'text-green-600' : 'text-yellow-600'}`}>
                {compliance.eligibility.is_eligible ? '✓' : '⚠'}
              </div>
            </div>
          </div>

          {/* KYC Status */}
          <div className="bg-white border rounded-lg p-6 shadow-sm">
            <div className="flex items-center justify-between mb-4">
              <h3 className="text-lg font-semibold">KYC Verification</h3>
              <KYCStatusBadge status={compliance.kyc.status} />
            </div>
            <div className="space-y-2 text-sm">
              <div className="flex justify-between">
                <span className="text-gray-600">Status:</span>
                <span className="font-medium">{compliance.kyc.status}</span>
              </div>
              {compliance.kyc.verified_at && (
                <div className="flex justify-between">
                  <span className="text-gray-600">Verified:</span>
                  <span className="font-medium">{new Date(compliance.kyc.verified_at).toLocaleDateString()}</span>
                </div>
              )}
            </div>
          </div>

          {/* AML Status */}
          <div className="bg-white border rounded-lg p-6 shadow-sm">
            <h3 className="text-lg font-semibold mb-4">AML Screening</h3>
            {compliance.aml.risk_level ? (
              <div className="space-y-2 text-sm">
                <div className="flex justify-between">
                  <span className="text-gray-600">Risk Level:</span>
                  <span className={`font-medium ${
                    compliance.aml.risk_level === 'LOW' ? 'text-green-600' :
                    compliance.aml.risk_level === 'MEDIUM' ? 'text-yellow-600' :
                    'text-red-600'
                  }`}>
                    {compliance.aml.risk_level}
                  </span>
                </div>
                {compliance.aml.screened_at && (
                  <div className="flex justify-between">
                    <span className="text-gray-600">Screened:</span>
                    <span className="font-medium">{new Date(compliance.aml.screened_at).toLocaleDateString()}</span>
                  </div>
                )}
              </div>
            ) : (
              <p className="text-gray-600 text-sm">AML screening not completed</p>
            )}
          </div>

          {/* Sanctions Status */}
          <div className="bg-white border rounded-lg p-6 shadow-sm">
            <h3 className="text-lg font-semibold mb-4">Sanctions Screening</h3>
            <div className="space-y-2 text-sm">
              <div className="flex justify-between">
                <span className="text-gray-600">Status:</span>
                <span className={`font-medium ${
                  compliance.sanctions.is_sanctioned ? 'text-red-600' : 'text-green-600'
                }`}>
                  {compliance.sanctions.is_sanctioned ? 'Sanctioned' : 'Clear'}
                </span>
              </div>
              {compliance.sanctions.screened_at && (
                <div className="flex justify-between">
                  <span className="text-gray-600">Screened:</span>
                  <span className="font-medium">{new Date(compliance.sanctions.screened_at).toLocaleDateString()}</span>
                </div>
              )}
            </div>
          </div>

          {/* Action Items */}
          {!compliance.eligibility.is_eligible && (
            <div className="bg-blue-50 border border-blue-200 rounded-lg p-6">
              <h3 className="text-lg font-semibold mb-4">Required Actions</h3>
              <ul className="space-y-2">
                {!compliance.eligibility.has_kyc && (
                  <li className="flex items-center text-sm">
                    <span className="mr-2">•</span>
                    <span>Complete KYC verification</span>
                  </li>
                )}
                {!compliance.eligibility.has_aml && (
                  <li className="flex items-center text-sm">
                    <span className="mr-2">•</span>
                    <span>Complete AML screening</span>
                  </li>
                )}
              </ul>
            </div>
          )}
        </div>
      )}
    </div>
  );
}
