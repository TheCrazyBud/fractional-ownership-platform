'use client';

import { useState, useEffect } from 'react';
import { Proposal, ProposalStatus, ProposalType } from '@/lib/types';
import { api } from '@/lib/api';
import ProposalCard from '@/components/ProposalCard';
import ProposalFilters from '@/components/ProposalFilters';

export default function GovernancePage() {
  const [proposals, setProposals] = useState<Proposal[]>([]);
  const [filteredProposals, setFilteredProposals] = useState<Proposal[]>([]);
  const [isLoading, setIsLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [selectedStatus, setSelectedStatus] = useState<ProposalStatus | 'ALL'>('ALL');
  const [selectedType, setSelectedType] = useState<ProposalType | 'ALL'>('ALL');
  const [activeTab, setActiveTab] = useState<'active' | 'all'>('active');

  useEffect(() => {
    loadProposals();
  }, [activeTab]);

  useEffect(() => {
    filterProposals();
  }, [proposals, selectedStatus, selectedType]);

  const loadProposals = async () => {
    setIsLoading(true);
    setError(null);

    try {
      let data: Proposal[];
      if (activeTab === 'active') {
        // Load only active proposals
        const response = await fetch('/api/proposals/active');
        if (!response.ok) {
          throw new Error('Failed to load active proposals');
        }
        data = await response.json();
      } else {
        // Load all proposals
        const result = await api.governance.getProposals();
        data = result as Proposal[];
      }
      setProposals(data);
    } catch (err: any) {
      console.error('Error loading proposals:', err);
      setError(err.message || 'Failed to load proposals');
      setProposals([]);
    } finally {
      setIsLoading(false);
    }
  };

  const filterProposals = () => {
    let filtered = [...proposals];

    if (selectedStatus !== 'ALL') {
      filtered = filtered.filter((p) => p.status === selectedStatus);
    }

    if (selectedType !== 'ALL') {
      filtered = filtered.filter((p) => p.proposalType === selectedType);
    }

    setFilteredProposals(filtered);
  };

  return (
    <div className="container mx-auto px-4 py-8">
      {/* Header */}
      <div className="mb-8">
        <h1 className="text-3xl font-bold mb-2">Governance</h1>
        <p className="text-gray-600">
          Participate in asset governance and voting. Vote on proposals to shape the future of your co-owned assets.
        </p>
      </div>

      {/* Tabs */}
      <div className="mb-6">
        <div className="border-b border-gray-200">
          <nav className="-mb-px flex space-x-8">
            <button
              onClick={() => setActiveTab('active')}
              className={`py-4 px-1 border-b-2 font-medium text-sm ${
                activeTab === 'active'
                  ? 'border-blue-500 text-blue-600'
                  : 'border-transparent text-gray-500 hover:text-gray-700 hover:border-gray-300'
              }`}
            >
              Active Proposals
            </button>
            <button
              onClick={() => setActiveTab('all')}
              className={`py-4 px-1 border-b-2 font-medium text-sm ${
                activeTab === 'all'
                  ? 'border-blue-500 text-blue-600'
                  : 'border-transparent text-gray-500 hover:text-gray-700 hover:border-gray-300'
              }`}
            >
              All Proposals
            </button>
          </nav>
        </div>
      </div>

      {/* Filters */}
      {activeTab === 'all' && (
        <ProposalFilters
          selectedStatus={selectedStatus}
          selectedType={selectedType}
          onStatusChange={setSelectedStatus}
          onTypeChange={setSelectedType}
        />
      )}

      {/* Loading State */}
      {isLoading && (
        <div className="text-center py-12">
          <div className="inline-block animate-spin rounded-full h-12 w-12 border-b-2 border-blue-600"></div>
          <p className="mt-4 text-gray-600">Loading proposals...</p>
        </div>
      )}

      {/* Error State */}
      {error && (
        <div className="bg-red-50 border border-red-200 rounded-lg p-4 mb-6">
          <p className="text-red-700">{error}</p>
          <button
            onClick={loadProposals}
            className="mt-2 text-sm text-red-600 hover:text-red-800 underline"
          >
            Try again
          </button>
        </div>
      )}

      {/* Empty State */}
      {!isLoading && !error && filteredProposals.length === 0 && (
        <div className="text-center py-12 bg-gray-50 rounded-lg">
          <svg
            className="mx-auto h-12 w-12 text-gray-400"
            fill="none"
            stroke="currentColor"
            viewBox="0 0 24 24"
          >
            <path
              strokeLinecap="round"
              strokeLinejoin="round"
              strokeWidth={2}
              d="M9 12h6m-6 4h6m2 5H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z"
            />
          </svg>
          <h3 className="mt-2 text-sm font-medium text-gray-900">No proposals found</h3>
          <p className="mt-1 text-sm text-gray-500">
            {activeTab === 'active'
              ? 'There are no active proposals at the moment.'
              : 'No proposals match your filters.'}
          </p>
        </div>
      )}

      {/* Proposals Grid */}
      {!isLoading && !error && filteredProposals.length > 0 && (
        <div className="grid grid-cols-1 gap-6">
          {filteredProposals.map((proposal) => (
            <ProposalCard key={proposal.id} proposal={proposal} />
          ))}
        </div>
      )}

      {/* Stats Summary */}
      {!isLoading && !error && proposals.length > 0 && (
        <div className="mt-8 grid grid-cols-1 md:grid-cols-4 gap-4">
          <div className="bg-white rounded-lg shadow p-4">
            <p className="text-sm text-gray-600">Total Proposals</p>
            <p className="text-2xl font-bold text-gray-900">{proposals.length}</p>
          </div>
          <div className="bg-white rounded-lg shadow p-4">
            <p className="text-sm text-gray-600">Active</p>
            <p className="text-2xl font-bold text-blue-600">
              {proposals.filter((p) => p.status === ProposalStatus.ACTIVE).length}
            </p>
          </div>
          <div className="bg-white rounded-lg shadow p-4">
            <p className="text-sm text-gray-600">Passed</p>
            <p className="text-2xl font-bold text-green-600">
              {proposals.filter((p) => p.status === ProposalStatus.PASSED).length}
            </p>
          </div>
          <div className="bg-white rounded-lg shadow p-4">
            <p className="text-sm text-gray-600">Executed</p>
            <p className="text-2xl font-bold text-purple-600">
              {proposals.filter((p) => p.status === ProposalStatus.EXECUTED).length}
            </p>
          </div>
        </div>
      )}
    </div>
  );
}
