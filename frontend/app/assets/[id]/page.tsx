'use client';

import { useState, useEffect } from 'react';
import { useParams, useRouter } from 'next/navigation';
import Link from 'next/link';
import { Asset, AssetType, VerificationStatus } from '@/lib/types';
import { api } from '@/lib/api';
import { formatUSD, formatPercentage, formatDate, shortenAddress } from '@/lib/utils';
import { KYCGuard } from '@/components/KYCGuard';
import { useWalletAuth } from '@/lib/useWalletAuth';
import { PurchaseModal } from '@/components/PurchaseModal';

const assetTypeLabels: Record<AssetType, string> = {
  [AssetType.REAL_ESTATE]: 'Real Estate',
  [AssetType.VEHICLE]: 'Vehicle',
  [AssetType.MACHINERY]: 'Machinery',
  [AssetType.ART]: 'Art',
  [AssetType.BUSINESS]: 'Business',
  [AssetType.DIGITAL]: 'Digital',
};

const verificationStatusColors: Record<VerificationStatus, { bg: string; text: string; icon: string }> = {
  [VerificationStatus.PENDING]: { bg: 'bg-yellow-100', text: 'text-yellow-800', icon: '⏳' },
  [VerificationStatus.IN_PROGRESS]: { bg: 'bg-blue-100', text: 'text-blue-800', icon: '🔄' },
  [VerificationStatus.VERIFIED]: { bg: 'bg-green-100', text: 'text-green-800', icon: '✓' },
  [VerificationStatus.REJECTED]: { bg: 'bg-red-100', text: 'text-red-800', icon: '✗' },
};

const verificationStatusLabels: Record<VerificationStatus, string> = {
  [VerificationStatus.PENDING]: 'Verification Pending',
  [VerificationStatus.IN_PROGRESS]: 'Verification In Progress',
  [VerificationStatus.VERIFIED]: 'Verified',
  [VerificationStatus.REJECTED]: 'Verification Rejected',
};

interface OwnershipDistribution {
  address: string;
  fractionCount: number;
  percentage: number;
}

