'use client';

import { useEffect, useState } from 'react';
import { useWallet } from '@/lib/wallet';
import { api } from '@/lib/api';
import { KYCGuard } from '@/components/KYCGuard';

interface DamageReport {
  id: string;
  asset_id: string;
  damage_type: string;
  severity: string;
  description: string;
  estimated_cost: string | null;
  status: string;
  discovery_timestamp: string;
}

interface LiabilityAllocation {
  id: string;
  damage_report_id: string;
  liability_percentage: string;
  amount_owed: string;
  amount_paid: string;
  status: string;
  due_date: string | null;
}

export default function DamagePage() {
  const [reports, setReports] = useState<DamageReport[]>([]);
  const [allocations, setAllocations] = useState<LiabilityAllocation[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [activeTab, setActiveTab] = useState<'reports' | 'liability'>('reports');

  const { isAuthenticated } = useWallet();

  useEffect(() => {
    if (isAuthenticated) {
      loadData();
    }
  }, [isAuthenticated, activeTab]);

  const loadData = async () => {
    try {
      setLoading(true);
      if (activeTab === 'reports') {
        // Load damage reports for user's assets
        const portfolio = await api.get('/users/me/portfolio');
        const allReports: DamageReport[] = [];
        
        for (const asset of portfolio.assets || []) {
          const assetReports = await api.get(`/damage/assets/${asset.assetId}/reports`);
          allReports.push(...assetReports);
        }
        
        setReports(allReports);
      } else {
        // Load liability allocations
        const userAllocations = await api.get('/damage/allocations/my');
        setAllocations(userAllocations);
      }
    } catch (err: any) {
      setError(err.message || 'Failed to load data');
    } finally {
      setLoading(false);
    }
  };

  if (!isAuthenticated) {
    return (
      <div className="container mx-auto px-4 py-8">
        <div className="text-center">
          <h1 className="text-2xl font-bold mb-4">Damage Reports</h1>
          <p className="text-gray-600">Please connect your wallet to view damage reports</p>
        </div>
      </div>
    );
  }

  return (
    <KYCGuard>
      <div className="container mx-auto px-4 py-8">
        <h1 className="text-3xl font-bold mb-8">Damage Reports & Liability</h1>

        <div className="flex space-x-4 mb-6">
          <button
            onClick={() => setActiveTab('reports')}
            className={`px-6 py-2 rounded-lg font-medium transition-colors ${
              activeTab === 'reports'
                ? 'bg-blue-600 text-white'
                : 'bg-gray-100 text-gray-700 hover:bg-gray-200'
            }`}
          >
            Damage Reports
          </button>
          <button
            onClick={() => setActiveTab('liability')}
            className={`px-6 py-2 rounded-lg font-medium transition-colors ${
              activeTab === 'liability'
                ? 'bg-blue-600 text-white'
                : 'bg-gray-100 text-gray-700 hover:bg-gray-200'
            }`}
          >
            My Liability
          </button>
        </div>

        {loading && (
          <div className="text-center py-12">
            <div className="inline-block animate-spin rounded-full h-8 w-8 border-b-2 border-blue-600"></div>
            <p className="mt-4 text-gray-600">Loading...</p>
          </div>
        )}

        {error && (
          <div className="bg-red-50 border border-red-200 rounded-lg p-4 mb-6">
            <p className="text-red-800">{error}</p>
          </div>
        )}

        {!loading && !error && activeTab === 'reports' && (
          <div className="space-y-4">
            {reports.length === 0 ? (
              <div className="text-center py-12 bg-gray-50 rounded-lg">
                <p className="text-gray-600">No damage reports found</p>
              </div>
            ) : (
              reports.map((report) => (
                <div key={report.id} className="bg-white border rounded-lg p-6 shadow-sm">
                  <div className="flex justify-between items-start mb-4">
                    <div>
                      <h3 className="text-lg font-semibold">{report.damage_type}</h3>
                      <p className="text-sm text-gray-500">Report ID: {report.id}</p>
                    </div>
                    <div className="text-right">
                      <span className={`px-3 py-1 rounded-full text-sm font-medium ${
                        report.severity === 'CRITICAL' ? 'bg-red-100 text-red-800' :
                        report.severity === 'MAJOR' ? 'bg-orange-100 text-orange-800' :
                        report.severity === 'MINOR' ? 'bg-yellow-100 text-yellow-800' :
                        'bg-gray-100 text-gray-800'
                      }`}>
                        {report.severity}
                      </span>
                      <p className="text-sm text-gray-500 mt-2">{report.status}</p>
                    </div>
                  </div>
                  <p className="text-gray-700 mb-4">{report.description}</p>
                  <div className="grid grid-cols-2 gap-4 text-sm">
                    <div>
                      <p className="text-gray-600">Estimated Cost</p>
                      <p className="font-medium">{report.estimated_cost ? `$${report.estimated_cost}` : 'TBD'}</p>
                    </div>
                    <div>
                      <p className="text-gray-600">Discovered</p>
                      <p className="font-medium">{new Date(report.discovery_timestamp).toLocaleDateString()}</p>
                    </div>
                  </div>
                </div>
              ))
            )}
          </div>
        )}

        {!loading && !error && activeTab === 'liability' && (
          <div className="space-y-4">
            {allocations.length === 0 ? (
              <div className="text-center py-12 bg-gray-50 rounded-lg">
                <p className="text-gray-600">No liability allocations</p>
              </div>
            ) : (
              allocations.map((allocation) => (
                <div key={allocation.id} className="bg-white border rounded-lg p-6 shadow-sm">
                  <div className="flex justify-between items-start mb-4">
                    <div>
                      <h3 className="text-lg font-semibold">Liability Allocation</h3>
                      <p className="text-sm text-gray-500">ID: {allocation.id}</p>
                    </div>
                    <span className={`px-3 py-1 rounded-full text-sm font-medium ${
                      allocation.status === 'PAID' ? 'bg-green-100 text-green-800' :
                      allocation.status === 'PENDING' ? 'bg-yellow-100 text-yellow-800' :
                      'bg-red-100 text-red-800'
                    }`}>
                      {allocation.status}
                    </span>
                  </div>
                  <div className="grid grid-cols-3 gap-4">
                    <div>
                      <p className="text-sm text-gray-600">Liability %</p>
                      <p className="text-lg font-semibold">{allocation.liability_percentage}%</p>
                    </div>
                    <div>
                      <p className="text-sm text-gray-600">Amount Owed</p>
                      <p className="text-lg font-semibold">${allocation.amount_owed}</p>
                    </div>
                    <div>
                      <p className="text-sm text-gray-600">Amount Paid</p>
                      <p className="text-lg font-semibold">${allocation.amount_paid}</p>
                    </div>
                  </div>
                  {allocation.due_date && (
                    <div className="mt-4 pt-4 border-t">
                      <p className="text-sm text-gray-600">Due Date</p>
                      <p className="font-medium">{new Date(allocation.due_date).toLocaleDateString()}</p>
                    </div>
                  )}
                </div>
              ))
            )}
          </div>
        )}
      </div>
    </KYCGuard>
  );
}
