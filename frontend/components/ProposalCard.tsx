'use client';

import { Proposal, ProposalStatus, ProposalType } from '@/lib/types';
import Link from 'next/link';

interface ProposalCardProps {
  proposal: Proposal;
}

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

export default function ProposalCard({ proposal }: ProposalCardProps) {
  const votingEndDate = new Date(proposal.votingEndTime);
  const isActive = proposal.status === ProposalStatus.ACTIVE;
  const timeRemaining = isActive ? votingEndDate.getTime() - Date.now() : 0;
  const daysRemaining = Math.ceil(timeRemaining / (1000 * 60 * 60 * 24));

  const votesForPercentage = proposal.voteTally.totalVotingPower > 0
    ? (proposal.voteTally.votesFor / proposal.voteTally.totalVotingPower) * 100
    : 0;

  const votesAgainstPercentage = proposal.voteTally.totalVotingPower > 0
    ? (proposal.voteTally.votesAgainst / proposal.voteTally.totalVotingPower) * 100
    : 0;

  return (
    <Link href={`/governance/${proposal.id}`}>
      <div className="bg-white rounded-lg shadow-md p-6 hover:shadow-lg transition-shadow cursor-pointer">
        <div className="flex justify-between items-start mb-4">
          <div className="flex-1">
            <div className="flex items-center gap-2 mb-2">
              <span className={`px-2 py-1 rounded text-xs font-medium ${statusColors[proposal.status]}`}>
                {proposal.status}
              </span>
              <span className="px-2 py-1 rounded text-xs font-medium bg-gray-100 text-gray-700">
                {proposalTypeLabels[proposal.proposalType]}
              </span>
            </div>
            <h3 className="text-xl font-semibold text-gray-900 mb-2">
              {proposal.title}
            </h3>
            <p className="text-gray-600 text-sm line-clamp-2">
              {proposal.description}
            </p>
          </div>
        </div>

        {/* Voting Progress */}
        <div className="mb-4">
          <div className="flex justify-between text-sm text-gray-600 mb-2">
            <span>For: {votesForPercentage.toFixed(1)}%</span>
            <span>Against: {votesAgainstPercentage.toFixed(1)}%</span>
          </div>
          <div className="w-full bg-gray-200 rounded-full h-2 overflow-hidden">
            <div className="flex h-full">
              <div
                className="bg-green-500"
                style={{ width: `${votesForPercentage}%` }}
              />
              <div
                className="bg-red-500"
                style={{ width: `${votesAgainstPercentage}%` }}
              />
            </div>
          </div>
        </div>

        {/* Quorum Progress */}
        <div className="mb-4">
          <div className="flex justify-between text-sm text-gray-600 mb-1">
            <span>Quorum</span>
            <span>
              {((proposal.voteTally.votesFor + proposal.voteTally.votesAgainst) / proposal.voteTally.totalVotingPower * 100).toFixed(1)}% / {(proposal.voteTally.quorumRequired * 100).toFixed(0)}%
            </span>
          </div>
          <div className="w-full bg-gray-200 rounded-full h-1.5">
            <div
              className={`h-full rounded-full ${proposal.voteTally.quorumReached ? 'bg-green-500' : 'bg-blue-500'}`}
              style={{
                width: `${Math.min(100, ((proposal.voteTally.votesFor + proposal.voteTally.votesAgainst) / proposal.voteTally.totalVotingPower * 100))}%`
              }}
            />
          </div>
        </div>

        {/* Footer */}
        <div className="flex justify-between items-center text-sm text-gray-500">
          <span>
            Proposed by {proposal.proposer.slice(0, 6)}...{proposal.proposer.slice(-4)}
          </span>
          {isActive && daysRemaining > 0 && (
            <span className="font-medium text-blue-600">
              {daysRemaining} {daysRemaining === 1 ? 'day' : 'days'} remaining
            </span>
          )}
          {isActive && daysRemaining <= 0 && (
            <span className="font-medium text-orange-600">
              Voting ends soon
            </span>
          )}
          {!isActive && (
            <span>
              Ended {new Date(proposal.votingEndTime).toLocaleDateString()}
            </span>
          )}
        </div>
      </div>
    </Link>
  );
}
