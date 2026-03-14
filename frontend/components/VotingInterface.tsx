'use client';

import { useState } from 'react';
import { useWallet } from '@solana/wallet-adapter-react';
import { api } from '@/lib/api';

interface VotingInterfaceProps {
  proposalId: string;
  hasVoted: boolean;
  userVotingPower: number;
  onVoteSuccess: () => void;
}

export default function VotingInterface({
  proposalId,
  hasVoted,
  userVotingPower,
  onVoteSuccess,
}: VotingInterfaceProps) {
  const { publicKey, signMessage } = useWallet();
  const [isVoting, setIsVoting] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const handleVote = async (support: boolean) => {
    if (!publicKey || !signMessage) {
      setError('Please connect your wallet to vote');
      return;
    }

    if (userVotingPower === 0) {
      setError('You do not have voting power for this proposal');
      return;
    }

    setIsVoting(true);
    setError(null);

    try {
      // Create message to sign
      const message = `Vote ${support ? 'FOR' : 'AGAINST'} proposal ${proposalId}`;
      const encodedMessage = new TextEncoder().encode(message);
      const signature = await signMessage(encodedMessage);
      const signatureBase64 = Buffer.from(signature).toString('base64');

      // Submit vote
      await api.governance.vote(proposalId, {
        support,
        signature: signatureBase64,
      });

      onVoteSuccess();
    } catch (err: any) {
      console.error('Error voting:', err);
      setError(err.message || 'Failed to submit vote');
    } finally {
      setIsVoting(false);
    }
  };

  if (hasVoted) {
    return (
      <div className="bg-gray-50 rounded-lg p-6 text-center">
        <div className="text-green-600 mb-2">
          <svg
            className="w-12 h-12 mx-auto"
            fill="none"
            stroke="currentColor"
            viewBox="0 0 24 24"
          >
            <path
              strokeLinecap="round"
              strokeLinejoin="round"
              strokeWidth={2}
              d="M9 12l2 2 4-4m6 2a9 9 0 11-18 0 9 9 0 0118 0z"
            />
          </svg>
        </div>
        <p className="text-gray-700 font-medium">You have already voted on this proposal</p>
      </div>
    );
  }

  if (!publicKey) {
    return (
      <div className="bg-yellow-50 rounded-lg p-6 text-center">
        <p className="text-gray-700">Please connect your wallet to vote</p>
      </div>
    );
  }

  if (userVotingPower === 0) {
    return (
      <div className="bg-gray-50 rounded-lg p-6 text-center">
        <p className="text-gray-700">You do not have voting power for this proposal</p>
        <p className="text-sm text-gray-500 mt-2">
          You must own tokens of this asset to vote
        </p>
      </div>
    );
  }

  return (
    <div className="bg-white rounded-lg border border-gray-200 p-6">
      <h3 className="text-lg font-semibold mb-4">Cast Your Vote</h3>
      
      <div className="mb-4 p-3 bg-blue-50 rounded">
        <p className="text-sm text-gray-700">
          Your voting power: <span className="font-semibold">{(userVotingPower * 100).toFixed(2)}%</span>
        </p>
      </div>

      {error && (
        <div className="mb-4 p-3 bg-red-50 border border-red-200 rounded">
          <p className="text-sm text-red-700">{error}</p>
        </div>
      )}

      <div className="flex gap-4">
        <button
          onClick={() => handleVote(true)}
          disabled={isVoting}
          className="flex-1 bg-green-600 text-white py-3 px-6 rounded-lg font-medium hover:bg-green-700 disabled:bg-gray-300 disabled:cursor-not-allowed transition-colors"
        >
          {isVoting ? 'Voting...' : 'Vote For'}
        </button>
        <button
          onClick={() => handleVote(false)}
          disabled={isVoting}
          className="flex-1 bg-red-600 text-white py-3 px-6 rounded-lg font-medium hover:bg-red-700 disabled:bg-gray-300 disabled:cursor-not-allowed transition-colors"
        >
          {isVoting ? 'Voting...' : 'Vote Against'}
        </button>
      </div>
    </div>
  );
}
