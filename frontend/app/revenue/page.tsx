'use client';

import { useEffect, useState } from 'react';
import { useWallet } from '@/lib/wallet';
import { api } from '@/lib/api';

interface Distribution {
  id: string;
  asset_id: string;
  distribution_period: string;
  total_revenue: string;
  distributable_amount: string;
  status: string;
  distributed_at: string | null;
}

export default function RevenuePage() {
  const [distributions, setDistributions] = useState<Distribution[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [totalRevenue, setTotalRevenue] = useState<string>('0');

  const { isAuthenticated, address: walletAddress } = useWallet();

  useEffect(() => {
    if (isAuthenticated && walletAddress) {
      loadRevenue();
    }
  }, [isAuthenticated, walletAddress]);

  const loadRevenue = async () => {
    try {
      setLoading(true);
      // Load user's portfolio to get assets
      const portfolio: any = await api.get(`/users/me/portfolio`);
      
      // Load distributions for each asset
      const allDistributions: Distribution[] = [];
      let total = 0;

      for (const asset of portfolio.assets || []) {
        const assetDistributions: any = await api.get(`/assets/${asset.assetId}/revenue`);
        allDistributions.push(...assetDistributions);
        total += parseFloat(asset.revenueReceived || '0');
      }

      setDistributions(allDistributions);
      setTotalRevenue(total.toFixed(2));
    } catch (err: any) {
      setError(err.message || 'Failed to load revenue data');
    } finally {
      setLoading(false);
    }
  };

  if (!isAuthenticated) {
    return (
      <div className="container mx-auto px-4 py-8">
        <div className="text-center">
          <h1 className="text-2xl font-bold mb-4">Revenue & Distributions</h1>
          <p className="text-gray-600">Please connect your wallet to view revenue</p>
        </div>
      </div>
    );
  }

  return (
    <div className="container mx-auto px-4 py-8">
        <h1 className="text-3xl font-bold mb-8">Revenue & Distributions</h1>

        <div className="bg-gradient-to-r from-blue-500 to-blue-600 rounded-lg p-6 mb-8 text-white">
          <h2 className="text-lg font-medium mb-2">Total Revenue Received</h2>
          <p className="text-4xl font-bold">${totalRevenue}</p>
        </div>

        {loading && (
          <div className="text-center py-12">
            <div className="inline-block animate-spin rounded-full h-8 w-8 border-b-2 border-blue-600"></div>
            <p className="mt-4 text-gray-600">Loading distributions...</p>
          </div>
        )}

        {error && (
          <div className="bg-red-50 border border-red-200 rounded-lg p-4 mb-6">
            <p className="text-red-800">{error}</p>
          </div>
        )}

        {!loading && !error && distributions.length === 0 && (
          <div className="text-center py-12 bg-gray-50 rounded-lg">
            <p className="text-gray-600">No revenue distributions yet</p>
          </div>
        )}

        {!loading && !error && distributions.length > 0 && (
          <div className="space-y-4">
            <h2 className="text-xl font-semibold mb-4">Distribution History</h2>
            {distributions.map((dist) => (
              <div key={dist.id} className="bg-white border rounded-lg p-6 shadow-sm">
                <div className="flex justify-between items-start mb-4">
                  <div>
                    <h3 className="text-lg font-semibold">{dist.distribution_period}</h3>
                    <p className="text-sm text-gray-500">Distribution ID: {dist.id}</p>
                  </div>
                  <span className={`px-3 py-1 rounded-full text-sm font-medium ${
                    dist.status === 'COMPLETED' ? 'bg-green-100 text-green-800' :
                    dist.status === 'PENDING' ? 'bg-yellow-100 text-yellow-800' :
                    'bg-gray-100 text-gray-800'
                  }`}>
                    {dist.status}
                  </span>
                </div>
                <div className="grid grid-cols-3 gap-4">
                  <div>
                    <p className="text-sm text-gray-600">Total Revenue</p>
                    <p className="text-lg font-semibold">${dist.total_revenue}</p>
                  </div>
                  <div>
                    <p className="text-sm text-gray-600">Distributable</p>
                    <p className="text-lg font-semibold">${dist.distributable_amount}</p>
                  </div>
                  <div>
                    <p className="text-sm text-gray-600">Distributed</p>
                    <p className="text-lg font-semibold">
                      {dist.distributed_at ? new Date(dist.distributed_at).toLocaleDateString() : 'Pending'}
                    </p>
                  </div>
                </div>
              </div>
            ))}
          </div>
        )}
      </div>
  );
}
