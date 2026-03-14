'use client';

import { useState, useEffect } from 'react';
import { useParams, useRouter } from 'next/navigation';
import { useWallet } from '@/lib/wallet';
import { Proposal, ProposalStatus, ProposalType } from '@/lib/types';
import { api } from '@/lib/api';
import VotingInterface from '@/components/VotingInterface';
import Link from 'next/link';

const proposalTypeLabels: Record<ProposalType, string> = {
  [ProposalType.MAINTENANCE]: 'Maintenance',
  [ProposalType.USAGE_SCHEDULING]: 'Usage Scheduling',
  [ProposalType.ASSET_SALE]: 'Asset Sale',
  [ProposalType.FEE_ADJUSTMENT]: 'Fee Adjustment',
  [ProposalType.GOVERNANCE_CHANGE]: 'Governance Change',
};

const statusColors: Record<ProposalStatus, string> = {
  [ProposalStatus.ACTIVE]: 'bg-blue-100 text-blue-800',
  [ProposalStatus.PASSED]: 'bg-green-100 text-green-800',
  [ProposalStatus.REJECTED]: 'bg-red-100 text-red-800',
  [ProposalStatus.EXECUTED]: 'bg-purple-100 text-purple-800',
  [ProposalStatus.CANCELLED]: 'bg-gray-100 text-gray-800',
};

interface Vote {
  id: string;
  voter_address: string;
  support: boolean;
  voting_power: number;
  voted_at: string;
}

