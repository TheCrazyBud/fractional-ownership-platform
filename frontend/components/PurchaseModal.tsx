'use client';

import { useState, useEffect } from 'react';
import { PaymentChain, PaymentAddress, PaymentStatus } from '@/lib/types';
import { api } from '@/lib/api';
import { formatUSD } from '@/lib/utils';
import QRCode from 'qrcode';

interface PurchaseModalProps {
  assetId: string;
  assetTitle: string;
  pricePerFraction: number;
  availableFractions: number;
  buyerAddress: string;
  onClose: () => void;
  onSuccess: () => void;
}

const chainLabels: Record<PaymentChain, string> = {
  [PaymentChain.BITCOIN]: 'Bitcoin (BTC)',
  [PaymentChain.ETHEREUM]: 'Ethereum (ETH)',
  [PaymentChain.SOLANA]: 'Solana (SOL)',
};

const chainIcons: Record<PaymentChain, string> = {
  [PaymentChain.BITCOIN]: '₿',
  [PaymentChain.ETHEREUM]: 'Ξ',
  [PaymentChain.SOLANA]: '◎',
};

export function PurchaseModal({
  assetId,
  assetTitle,
  pricePerFraction,
  availableFractions,
  buyerAddress,
  onClose,
  onSuccess,
}: PurchaseModalProps) {
  const [step, setStep] = useState<'select-amount' | 'select-chain' | 'payment' | 'confirming' | 'success'>('select-amount');
  const [fractionCount, setFractionCount] = useState(1);
  const [selectedChain, setSelectedChain] = useState<PaymentChain | null>(null);
  const [paymentAddress, setPaymentAddress] = useState<PaymentAddress | null>(null);
  const [qrCodeUrl, setQrCodeUrl] = useState<string>('');
  const [paymentStatus, setPaymentStatus] = useState<PaymentStatus>(PaymentStatus.PENDING);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);
  const [timeRemaining, setTimeRemaining] = useState<number>(0);

  const totalPrice = fractionCount * pricePerFraction;

  // Calculate crypto amounts based on price snapshot
  const getCryptoAmount = (chain: PaymentChain): string => {
    if (!paymentAddress) return '0';
    
    const { priceSnapshot } = paymentAddress;
    const usdAmount = totalPrice;
    
    switch (chain) {
      case PaymentChain.BITCOIN:
        return (usdAmount / priceSnapshot.btcUsd).toFixed(8);
      case PaymentChain.ETHEREUM:
        return (usdAmount / priceSnapshot.ethUsd).toFixed(6);
      case PaymentChain.SOLANA:
        return (usdAmount / priceSnapshot.solUsd).toFixed(4);
      default:
        return '0';
    }
  };

  // Generate payment address
  const handleChainSelection = async (chain: PaymentChain) => {
    try {
      setLoading(true);
      setError(null);
      setSelectedChain(chain);

      const response: PaymentAddress = await api.payment.generatePaymentAddress({
        assetId,
        fractionCount,
        paymentChain: chain,
        buyerAddress,
      });

      setPaymentAddress(response);
      
      // Generate QR code
      const qrUrl = await QRCode.toDataURL(response.address, {
        width: 256,
        margin: 2,
        color: {
          dark: '#000000',
          light: '#FFFFFF',
        },
      });
      setQrCodeUrl(qrUrl);

      setStep('payment');
      
      // Start monitoring payment
      startPaymentMonitoring(response.paymentId);
      
      // Start countdown timer
      const expiresAt = new Date(response.expiresAt).getTime();
      updateTimeRemaining(expiresAt);
    } catch (err: any) {
      console.error('Error generating payment address:', err);
      setError(err.message || 'Failed to generate payment address');
    } finally {
      setLoading(false);
    }
  };

  // Update countdown timer
  const updateTimeRemaining = (expiresAt: number) => {
    const updateTimer = () => {
      const now = Date.now();
      const remaining = Math.max(0, Math.floor((expiresAt - now) / 1000));
      setTimeRemaining(remaining);
      
      if (remaining > 0) {
        setTimeout(updateTimer, 1000);
      }
    };
    updateTimer();
  };

  // Format time remaining
  const formatTimeRemaining = (seconds: number): string => {
    const hours = Math.floor(seconds / 3600);
    const minutes = Math.floor((seconds % 3600) / 60);
    const secs = seconds % 60;
    
    if (hours > 0) {
      return `${hours}h ${minutes}m ${secs}s`;
    } else if (minutes > 0) {
      return `${minutes}m ${secs}s`;
    } else {
      return `${secs}s`;
    }
  };

  // Monitor payment status
  const startPaymentMonitoring = (paymentId: string) => {
    const pollInterval = 5000; // Poll every 5 seconds
    
    const checkStatus = async () => {
      try {
        const response: any = await api.payment.getPaymentStatus(paymentId);
        setPaymentStatus(response.status);
        
        if (response.status === PaymentStatus.DETECTED) {
          setStep('confirming');
        } else if (response.status === PaymentStatus.COMPLETED) {
          setStep('success');
          setTimeout(() => {
            onSuccess();
          }, 3000);
        } else if (response.status === PaymentStatus.FAILED || response.status === PaymentStatus.REFUNDED) {
          setError('Payment failed. Please try again.');
        } else if (response.status === PaymentStatus.PENDING || response.status === PaymentStatus.CONFIRMING) {
          // Continue polling
          setTimeout(checkStatus, pollInterval);
        }
      } catch (err: any) {
        console.error('Error checking payment status:', err);
        // Continue polling even on error
        setTimeout(checkStatus, pollInterval);
      }
    };
    
    checkStatus();
  };

  // Copy to clipboard
  const copyToClipboard = (text: string) => {
    navigator.clipboard.writeText(text);
    alert('Copied to clipboard!');
  };

  return (
    <div className="fixed inset-0 bg-black bg-opacity-50 flex items-center justify-center z-50 p-4">
      <div className="bg-white rounded-lg max-w-2xl w-full max-h-[90vh] overflow-y-auto">
        {/* Header */}
        <div className="sticky top-0 bg-white border-b border-gray-200 px-6 py-4 flex items-center justify-between">
          <h2 className="text-2xl font-bold text-gray-900">Purchase Fractions</h2>
          <button
            onClick={onClose}
            className="text-gray-400 hover:text-gray-600 transition-colors"
          >
            <svg className="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M6 18L18 6M6 6l12 12" />
            </svg>
          </button>
        </div>

        {/* Content */}
        <div className="p-6">
          {/* Asset Info */}
          <div className="bg-gray-50 rounded-lg p-4 mb-6">
            <div className="text-sm text-gray-600 mb-1">Asset</div>
            <div className="text-lg font-semibold text-gray-900">{assetTitle}</div>
          </div>

          {/* Error Message */}
          {error && (
            <div className="bg-red-50 border border-red-200 rounded-lg p-4 mb-6">
              <div className="flex items-start space-x-2">
                <span className="text-red-600 text-xl">⚠️</span>
                <div>
                  <div className="font-semibold text-red-900 text-sm mb-1">Error</div>
                  <p className="text-red-800 text-sm">{error}</p>
                </div>
              </div>
            </div>
          )}

          {/* Step 1: Select Amount */}
          {step === 'select-amount' && (
            <div className="space-y-6">
              <div>
                <label className="block text-sm font-medium text-gray-700 mb-2">
                  Number of Fractions
                </label>
                <input
                  type="number"
                  min="1"
                  max={availableFractions}
                  value={fractionCount}
                  onChange={(e) => setFractionCount(Math.max(1, Math.min(availableFractions, parseInt(e.target.value) || 1)))}
                  className="w-full px-4 py-3 border border-gray-300 rounded-lg focus:ring-2 focus:ring-blue-500 focus:border-transparent text-lg"
                />
                <div className="text-sm text-gray-500 mt-1">
                  Available: {availableFractions} fractions
                </div>
              </div>

              <div className="bg-blue-50 rounded-lg p-4">
                <div className="flex items-center justify-between mb-2">
                  <span className="text-sm text-gray-600">Price per Fraction</span>
                  <span className="text-sm font-medium text-gray-900">{formatUSD(pricePerFraction)}</span>
                </div>
                <div className="flex items-center justify-between mb-2">
                  <span className="text-sm text-gray-600">Quantity</span>
                  <span className="text-sm font-medium text-gray-900">{fractionCount}</span>
                </div>
                <div className="border-t border-blue-200 pt-2 mt-2">
                  <div className="flex items-center justify-between">
                    <span className="text-base font-semibold text-gray-900">Total</span>
                    <span className="text-2xl font-bold text-blue-600">{formatUSD(totalPrice)}</span>
                  </div>
                </div>
              </div>

              <button
                onClick={() => setStep('select-chain')}
                className="w-full bg-blue-600 hover:bg-blue-700 text-white font-semibold py-4 px-6 rounded-lg transition-colors"
              >
                Continue to Payment
              </button>
            </div>
          )}

          {/* Step 2: Select Chain */}
          {step === 'select-chain' && (
            <div className="space-y-6">
              <div>
                <h3 className="text-lg font-semibold text-gray-900 mb-4">Select Payment Method</h3>
                <div className="space-y-3">
                  {Object.values(PaymentChain).map((chain) => (
                    <button
                      key={chain}
                      onClick={() => handleChainSelection(chain)}
                      disabled={loading}
                      className="w-full flex items-center justify-between p-4 border-2 border-gray-200 rounded-lg hover:border-blue-500 hover:bg-blue-50 transition-all disabled:opacity-50 disabled:cursor-not-allowed"
                    >
                      <div className="flex items-center space-x-4">
                        <div className="w-12 h-12 bg-gradient-to-br from-blue-400 to-purple-500 rounded-full flex items-center justify-center text-white text-2xl font-bold">
                          {chainIcons[chain]}
                        </div>
                        <div className="text-left">
                          <div className="font-semibold text-gray-900">{chainLabels[chain]}</div>
                          <div className="text-sm text-gray-500">Pay with {chain.toLowerCase()}</div>
                        </div>
                      </div>
                      <svg className="w-6 h-6 text-gray-400" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                        <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 5l7 7-7 7" />
                      </svg>
                    </button>
                  ))}
                </div>
              </div>

              <button
                onClick={() => setStep('select-amount')}
                className="w-full bg-gray-200 hover:bg-gray-300 text-gray-700 font-semibold py-3 px-6 rounded-lg transition-colors"
              >
                Back
              </button>
            </div>
          )}

          {/* Step 3: Payment */}
          {step === 'payment' && paymentAddress && selectedChain && (
            <div className="space-y-6">
              {/* Timer */}
              <div className="bg-yellow-50 border border-yellow-200 rounded-lg p-4">
                <div className="flex items-center justify-between">
                  <div className="flex items-center space-x-2">
                    <span className="text-yellow-600 text-xl">⏱️</span>
                    <span className="text-sm font-medium text-yellow-900">Payment expires in:</span>
                  </div>
                  <span className="text-lg font-bold text-yellow-900">{formatTimeRemaining(timeRemaining)}</span>
                </div>
              </div>

              {/* Payment Details */}
              <div className="bg-gray-50 rounded-lg p-4">
                <div className="text-center mb-4">
                  <div className="text-sm text-gray-600 mb-1">Send exactly</div>
                  <div className="text-3xl font-bold text-gray-900 mb-1">
                    {getCryptoAmount(selectedChain)} {selectedChain}
                  </div>
                  <div className="text-sm text-gray-500">≈ {formatUSD(totalPrice)}</div>
                </div>

                {/* QR Code */}
                <div className="flex justify-center mb-4">
                  <div className="bg-white p-4 rounded-lg border-2 border-gray-200">
                    {qrCodeUrl && (
                      <img src={qrCodeUrl} alt="Payment QR Code" className="w-64 h-64" />
                    )}
                  </div>
                </div>

                {/* Payment Address */}
                <div>
                  <div className="text-sm text-gray-600 mb-2">Payment Address</div>
                  <div className="flex items-center space-x-2">
                    <code className="flex-1 bg-white px-4 py-3 rounded-lg border border-gray-200 text-sm font-mono text-gray-900 break-all">
                      {paymentAddress.address}
                    </code>
                    <button
                      onClick={() => copyToClipboard(paymentAddress.address)}
                      className="flex-shrink-0 bg-blue-600 hover:bg-blue-700 text-white px-4 py-3 rounded-lg transition-colors"
                    >
                      <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                        <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M8 16H6a2 2 0 01-2-2V6a2 2 0 012-2h8a2 2 0 012 2v2m-6 12h8a2 2 0 002-2v-8a2 2 0 00-2-2h-8a2 2 0 00-2 2v8a2 2 0 002 2z" />
                      </svg>
                    </button>
                  </div>
                </div>
              </div>

              {/* Instructions */}
              <div className="bg-blue-50 border border-blue-200 rounded-lg p-4">
                <div className="flex items-start space-x-2">
                  <span className="text-blue-600 text-xl">ℹ️</span>
                  <div className="text-sm text-blue-900">
                    <p className="font-semibold mb-2">Payment Instructions:</p>
                    <ol className="list-decimal list-inside space-y-1">
                      <li>Send the exact amount shown above to the payment address</li>
                      <li>Wait for blockchain confirmation (this may take several minutes)</li>
                      <li>Your ownership tokens will be transferred automatically</li>
                      <li>Do not close this window until payment is confirmed</li>
                    </ol>
                  </div>
                </div>
              </div>

              {/* Waiting indicator */}
              <div className="text-center py-4">
                <div className="animate-spin rounded-full h-12 w-12 border-b-2 border-blue-600 mx-auto mb-3"></div>
                <p className="text-gray-600">Waiting for payment...</p>
                <p className="text-sm text-gray-500 mt-1">Payment ID: {paymentAddress.paymentId}</p>
              </div>
            </div>
          )}

          {/* Step 4: Confirming */}
          {step === 'confirming' && (
            <div className="text-center py-12">
              <div className="w-20 h-20 bg-blue-100 rounded-full flex items-center justify-center mx-auto mb-6">
                <div className="animate-spin rounded-full h-12 w-12 border-b-2 border-blue-600"></div>
              </div>
              <h3 className="text-2xl font-bold text-gray-900 mb-2">Payment Detected!</h3>
              <p className="text-gray-600 mb-4">
                Waiting for blockchain confirmation...
              </p>
              <div className="bg-blue-50 rounded-lg p-4 max-w-md mx-auto">
                <p className="text-sm text-blue-900">
                  Your payment has been detected on the blockchain. We're waiting for sufficient confirmations to ensure the transaction is final.
                </p>
              </div>
            </div>
          )}

          {/* Step 5: Success */}
          {step === 'success' && (
            <div className="text-center py-12">
              <div className="w-20 h-20 bg-green-100 rounded-full flex items-center justify-center mx-auto mb-6">
                <svg className="w-12 h-12 text-green-600" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M5 13l4 4L19 7" />
                </svg>
              </div>
              <h3 className="text-2xl font-bold text-gray-900 mb-2">Purchase Complete!</h3>
              <p className="text-gray-600 mb-6">
                Your ownership tokens have been transferred to your wallet.
              </p>
              <div className="bg-green-50 rounded-lg p-4 max-w-md mx-auto mb-6">
                <div className="text-sm text-green-900 space-y-2">
                  <p><strong>Asset:</strong> {assetTitle}</p>
                  <p><strong>Fractions Purchased:</strong> {fractionCount}</p>
                  <p><strong>Total Paid:</strong> {formatUSD(totalPrice)}</p>
                </div>
              </div>
              <button
                onClick={onSuccess}
                className="bg-blue-600 hover:bg-blue-700 text-white font-semibold py-3 px-8 rounded-lg transition-colors"
              >
                View Portfolio
              </button>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
