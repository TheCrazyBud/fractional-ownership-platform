'use client';

import { useEffect, useState } from 'react';
import { useWallet } from '@/lib/wallet';
import { api } from '@/lib/api';

interface PlatformStats {
  totalUsers: number;
  totalAssets: number;
  totalTransactions: number;
  totalVolume: string;
  pendingVerifications: number;
  activeDamageReports: number;
}

export default function AdminPage() {
  const [stats, setStats] = useState<PlatformStats | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [activeSection, setActiveSection] = useState<'overview' | 'users' | 'assets' | 'compliance'>('overview');

  const { isAuthenticated } = useWallet();

  useEffect(() => {
    if (isAuthenticated) {
      loadStats();
    }
  }, [isAuthenticated]);

  const loadStats = async () => {
    try {
      setLoading(true);
      // In production, this would call admin-specific endpoints
      // For now, we'll show a placeholder
      setStats({
        totalUsers: 0,
        totalAssets: 0,
        totalTransactions: 0,
        totalVolume: '0',
        pendingVerifications: 0,
        activeDamageReports: 0,
      });
    } catch (err: any) {
      setError(err.message || 'Failed to load admin stats');
    } finally {
      setLoading(false);
    }
  };

  if (!isAuthenticated) {
    return (
      <div className="container mx-auto px-4 py-8">
        <div className="text-center">
          <h1 className="text-2xl font-bold mb-4">Admin Dashboard</h1>
          <p className="text-gray-600">Please connect your wallet to access admin panel</p>
        </div>
      </div>
    );
  }

  return (
    <div className="container mx-auto px-4 py-8">
      <h1 className="text-3xl font-bold mb-8">Admin Dashboard</h1>

      <div className="bg-yellow-50 border border-yellow-200 rounded-lg p-4 mb-8">
        <p className="text-yellow-800">
          <strong>Note:</strong> This is an admin interface. Access is restricted to platform administrators.
        </p>
      </div>

      <div className="flex space-x-4 mb-8">
        <button
          onClick={() => setActiveSection('overview')}
          className={`px-6 py-2 rounded-lg font-medium transition-colors ${
            activeSection === 'overview'
              ? 'bg-blue-600 text-white'
              : 'bg-gray-100 text-gray-700 hover:bg-gray-200'
          }`}
        >
          Overview
        </button>
        <button
          onClick={() => setActiveSection('users')}
          className={`px-6 py-2 rounded-lg font-medium transition-colors ${
            activeSection === 'users'
              ? 'bg-blue-600 text-white'
              : 'bg-gray-100 text-gray-700 hover:bg-gray-200'
          }`}
        >
          Users
        </button>
        <button
          onClick={() => setActiveSection('assets')}
          className={`px-6 py-2 rounded-lg font-medium transition-colors ${
            activeSection === 'assets'
              ? 'bg-blue-600 text-white'
              : 'bg-gray-100 text-gray-700 hover:bg-gray-200'
          }`}
        >
          Assets
        </button>
        <button
          onClick={() => setActiveSection('compliance')}
          className={`px-6 py-2 rounded-lg font-medium transition-colors ${
            activeSection === 'compliance'
              ? 'bg-blue-600 text-white'
              : 'bg-gray-100 text-gray-700 hover:bg-gray-200'
          }`}
        >
          Compliance
        </button>
      </div>

      {loading && (
        <div className="text-center py-12">
          <div className="inline-block animate-spin rounded-full h-8 w-8 border-b-2 border-blue-600"></div>
          <p className="mt-4 text-gray-600">Loading admin data...</p>
        </div>
      )}

      {error && (
        <div className="bg-red-50 border border-red-200 rounded-lg p-4 mb-6">
          <p className="text-red-800">{error}</p>
        </div>
      )}

      {!loading && !error && activeSection === 'overview' && stats && (
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
          <div className="bg-white border rounded-lg p-6 shadow-sm">
            <h3 className="text-gray-600 text-sm font-medium mb-2">Total Users</h3>
            <p className="text-3xl font-bold">{stats.totalUsers}</p>
          </div>
          <div className="bg-white border rounded-lg p-6 shadow-sm">
            <h3 className="text-gray-600 text-sm font-medium mb-2">Total Assets</h3>
            <p className="text-3xl font-bold">{stats.totalAssets}</p>
          </div>
          <div className="bg-white border rounded-lg p-6 shadow-sm">
            <h3 className="text-gray-600 text-sm font-medium mb-2">Total Transactions</h3>
            <p className="text-3xl font-bold">{stats.totalTransactions}</p>
          </div>
          <div className="bg-white border rounded-lg p-6 shadow-sm">
            <h3 className="text-gray-600 text-sm font-medium mb-2">Total Volume</h3>
            <p className="text-3xl font-bold">${stats.totalVolume}</p>
          </div>
          <div className="bg-white border rounded-lg p-6 shadow-sm">
            <h3 className="text-gray-600 text-sm font-medium mb-2">Pending Verifications</h3>
            <p className="text-3xl font-bold text-yellow-600">{stats.pendingVerifications}</p>
          </div>
          <div className="bg-white border rounded-lg p-6 shadow-sm">
            <h3 className="text-gray-600 text-sm font-medium mb-2">Active Damage Reports</h3>
            <p className="text-3xl font-bold text-red-600">{stats.activeDamageReports}</p>
          </div>
        </div>
      )}

      {!loading && !error && activeSection === 'users' && (
        <div className="bg-white border rounded-lg p-6 shadow-sm">
          <h2 className="text-xl font-semibold mb-4">User Management</h2>
          <p className="text-gray-600">User management features will be implemented here.</p>
          <ul className="mt-4 space-y-2 text-sm text-gray-600">
            <li>• View all registered users</li>
            <li>• Review KYC status</li>
            <li>• Manage user permissions</li>
            <li>• View user activity logs</li>
          </ul>
        </div>
      )}

      {!loading && !error && activeSection === 'assets' && (
        <div className="bg-white border rounded-lg p-6 shadow-sm">
          <h2 className="text-xl font-semibold mb-4">Asset Management</h2>
          <p className="text-gray-600">Asset management features will be implemented here.</p>
          <ul className="mt-4 space-y-2 text-sm text-gray-600">
            <li>• Review pending asset verifications</li>
            <li>• Approve/reject asset listings</li>
            <li>• Monitor asset performance</li>
            <li>• Manage asset documentation</li>
          </ul>
        </div>
      )}

      {!loading && !error && activeSection === 'compliance' && (
        <div className="bg-white border rounded-lg p-6 shadow-sm">
          <h2 className="text-xl font-semibold mb-4">Compliance Monitoring</h2>
          <p className="text-gray-600">Compliance monitoring features will be implemented here.</p>
          <ul className="mt-4 space-y-2 text-sm text-gray-600">
            <li>• Review KYC/AML screenings</li>
            <li>• Monitor sanctions screening</li>
            <li>• Generate compliance reports</li>
            <li>• Track regulatory filings</li>
            <li>• Manage BOI reporting</li>
            <li>• Review SAR filings</li>
          </ul>
        </div>
      )}
    </div>
  );
}