export default function ProposalDetailPage() {
  const params = useParams();
  const router = useRouter();
  const { address } = useWallet();
  const proposalId = params.id as string;

  const [proposal, setProposal] = useState<Proposal | null>(null);
  const [votes, setVotes] = useState<Vote[]>([]);
  const [userVotingPower, setUserVotingPower] = useState<number>(0);
  const [hasVoted, setHasVoted] = useState(false);
  const [isLoading, setIsLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    loadProposalData();
  }, [proposalId, address]);

  const loadProposalData = async () => {
    setIsLoading(true);
    setError(null);

    try {
      // Load proposal
      const proposalData = await api.governance.getProposal(proposalId);
      setProposal(proposalData as Proposal);

      // Load votes
      const votesData = (await api.governance.getVotes(proposalId)) as Vote[];
      setVotes(votesData);

      // Check if user has voted
      if (address) {
        const userVote = votesData.find((v: Vote) => v.voter_address === address);
        setHasVoted(!!userVote);

        // Load user's voting power
        try {
          const votingPowerData = (await api.governance.getVotingPower(proposalId, address)) as { voting_power: number };
          setUserVotingPower(votingPowerData.voting_power || 0);
        } catch (err) {
          console.error('Error loading voting power:', err);
          setUserVotingPower(0);
        }
      }
    } catch (err: any) {
      console.error('Error loading proposal:', err);
      setError(err.message || 'Failed to load proposal');
    } finally {
      setIsLoading(false);
    }
  };

  const handleVoteSuccess = () => {
    // Reload proposal data after voting
    loadProposalData();
  };

  if (isLoading) {
    return (
      <div className="container mx-auto px-4 py-8">
        <div className="text-center py-12">
          <div className="inline-block animate-spin rounded-full h-12 w-12 border-b-2 border-blue-600"></div>
          <p className="mt-4 text-gray-600">Loading proposal...</p>
        </div>
      </div>
    );
  }

  if (error || !proposal) {
    return (
      <div className="container mx-auto px-4 py-8">
        <div className="bg-red-50 border border-red-200 rounded-lg p-6">
          <p className="text-red-700">{error || 'Proposal not found'}</p>
          <button
            onClick={() => router.push('/governance')}
            className="mt-4 text-sm text-red-600 hover:text-red-800 underline"
          >
            Back to Governance
          </button>
        </div>
      </div>
    );
  }

  const votingEndDate = new Date(proposal.votingEndTime);
  const votingStartDate = new Date(proposal.votingStartTime);
  const isActive = proposal.status === ProposalStatus.ACTIVE;
  const timeRemaining = isActive ? votingEndDate.getTime() - Date.now() : 0;
  const daysRemaining = Math.ceil(timeRemaining / (1000 * 60 * 60 * 24));

  const votesForPercentage = proposal.voteTally.totalVotingPower > 0
    ? (proposal.voteTally.votesFor / proposal.voteTally.totalVotingPower) * 100
    : 0;

  const votesAgainstPercentage = proposal.voteTally.totalVotingPower > 0
    ? (proposal.voteTally.votesAgainst / proposal.voteTally.totalVotingPower) * 100
    : 0;

  const participationRate = proposal.voteTally.totalVotingPower > 0
    ? ((proposal.voteTally.votesFor + proposal.voteTally.votesAgainst) / proposal.voteTally.totalVotingPower) * 100
    : 0;

  return (
    <div className="container mx-auto px-4 py-8">
      {/* Back Button */}
      <Link
        href="/governance"
        className="inline-flex items-center text-blue-600 hover:text-blue-800 mb-6"
      >
        <svg
          className="w-5 h-5 mr-2"
          fill="none"
          stroke="currentColor"
          viewBox="0 0 24 24"
        >
          <path
            strokeLinecap="round"
            strokeLinejoin="round"
            strokeWidth={2}
            d="M15 19l-7-7 7-7"
          />
        </svg>
        Back to Governance
      </Link>

      <div className="grid grid-cols-1 lg:grid-cols-3 gap-8">
        {/* Main Content */}
        <div className="lg:col-span-2">
          {/* Header */}
          <div className="bg-white rounded-lg shadow-md p-6 mb-6">
            <div className="flex items-center gap-2 mb-4">
              <span className={`px-3 py-1 rounded text-sm font-medium ${statusColors[proposal.status]}`}>
                {proposal.status}
              </span>
              <span className="px-3 py-1 rounded text-sm font-medium bg-gray-100 text-gray-700">
                {proposalTypeLabels[proposal.proposalType]}
              </span>
            </div>

            <h1 className="text-3xl font-bold text-gray-900 mb-4">
              {proposal.title}
            </h1>

            <div className="flex items-center text-sm text-gray-600 mb-4">
              <span>
                Proposed by {proposal.proposer.slice(0, 8)}...{proposal.proposer.slice(-6)}
              </span>
              <span className="mx-2">•</span>
              <span>{new Date(proposal.votingStartTime).toLocaleDateString()}</span>
            </div>

            {isActive && (
              <div className="bg-blue-50 border border-blue-200 rounded-lg p-4">
                <p className="text-blue-800 font-medium">
                  {daysRemaining > 0
                    ? `Voting ends in ${daysRemaining} ${daysRemaining === 1 ? 'day' : 'days'}`
                    : 'Voting ends soon'}
                </p>
                <p className="text-sm text-blue-600 mt-1">
                  Ends on {votingEndDate.toLocaleDateString()} at {votingEndDate.toLocaleTimeString()}
                </p>
              </div>
            )}
          </div>

          {/* Description */}
          <div className="bg-white rounded-lg shadow-md p-6 mb-6">
            <h2 className="text-xl font-semibold mb-4">Description</h2>
            <p className="text-gray-700 whitespace-pre-wrap">{proposal.description}</p>
          </div>

          {/* Voting Results */}
          <div className="bg-white rounded-lg shadow-md p-6 mb-6">
            <h2 className="text-xl font-semibold mb-4">Voting Results</h2>

            {/* Vote Distribution */}
            <div className="mb-6">
              <div className="flex justify-between text-sm text-gray-600 mb-2">
                <span className="font-medium">For: {votesForPercentage.toFixed(2)}%</span>
                <span className="font-medium">Against: {votesAgainstPercentage.toFixed(2)}%</span>
              </div>
              <div className="w-full bg-gray-200 rounded-full h-4 overflow-hidden">
                <div className="flex h-full">
                  <div
                    className="bg-green-500 flex items-center justify-center text-xs text-white font-medium"
                    style={{ width: `${votesForPercentage}%` }}
                  >
                    {votesForPercentage > 10 && `${votesForPercentage.toFixed(0)}%`}
                  </div>
                  <div
                    className="bg-red-500 flex items-center justify-center text-xs text-white font-medium"
                    style={{ width: `${votesAgainstPercentage}%` }}
                  >
                    {votesAgainstPercentage > 10 && `${votesAgainstPercentage.toFixed(0)}%`}
                  </div>
                </div>
              </div>
            </div>

            {/* Quorum */}
            <div className="mb-6">
              <div className="flex justify-between text-sm text-gray-600 mb-2">
                <span className="font-medium">Quorum Progress</span>
                <span className="font-medium">
                  {participationRate.toFixed(2)}% / {(proposal.voteTally.quorumRequired * 100).toFixed(0)}%
                </span>
              </div>
              <div className="w-full bg-gray-200 rounded-full h-3">
                <div
                  className={`h-full rounded-full ${proposal.voteTally.quorumReached ? 'bg-green-500' : 'bg-blue-500'}`}
                  style={{ width: `${Math.min(100, participationRate)}%` }}
                />
              </div>
              {proposal.voteTally.quorumReached ? (
                <p className="text-sm text-green-600 mt-2">✓ Quorum reached</p>
              ) : (
                <p className="text-sm text-gray-600 mt-2">Quorum not yet reached</p>
              )}
            </div>

            {/* Stats Grid */}
            <div className="grid grid-cols-2 gap-4">
              <div className="bg-gray-50 rounded p-3">
                <p className="text-sm text-gray-600">Total Votes</p>
                <p className="text-xl font-bold text-gray-900">{votes.length}</p>
              </div>
              <div className="bg-gray-50 rounded p-3">
                <p className="text-sm text-gray-600">Participation</p>
                <p className="text-xl font-bold text-gray-900">{participationRate.toFixed(1)}%</p>
              </div>
            </div>
          </div>

          {/* Vote History */}
          <div className="bg-white rounded-lg shadow-md p-6">
            <h2 className="text-xl font-semibold mb-4">Vote History</h2>
            {votes.length === 0 ? (
              <p className="text-gray-500 text-center py-4">No votes cast yet</p>
            ) : (
              <div className="space-y-3">
                {votes.map((vote) => (
                  <div
                    key={vote.id}
                    className="flex items-center justify-between p-3 bg-gray-50 rounded"
                  >
                    <div className="flex items-center gap-3">
                      <span
                        className={`px-2 py-1 rounded text-xs font-medium ${
                          vote.support
                            ? 'bg-green-100 text-green-800'
                            : 'bg-red-100 text-red-800'
                        }`}
                      >
                        {vote.support ? 'FOR' : 'AGAINST'}
                      </span>
                      <span className="text-sm text-gray-700">
                        {vote.voter_address.slice(0, 8)}...{vote.voter_address.slice(-6)}
                      </span>
                    </div>
                    <div className="text-right">
                      <p className="text-sm font-medium text-gray-900">
                        {(vote.voting_power * 100).toFixed(2)}%
                      </p>
                      <p className="text-xs text-gray-500">
                        {new Date(vote.voted_at).toLocaleDateString()}
                      </p>
                    </div>
                  </div>
                ))}
              </div>
            )}
          </div>
        </div>

        {/* Sidebar */}
        <div className="lg:col-span-1">
          {/* Voting Interface */}
          {isActive && (
            <div className="mb-6">
              <VotingInterface
                proposalId={proposalId}
                hasVoted={hasVoted}
                userVotingPower={userVotingPower}
                onVoteSuccess={handleVoteSuccess}
              />
            </div>
          )}

          {/* Proposal Info */}
          <div className="bg-white rounded-lg shadow-md p-6">
            <h3 className="text-lg font-semibold mb-4">Proposal Information</h3>
            <dl className="space-y-3">
              <div>
                <dt className="text-sm text-gray-600">Proposal ID</dt>
                <dd className="text-sm font-mono text-gray-900 break-all">{proposal.id}</dd>
              </div>
              <div>
                <dt className="text-sm text-gray-600">Asset ID</dt>
                <dd className="text-sm font-mono text-gray-900 break-all">
                  <Link
                    href={`/assets/${proposal.assetId}`}
                    className="text-blue-600 hover:text-blue-800"
                  >
                    {proposal.assetId}
                  </Link>
                </dd>
              </div>
              <div>
                <dt className="text-sm text-gray-600">Voting Start</dt>
                <dd className="text-sm text-gray-900">
                  {votingStartDate.toLocaleDateString()} {votingStartDate.toLocaleTimeString()}
                </dd>
              </div>
              <div>
                <dt className="text-sm text-gray-600">Voting End</dt>
                <dd className="text-sm text-gray-900">
                  {votingEndDate.toLocaleDateString()} {votingEndDate.toLocaleTimeString()}
                </dd>
              </div>
              <div>
                <dt className="text-sm text-gray-600">Quorum Required</dt>
                <dd className="text-sm text-gray-900">
                  {(proposal.voteTally.quorumRequired * 100).toFixed(0)}%
                </dd>
              </div>
            </dl>
          </div>
        </div>
      </div>
    </div>
  );
}
