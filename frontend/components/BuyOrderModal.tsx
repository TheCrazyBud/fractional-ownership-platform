'use client';

import { useState } from 'react';
import { MarketOrder, PaymentChain } from '@/lib/types';
import { formatUSD } from '@/lib/utils';

interface BuyOrderModalProps {
  order: MarketOrder;
  isOpen: boolean;
  onClose: () => void;
  onConfirm: (data: {
    fractionCount: number;
    paymentChain: PaymentChain;
  }) => Promise<void>;
}

export default function BuyOrderModal({
  order,
  isOpen,
  onClose,
  onConfirm,
}: BuyOrderModalProps) {
  const [fractionCount, setFractionCount] = useState<string>(order.fractionCount.toString());
  const [paymentChain, setPaymentChain] = useState<PaymentChain>(PaymentChain.SOLANA);
  const [isSubmitting, setIsSubmitting] = useState(false);
  const [error, setError] = useState<string | null>(null);

  if (!isOpen) return null;

  const fractionCountNum = parseInt(fractionCount) || 0;
  const totalPrice = fractionCountNum * order.pricePerFraction;
  const maxFractions = order.fractionCount;

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);

    if (fractionCountNum <= 0) {
      setError('Please enter a valid number of fractions');
      return;
    }

    if (fractionCountNum > maxFractions) {
      setError(`Maximum ${maxFractions} fractions available`);
      return;
    }

    setIsSubmitting(true);

    try {
      await onConfirm({
        fractionCount: fractionCountNum,
        paymentChain,
      });
    } catch (err: any) {
      setError(err.message || 'Failed to process buy order');
      setIsSubmitting(false);
    }
  };

  return (
    <div className="fixed inset-0 bg-black bg-opacity-50 flex items-center justify-center z-50 p-4">
      <div className="bg-white rounded-lg shadow-xl max-w-md w-full max-h-[90vh] overflow-y-auto">
        <div className="p-6">
          {/* Header */}
          <div className="flex justify-between items-start mb-6">
            <h2 className="text-2xl font-bold text-gray-900">Buy Fractions</h2>
            <button
              onClick={onClose}
              className="text-gray-400 hover:text-gray-600 transition-colors"
              disabled={isSubmitting}
            >
              <svg className="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path
                  strokeLinecap="round"
                  strokeLinejoin="round"
                  strokeWidth={2}
                  d="M6 18L18 6M6 6l12 12"
                />
              </svg>
            </button>
          </div>

          <form onSubmit={handleSubmit} className="space-y-6">
            {/* Order Details */}
            <div className="bg-gray-50 rounded-lg p-4 space-y-2">
              <h3 className="font-semibold text-gray-900 mb-3">{order.assetTitle}</h3>
              <div className="flex justify-between text-sm">
                <span className="text-gray-600">Seller:</span>
                <span className="font-mono text-gray-900">
                  {order.sellerAddress.slice(0, 6)}...{order.sellerAddress.slice(-4)}
                </span>
              </div>
              <div className="flex justify-between text-sm">
                <span className="text-gray-600">Price per Fraction:</span>
                <span className="font-semibold text-gray-900">
                  {formatUSD(order.pricePerFraction)}
                </span>
              </div>
              <div className="flex justify-between text-sm">
                <span className="text-gray-600">Available:</span>
                <span className="font-semibold text-gray-900">
                  {order.fractionCount} fractions
                </span>
              </div>
            </div>

            {/* Fraction Count Input */}
            <div>
              <label htmlFor="buyFractionCount" className="block text-sm font-medium text-gray-700 mb-2">
                Number of Fractions to Buy
              </label>
              <input
                type="number"
                id="buyFractionCount"
                min="1"
                max={maxFractions}
                value={fractionCount}
                onChange={(e) => setFractionCount(e.target.value)}
                className="w-full px-4 py-2 border border-gray-300 rounded-lg focus:ring-2 focus:ring-blue-500 focus:border-transparent"
                required
                disabled={isSubmitting}
              />
              <div className="mt-2 flex gap-2">
                <button
                  type="button"
                  onClick={() => setFractionCount(Math.floor(maxFractions * 0.25).toString())}
                  className="px-3 py-1 text-xs bg-gray-100 hover:bg-gray-200 rounded transition-colors"
                  disabled={isSubmitting}
                >
                  25%
                </button>
                <button
                  type="button"
                  onClick={() => setFractionCount(Math.floor(maxFractions * 0.5).toString())}
                  className="px-3 py-1 text-xs bg-gray-100 hover:bg-gray-200 rounded transition-colors"
                  disabled={isSubmitting}
                >
                  50%
                </button>
                <button
                  type="button"
                  onClick={() => setFractionCount(Math.floor(maxFractions * 0.75).toString())}
                  className="px-3 py-1 text-xs bg-gray-100 hover:bg-gray-200 rounded transition-colors"
                  disabled={isSubmitting}
                >
                  75%
                </button>
                <button
                  type="button"
                  onClick={() => setFractionCount(maxFractions.toString())}
                  className="px-3 py-1 text-xs bg-gray-100 hover:bg-gray-200 rounded transition-colors"
                  disabled={isSubmitting}
                >
                  Max
                </button>
              </div>
            </div>

            {/* Payment Chain Selection */}
            <div>
              <label className="block text-sm font-medium text-gray-700 mb-2">
                Payment Method
              </label>
              <div className="grid grid-cols-3 gap-3">
                <button
                  type="button"
                  onClick={() => setPaymentChain(PaymentChain.BITCOIN)}
                  className={`p-3 border-2 rounded-lg transition-all ${
                    paymentChain === PaymentChain.BITCOIN
                      ? 'border-blue-500 bg-blue-50'
                      : 'border-gray-200 hover:border-gray-300'
                  }`}
                  disabled={isSubmitting}
                >
                  <div className="text-center">
                    <div className="font-semibold text-sm">BTC</div>
                    <div className="text-xs text-gray-500">Bitcoin</div>
                  </div>
                </button>
                <button
                  type="button"
                  onClick={() => setPaymentChain(PaymentChain.ETHEREUM)}
                  className={`p-3 border-2 rounded-lg transition-all ${
                    paymentChain === PaymentChain.ETHEREUM
                      ? 'border-blue-500 bg-blue-50'
                      : 'border-gray-200 hover:border-gray-300'
                  }`}
                  disabled={isSubmitting}
                >
                  <div className="text-center">
                    <div className="font-semibold text-sm">ETH</div>
                    <div className="text-xs text-gray-500">Ethereum</div>
                  </div>
                </button>
                <button
                  type="button"
                  onClick={() => setPaymentChain(PaymentChain.SOLANA)}
                  className={`p-3 border-2 rounded-lg transition-all ${
                    paymentChain === PaymentChain.SOLANA
                      ? 'border-blue-500 bg-blue-50'
                      : 'border-gray-200 hover:border-gray-300'
                  }`}
                  disabled={isSubmitting}
                >
                  <div className="text-center">
                    <div className="font-semibold text-sm">SOL</div>
                    <div className="text-xs text-gray-500">Solana</div>
                  </div>
                </button>
              </div>
            </div>

            {/* Total Price */}
            {fractionCountNum > 0 && (
              <div className="bg-blue-50 rounded-lg p-4">
                <div className="flex justify-between items-center">
                  <span className="text-gray-700 font-medium">Total Price:</span>
                  <span className="text-2xl font-bold text-blue-600">
                    {formatUSD(totalPrice)}
                  </span>
                </div>
                <p className="text-sm text-gray-600 mt-2">
                  {fractionCountNum} fractions × {formatUSD(order.pricePerFraction)}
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
                onClick={onClose}
                className="flex-1 px-6 py-3 border border-gray-300 text-gray-700 font-medium rounded-lg hover:bg-gray-50 transition-colors"
                disabled={isSubmitting}
              >
                Cancel
              </button>
              <button
                type="submit"
                className="flex-1 px-6 py-3 bg-blue-600 text-white font-medium rounded-lg hover:bg-blue-700 transition-colors disabled:bg-gray-400 disabled:cursor-not-allowed"
                disabled={isSubmitting || fractionCountNum <= 0 || fractionCountNum > maxFractions}
              >
                {isSubmitting ? 'Processing...' : 'Confirm Purchase'}
              </button>
            </div>

            {/* Info Notice */}
            <div className="bg-yellow-50 border border-yellow-200 rounded-lg p-4">
              <p className="text-sm text-yellow-800">
                <strong>Note:</strong> After confirming, you will be redirected to complete the payment.
                The fractions will be transferred to your wallet once payment is verified.
              </p>
            </div>
          </form>
        </div>
      </div>
    </div>
  );
}