export default function AssetDetailPage() {
  const params = useParams();
  const router = useRouter();
  const assetId = params.id as string;
  const { walletAddress, isAuthenticated } = useWalletAuth();
  
  const [asset, setAsset] = useState<Asset | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [ownershipDistribution, setOwnershipDistribution] = useState<OwnershipDistribution[]>([]);
  const [selectedImage, setSelectedImage] = useState(0);
  const [showPurchaseModal, setShowPurchaseModal] = useState(false);

  // Fetch asset details
  useEffect(() => {
    const fetchAssetDetails = async () => {
      try {
        setLoading(true);
        setError(null);

        const assetData: any = await api.asset.getById(assetId);
        setAsset(assetData);

        // TODO: Fetch ownership distribution from backend
        // For now, using mock data
        const mockDistribution: OwnershipDistribution[] = [
          { address: assetData.ownershipContractAddress || 'Unknown', fractionCount: assetData.fractionCount - assetData.availableFractions, percentage: ((assetData.fractionCount - assetData.availableFractions) / assetData.fractionCount) * 100 },
        ];
        setOwnershipDistribution(mockDistribution);
      } catch (err: any) {
        console.error('Error fetching asset:', err);
        setError(err.message || 'Failed to load asset details');
      } finally {
        setLoading(false);
      }
    };

    if (assetId) {
      fetchAssetDetails();
    }
  }, [assetId]);

  const handlePurchase = () => {
    if (!isAuthenticated) {
      alert('Please connect your wallet first');
      return;
    }
    setShowPurchaseModal(true);
  };

  if (loading) {
    return (
      <div className="min-h-screen bg-gray-50 flex items-center justify-center">
        <div className="text-center">
          <div className="animate-spin rounded-full h-16 w-16 border-b-2 border-blue-600 mx-auto mb-4"></div>
          <p className="text-gray-600">Loading asset details...</p>
        </div>
      </div>
    );
  }

  if (error || !asset) {
    return (
      <div className="min-h-screen bg-gray-50 flex items-center justify-center">
        <div className="text-center max-w-md">
          <div className="text-6xl mb-4">😞</div>
          <h2 className="text-2xl font-bold text-gray-900 mb-2">Asset Not Found</h2>
          <p className="text-gray-600 mb-6">{error || 'The asset you are looking for does not exist.'}</p>
          <Link
            href="/assets"
            className="inline-block bg-blue-600 hover:bg-blue-700 text-white font-medium py-2 px-6 rounded-lg transition-colors"
          >
            Back to Assets
          </Link>
        </div>
      </div>
    );
  }

  const pricePerFraction = asset.valuation / asset.fractionCount;
  const availabilityPercentage = (asset.availableFractions / asset.fractionCount) * 100;
  const soldPercentage = 100 - availabilityPercentage;
  const verificationStyle = verificationStatusColors[asset.verificationStatus];

  // Mock images - in production, these would come from the backend
  const images = [
    'https://images.unsplash.com/photo-1560518883-ce09059eeffa?w=800',
    'https://images.unsplash.com/photo-1512917774080-9991f1c4c750?w=800',
    'https://images.unsplash.com/photo-1600596542815-ffad4c1539a9?w=800',
  ];

  return (
    <div className="min-h-screen bg-gray-50">
      {/* Breadcrumb Navigation */}
      <div className="bg-white border-b">
        <div className="container mx-auto px-4 py-3">
          <nav className="flex items-center space-x-2 text-sm">
            <Link href="/" className="text-gray-500 hover:text-gray-700">
              Home
            </Link>
            <span className="text-gray-400">/</span>
            <Link href="/assets" className="text-gray-500 hover:text-gray-700">
              Assets
            </Link>
            <span className="text-gray-400">/</span>
            <span className="text-gray-900 font-medium">{asset.title}</span>
          </nav>
        </div>
      </div>

      <div className="container mx-auto px-4 py-8">
        <div className="grid grid-cols-1 lg:grid-cols-3 gap-8">
          {/* Left Column - Images and Details */}
          <div className="lg:col-span-2 space-y-6">
            {/* Image Gallery */}
            <div className="bg-white rounded-lg shadow-md overflow-hidden">
              {/* Main Image */}
              <div className="relative w-full h-96 bg-gradient-to-br from-blue-400 to-purple-500">
                <img
                  src={images[selectedImage]}
                  alt={asset.title}
                  className="w-full h-full object-cover"
                  onError={(e) => {
                    // Fallback to gradient if image fails to load
                    e.currentTarget.style.display = 'none';
                  }}
                />
              </div>

              {/* Thumbnail Gallery */}
              <div className="p-4 flex space-x-2 overflow-x-auto">
                {images.map((img, index) => (
                  <button
                    key={index}
                    onClick={() => setSelectedImage(index)}
                    className={`flex-shrink-0 w-20 h-20 rounded-lg overflow-hidden border-2 transition-all ${
                      selectedImage === index ? 'border-blue-600' : 'border-gray-200 hover:border-gray-300'
                    }`}
                  >
                    <img
                      src={img}
                      alt={`${asset.title} ${index + 1}`}
                      className="w-full h-full object-cover"
                      onError={(e) => {
                        e.currentTarget.style.display = 'none';
                      }}
                    />
                  </button>
                ))}
              </div>
            </div>

            {/* Asset Information */}
            <div className="bg-white rounded-lg shadow-md p-6">
              <h1 className="text-3xl font-bold text-gray-900 mb-4">{asset.title}</h1>

              {/* Asset Type and Location */}
              <div className="flex flex-wrap items-center gap-4 mb-6">
                <span className="inline-flex items-center px-3 py-1 rounded-full text-sm font-medium bg-blue-100 text-blue-800">
                  {assetTypeLabels[asset.assetType]}
                </span>
                <div className="flex items-center text-gray-600">
                  <svg className="w-5 h-5 mr-1" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M17.657 16.657L13.414 20.9a1.998 1.998 0 01-2.827 0l-4.244-4.243a8 8 0 1111.314 0z" />
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 11a3 3 0 11-6 0 3 3 0 016 0z" />
                  </svg>
                  <span>
                    {asset.location.city && `${asset.location.city}, `}
                    {asset.location.state && `${asset.location.state}, `}
                    {asset.location.country}
                  </span>
                </div>
              </div>

              {/* Description */}
              <div className="mb-6">
                <h2 className="text-xl font-semibold text-gray-900 mb-3">Description</h2>
                <p className="text-gray-700 leading-relaxed">{asset.description}</p>
              </div>

              {/* Asset Metadata */}
              <div className="grid grid-cols-1 md:grid-cols-2 gap-4 mb-6">
                <div className="bg-gray-50 rounded-lg p-4">
                  <div className="text-sm text-gray-600 mb-1">Total Valuation</div>
                  <div className="text-2xl font-bold text-gray-900">{formatUSD(asset.valuation)}</div>
                </div>
                <div className="bg-gray-50 rounded-lg p-4">
                  <div className="text-sm text-gray-600 mb-1">Price per Fraction</div>
                  <div className="text-2xl font-bold text-gray-900">{formatUSD(pricePerFraction)}</div>
                </div>
                <div className="bg-gray-50 rounded-lg p-4">
                  <div className="text-sm text-gray-600 mb-1">Total Fractions</div>
                  <div className="text-2xl font-bold text-gray-900">{asset.fractionCount}</div>
                </div>
                <div className="bg-gray-50 rounded-lg p-4">
                  <div className="text-sm text-gray-600 mb-1">Listing Date</div>
                  <div className="text-lg font-semibold text-gray-900">{formatDate(asset.createdAt)}</div>
                </div>
              </div>

              {/* Ownership Contract */}
              {asset.ownershipContractAddress && (
                <div className="bg-gray-50 rounded-lg p-4">
                  <div className="text-sm text-gray-600 mb-2">Ownership Contract Address</div>
                  <div className="flex items-center justify-between">
                    <code className="text-sm font-mono text-gray-900">
                      {shortenAddress(asset.ownershipContractAddress, 8)}
                    </code>
                    <button
                      onClick={() => {
                        navigator.clipboard.writeText(asset.ownershipContractAddress);
                        alert('Address copied to clipboard!');
                      }}
                      className="text-blue-600 hover:text-blue-700 text-sm font-medium"
                    >
                      Copy
                    </button>
                  </div>
                </div>
              )}
            </div>

            {/* Ownership Distribution */}
            <div className="bg-white rounded-lg shadow-md p-6">
              <h2 className="text-xl font-semibold text-gray-900 mb-4">Ownership Distribution</h2>
              
              {/* Visual Distribution */}
              <div className="mb-6">
                <div className="flex items-center justify-between text-sm mb-2">
                  <span className="text-gray-600">Sold</span>
                  <span className="font-medium text-gray-900">
                    {asset.fractionCount - asset.availableFractions} / {asset.fractionCount} fractions
                  </span>
                </div>
                <div className="w-full bg-gray-200 rounded-full h-4 overflow-hidden">
                  <div
                    className="bg-blue-600 h-4 transition-all duration-300"
                    style={{ width: `${soldPercentage}%` }}
                  />
                </div>
                <div className="flex justify-between text-xs text-gray-500 mt-1">
                  <span>{formatPercentage(soldPercentage, 1)} sold</span>
                  <span>{formatPercentage(availabilityPercentage, 1)} available</span>
                </div>
              </div>

              {/* Co-owners List */}
              {ownershipDistribution.length > 0 && (
                <div>
                  <h3 className="text-sm font-semibold text-gray-700 mb-3">Current Co-Owners</h3>
                  <div className="space-y-2">
                    {ownershipDistribution.map((owner, index) => (
                      <div key={index} className="flex items-center justify-between p-3 bg-gray-50 rounded-lg">
                        <div className="flex items-center space-x-3">
                          <div className="w-8 h-8 bg-gradient-to-br from-blue-400 to-purple-500 rounded-full flex items-center justify-center text-white font-semibold text-sm">
                            {index + 1}
                          </div>
                          <code className="text-sm font-mono text-gray-700">
                            {shortenAddress(owner.address, 6)}
                          </code>
                        </div>
                        <div className="text-right">
                          <div className="text-sm font-semibold text-gray-900">
                            {owner.fractionCount} fractions
                          </div>
                          <div className="text-xs text-gray-500">
                            {formatPercentage(owner.percentage, 2)}
                          </div>
                        </div>
                      </div>
                    ))}
                  </div>
                </div>
              )}
            </div>

            {/* Documents Section (Placeholder) */}
            <div className="bg-white rounded-lg shadow-md p-6">
              <h2 className="text-xl font-semibold text-gray-900 mb-4">Asset Documents</h2>
              <div className="text-center py-8 text-gray-500">
                <svg className="w-12 h-12 mx-auto mb-3 text-gray-400" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 12h6m-6 4h6m2 5H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z" />
                </svg>
                <p>Documents will be available after verification</p>
              </div>
            </div>
          </div>

          {/* Right Column - Purchase Card */}
          <div className="lg:col-span-1">
            <div className="bg-white rounded-lg shadow-md p-6 sticky top-4">
              {/* Verification Status */}
              <div className={`${verificationStyle.bg} ${verificationStyle.text} rounded-lg p-4 mb-6`}>
                <div className="flex items-center justify-between">
                  <div className="flex items-center space-x-2">
                    <span className="text-2xl">{verificationStyle.icon}</span>
                    <div>
                      <div className="font-semibold">{verificationStatusLabels[asset.verificationStatus]}</div>
                      {asset.verificationStatus === VerificationStatus.VERIFIED && (
                        <div className="text-xs mt-1">This asset has been verified by our team</div>
                      )}
                    </div>
                  </div>
                </div>
              </div>

              {/* Available Fractions */}
              <div className="mb-6">
                <div className="text-sm text-gray-600 mb-2">Available Fractions</div>
                <div className="text-4xl font-bold text-gray-900 mb-1">
                  {asset.availableFractions}
                </div>
                <div className="text-sm text-gray-500">
                  out of {asset.fractionCount} total fractions
                </div>
              </div>

              {/* Price Information */}
              <div className="bg-gray-50 rounded-lg p-4 mb-6">
                <div className="text-sm text-gray-600 mb-1">Price per Fraction</div>
                <div className="text-3xl font-bold text-gray-900">{formatUSD(pricePerFraction)}</div>
              </div>

              {/* Purchase Button with KYC Guard */}
              <KYCGuard
                userId={walletAddress}
                fallback={
                  <div className="bg-yellow-50 border border-yellow-200 rounded-lg p-4 mb-4">
                    <div className="flex items-start space-x-2">
                      <span className="text-yellow-600 text-xl">🔒</span>
                      <div>
                        <div className="font-semibold text-yellow-900 text-sm mb-1">
                          KYC Required
                        </div>
                        <p className="text-yellow-800 text-xs">
                          Complete identity verification to purchase fractions
                        </p>
                      </div>
                    </div>
                  </div>
                }
              >
                <button
                  onClick={handlePurchase}
                  disabled={asset.availableFractions === 0}
                  className={`w-full py-4 px-6 rounded-lg font-semibold text-lg transition-colors ${
                    asset.availableFractions === 0
                      ? 'bg-gray-300 text-gray-500 cursor-not-allowed'
                      : 'bg-blue-600 hover:bg-blue-700 text-white'
                  }`}
                >
                  {asset.availableFractions === 0 ? 'Sold Out' : 'Purchase Fractions'}
                </button>
              </KYCGuard>

              {/* Additional Info */}
              <div className="mt-6 space-y-3 text-sm">
                <div className="flex items-center text-gray-600">
                  <svg className="w-5 h-5 mr-2" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 12l2 2 4-4m5.618-4.016A11.955 11.955 0 0112 2.944a11.955 11.955 0 01-8.618 3.04A12.02 12.02 0 003 9c0 5.591 3.824 10.29 9 11.622 5.176-1.332 9-6.03 9-11.622 0-1.042-.133-2.052-.382-3.016z" />
                  </svg>
                  <span>Secure blockchain ownership</span>
                </div>
                <div className="flex items-center text-gray-600">
                  <svg className="w-5 h-5 mr-2" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 8c-1.657 0-3 .895-3 2s1.343 2 3 2 3 .895 3 2-1.343 2-3 2m0-8c1.11 0 2.08.402 2.599 1M12 8V7m0 1v8m0 0v1m0-1c-1.11 0-2.08-.402-2.599-1M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
                  </svg>
                  <span>Multi-chain payment support</span>
                </div>
                <div className="flex items-center text-gray-600">
                  <svg className="w-5 h-5 mr-2" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M17 20h5v-2a3 3 0 00-5.356-1.857M17 20H7m10 0v-2c0-.656-.126-1.283-.356-1.857M7 20H2v-2a3 3 0 015.356-1.857M7 20v-2c0-.656.126-1.283.356-1.857m0 0a5.002 5.002 0 019.288 0M15 7a3 3 0 11-6 0 3 3 0 016 0zm6 3a2 2 0 11-4 0 2 2 0 014 0zM7 10a2 2 0 11-4 0 2 2 0 014 0z" />
                  </svg>
                  <span>Governance voting rights</span>
                </div>
              </div>

              {/* SPV Details (if available) */}
              <div className="mt-6 pt-6 border-t border-gray-200">
                <h3 className="text-sm font-semibold text-gray-700 mb-3">Legal Structure</h3>
                <div className="text-sm text-gray-600">
                  <p>This asset is held in a Special Purpose Vehicle (SPV) that provides legal ownership rights to token holders.</p>
                </div>
              </div>
            </div>
          </div>
        </div>
      </div>

      {/* Purchase Modal */}
      {showPurchaseModal && (
        <PurchaseModal
          assetId={asset.id}
          assetTitle={asset.title}
          pricePerFraction={pricePerFraction}
          availableFractions={asset.availableFractions}
          buyerAddress={walletAddress || ''}
          onClose={() => setShowPurchaseModal(false)}
          onSuccess={() => {
            setShowPurchaseModal(false);
            // Refresh asset data
            window.location.reload();
          }}
        />
      )}
    </div>
  );
}
