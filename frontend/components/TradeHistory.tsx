'use client';

import { Trade } from '@/lib/types';
import { formatUSD, formatNumber } from '@/lib/utils';

interface TradeHistoryProps {
  trades: Trade[];
  isLoading?: boolean;
}

export default function TradeHistory({ trades, isLoading }: TradeHistoryProps) {
  const formatTimestamp = (timestamp: string) => {
    const date = new Date(timestamp);
    const now = new Date();
    const diffMs = now.getTime() - date.getTime();
    const diffMins = Math.floor(diffMs / 60000);
    const diffHours = Math.floor(diffMs / 3600000);
    const diffDays = Math.floor(diffMs / 86400000);

    if (diffMins < 1) return 'Just now';
    if (diffMins < 60) return `${diffMins}m ago`;
    if (diffHours < 24) return `${diffHours}h ago`;
    if (diffDays < 7) return `${diffDays}d ago`;
    return date.toLocaleDateString();
  };

  if (isLoading) {
    return (
      <div className="bg-white rounded-lg shadow-md p-6">
        <h2 className="text-xl font-bold text-gray-900 mb-4">Recent Trades</h2>
        <div className="space-y-3">
          {[1, 2, 3].map((i) => (
            <div key={i} className="animate-pulse">
              <div className="h-16 bg-gray-200 rounded"></div>
            </div>
          ))}
        </div>
      </div>
    );
  }

  return (
    <div className="bg-white rounded-lg shadow-md p-6">
      <h2 className="text-xl font-bold text-gray-900 mb-4">Recent Trades</h2>

      {trades.length === 0 ? (
        <div className="text-center py-8 text-gray-500">
          <svg
            className="mx-auto h-12 w-12 text-gray-400 mb-2"
            fill="none"
            stroke="currentColor"
            viewBox="0 0 24 24"
          >
            <path
              strokeLinecap="round"
              strokeLinejoin="round"
              strokeWidth={2}
              d="M9 5H7a2 2 0 00-2 2v12a2 2 0 002 2h10a2 2 0 002-2V7a2 2 0 00-2-2h-2M9 5a2 2 0 002 2h2a2 2 0 002-2M9 5a2 2 0 012-2h2a2 2 0 012 2"
            />
          </svg>
          <p>No trades yet</p>
          <p className="text-sm mt-1">Trade history will appear here</p>
        </div>
      ) : (
        <div className="space-y-3">
          {trades.map((trade) => (
            <div
              key={trade.id}
              className="border border-gray-200 rounded-lg p-4 hover:bg-gray-50 transition-colors"
            >
              <div className="flex justify-between items-start mb-2">
                <div className="flex-1">
                  <h3 className="font-semibold text-gray-900 text-sm">
                    {trade.assetTitle}
                  </h3>
                  <p className="text-xs text-gray-500 mt-1">
                    {formatTimestamp(trade.timestamp)}
                  </p>
                </div>
                <div className="text-right">
                  <div className="font-semibold text-gray-900">
                    {formatUSD(trade.totalPrice)}
                  </div>
                  <div className="text-xs text-gray-500">
                    {formatNumber(trade.fractionCount)} fractions
                  </div>
                </div>
              </div>

              <div className="grid grid-cols-2 gap-4 text-xs">
                <div>
                  <span className="text-gray-600">Price per Fraction:</span>
                  <span className="ml-1 font-medium text-gray-900">
                    {formatUSD(trade.pricePerFraction)}
                  </span>
                </div>
                <div>
                  <span className="text-gray-600">Payment:</span>
                  <span className="ml-1 font-medium text-gray-900">
                    {trade.paymentToken}
                  </span>
                </div>
              </div>

              <div className="mt-3 pt-3 border-t border-gray-100 grid grid-cols-2 gap-4 text-xs">
                <div>
                  <span className="text-gray-600">Seller:</span>
                  <span className="ml-1 font-mono text-gray-900">
                    {trade.sellerAddress.slice(0, 6)}...{trade.sellerAddress.slice(-4)}
                  </span>
                </div>
                <div>
                  <span className="text-gray-600">Buyer:</span>
                  <span className="ml-1 font-mono text-gray-900">
                    {trade.buyerAddress.slice(0, 6)}...{trade.buyerAddress.slice(-4)}
                  </span>
                </div>
              </div>

              {trade.txHash && (
                <div className="mt-2 pt-2 border-t border-gray-100">
                  <a
                    href={`https://explorer.solana.com/tx/${trade.txHash}`}
                    target="_blank"
                    rel="noopener noreferrer"
                    className="text-xs text-blue-600 hover:text-blue-800 flex items-center gap-1"
                  >
                    View Transaction
                    <svg className="w-3 h-3" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                      <path
                        strokeLinecap="round"
                        strokeLinejoin="round"
                        strokeWidth={2}
                        d="M10 6H6a2 2 0 00-2 2v10a2 2 0 002 2h10a2 2 0 002-2v-4M14 4h6m0 0v6m0-6L10 14"
                      />
                    </svg>
                  </a>
                </div>
              )}
            </div>
          ))}
        </div>
      )}

      {trades.length > 0 && (
        <div className="mt-4 pt-4 border-t text-center">
          <button className="text-sm text-blue-600 hover:text-blue-800 font-medium">
            View All Trades
          </button>
        </div>
      )}
    </div>
  );
}
