'use client';

import { useState } from 'react';
import { Asset } from '@/lib/types';
import { formatUSD } from '@/lib/utils';

interface SellOrderFormProps {
  asset: Asset;
  userFractions: number;
  onSubmit: (data: {
    fractionCount: number;
    pricePerFraction: number;
    expiresInDays?: number;
  }) => Promise<void>;
  onCancel: () => void;
}

export default function SellOrderForm({
  asset,
  userFractions,
  onSubmit,
  onCancel,
}: SellOrderFormProps) {
  const [fractionCount, setFractionCount] = useState<string>('');
  const [pricePerFraction, setPricePerFraction] = useState<string>('');
  const [expiresInDays, setExpiresInDays] = useState<string>('30');
  const [isSubmitting, setIsSubmitting] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const fractionCountNum = parseInt(fractionCount) || 0;
  const pricePerFractionNum = parseFloat(pricePerFraction) || 0;
  const totalPrice = fractionCountNum * pricePerFractionNum;

  const marketPricePerFraction = asset.valuation / asset.fractionCount;
  const priceVsMarket = pricePerFractionNum > 0
    ? ((pricePerFractionNum - marketPricePerFraction) / marketPricePerFraction) * 100
    : 0;

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);

    // Validation
    if (fractionCountNum <= 0) {
      setError('Please enter a valid number of fractions');
      return;
    }

    if (fractionCountNum > userFractions) {
      setError(`You only own ${userFractions} fractions`);
      return;
    }

    if (pricePerFractionNum <= 0) {
      setError('Please enter a valid price');
      return;
    }

    const expiresInDaysNum = parseInt(expiresInDays) || undefined;
    if (expiresInDaysNum && (expiresInDaysNum < 1 || expiresInDaysNum > 365)) {
      setError('Expiration must be between 1 and 365 days');
      return;
    }

    setIsSubmitting(true);

    try {
      await onSubmit({
        fractionCount: fractionCountNum,
        pricePerFraction: pricePerFractionNum,
        expiresInDays: expiresInDaysNum,
      });
    } catch (err: any) {
      setError(err.message || 'Failed to create sell order');
      setIsSubmitting(false);
    }
  };

  return (
    <div className="bg-white rounded-lg shadow-md p-6">
      <h2 className="text-2xl font-bold text-gray-900 mb-6">Create Sell Order</h2>

      <form onSubmit={handleSubmit} className="space-y-6">
        {/* Asset Info */}
        <div className="bg-gray-50 rounded-lg p-4">
          <h3 className="font-semibold text-gray-900 mb-2">{asset.title}</h3>
          <div className="grid grid-cols-2 gap-4 text-sm">
            <div>
              <span className="text-gray-600">Your Fractions:</span>
              <span className="ml-2 font-medium text-gray-900">{userFractions}</span>
            </div>
            <div>
              <span className="text-gray-600">Market Price:</span>
              <span className="ml-2 font-medium text-gray-900">
                {formatUSD(marketPricePerFraction)}
              </span>
            </div>
          </div>
        </div>

        {/* Fraction Count */}
        <div>
          <label htmlFor="fractionCount" className="block text-sm font-medium text-gray-700 mb-2">
            Number of Fractions to Sell
          </label>
          <input
            type="number"
            id="fractionCount"
            min="1"
            max={userFractions}
            value={fractionCount}
            onChange={(e) => setFractionCount(e.target.value)}
            className="w-full px-4 py-2 border border-gray-300 rounded-lg focus:ring-2 focus:ring-blue-500 focus:border-transparent"
            placeholder="Enter number of fractions"
            required
          />
          <p className="mt-1 text-sm text-gray-500">
            Maximum: {userFractions} fractions
          </p>
        </div>

        {/* Price Per Fraction */}
        <div>
          <label htmlFor="pricePerFraction" className="block text-sm font-medium text-gray-700 mb-2">
            Price Per Fraction (USD)
          </label>
          <input
            type="number"
            id="pricePerFraction"
            min="0"
            step="0.01"
            value={pricePerFraction}
            onChange={(e) => setPricePerFraction(e.target.value)}
            className="w-full px-4 py-2 border border-gray-300 rounded-lg focus:ring-2 focus:ring-blue-500 focus:border-transparent"
            placeholder="Enter price per fraction"
            required
          />
          {pricePerFractionNum > 0 && (
            <p className={`mt-1 text-sm ${priceVsMarket >= 0 ? 'text-green-600' : 'text-red-600'}`}>
              {priceVsMarket >= 0 ? '+' : ''}{priceVsMarket.toFixed(2)}% vs market price
            </p>
          )}
        </div>

        {/* Expiration */}
        <div>
          <label htmlFor="expiresInDays" className="block text-sm font-medium text-gray-700 mb-2">
            Order Expiration (Optional)
          </label>
          <select
            id="expiresInDays"
            value={expiresInDays}
            onChange={(e) => setExpiresInDays(e.target.value)}
            className="w-full px-4 py-2 border border-gray-300 rounded-lg focus:ring-2 focus:ring-blue-500 focus:border-transparent"
          >
            <option value="">No expiration</option>
            <option value="7">7 days</option>
            <option value="14">14 days</option>
            <option value="30">30 days</option>
            <option value="60">60 days</option>
            <option value="90">90 days</option>
          </select>
        </div>

        {/* Total Price Summary */}
        {fractionCountNum > 0 && pricePerFractionNum > 0 && (
          <div className="bg-blue-50 rounded-lg p-4">
            <div className="flex justify-between items-center">
              <span className="text-gray-700 font-medium">Total Order Value:</span>
              <span className="text-2xl font-bold text-blue-600">
                {formatUSD(totalPrice)}
              </span>
            </div>
            <p className="text-sm text-gray-600 mt-2">
              {fractionCountNum} fractions × {formatUSD(pricePerFractionNum)}
            </p>
          </div>
        )}

        {/* Error Message */}
        {error && (
          <div className="bg-red-50 border border-red-200 rounded-lg p-4">
            <p className="text-red-700 text-sm">{error}</p>
          </div>
        )}

        {/* Action Buttons */}
        <div className="flex gap-4">
          <button
            type="button"
            onClick={onCancel}
            className="flex-1 px-6 py-3 border border-gray-300 text-gray-700 font-medium rounded-lg hover:bg-gray-50 transition-colors"
            disabled={isSubmitting}
          >
            Cancel
          </button>
          <button
            type="submit"
            className="flex-1 px-6 py-3 bg-blue-600 text-white font-medium rounded-lg hover:bg-blue-700 transition-colors disabled:bg-gray-400 disabled:cursor-not-allowed"
            disabled={isSubmitting || fractionCountNum <= 0 || pricePerFractionNum <= 0}
          >
            {isSubmitting ? 'Creating Order...' : 'Create Sell Order'}
          </button>
        </div>

        {/* Info Notice */}
        <div className="bg-yellow-50 border border-yellow-200 rounded-lg p-4">
          <p className="text-sm text-yellow-800">
            <strong>Note:</strong> Your fractions will be locked in escrow until the order is filled or cancelled.
            You will not be able to transfer or sell these fractions through other means while the order is active.
          </p>
        </div>
      </form>
    </div>
  );
}
