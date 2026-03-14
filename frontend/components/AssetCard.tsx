'use client';

import Link from 'next/link';
import { Asset, AssetType, VerificationStatus } from '@/lib/types';
import { formatUSD, formatPercentage } from '@/lib/utils';

interface AssetCardProps {
  asset: Asset;
}

const assetTypeLabels: Record<AssetType, string> = {
  [AssetType.REAL_ESTATE]: 'Real Estate',
  [AssetType.VEHICLE]: 'Vehicle',
  [AssetType.MACHINERY]: 'Machinery',
  [AssetType.ART]: 'Art',
  [AssetType.BUSINESS]: 'Business',
  [AssetType.DIGITAL]: 'Digital',
};

const verificationStatusColors: Record<VerificationStatus, string> = {
  [VerificationStatus.PENDING]: 'bg-yellow-100 text-yellow-800',
  [VerificationStatus.IN_PROGRESS]: 'bg-blue-100 text-blue-800',
  [VerificationStatus.VERIFIED]: 'bg-green-100 text-green-800',
  [VerificationStatus.REJECTED]: 'bg-red-100 text-red-800',
};

const verificationStatusLabels: Record<VerificationStatus, string> = {
  [VerificationStatus.PENDING]: 'Pending',
  [VerificationStatus.IN_PROGRESS]: 'In Progress',
  [VerificationStatus.VERIFIED]: 'Verified',
  [VerificationStatus.REJECTED]: 'Rejected',
};

export default function AssetCard({ asset }: AssetCardProps) {
  const availabilityPercentage = (asset.availableFractions / asset.fractionCount) * 100;
  const pricePerFraction = asset.valuation / asset.fractionCount;

  return (
    <Link href={`/assets/${asset.id}`}>
      <div className="bg-white rounded-lg shadow-md hover:shadow-xl transition-shadow duration-300 overflow-hidden cursor-pointer h-full flex flex-col">
        {/* Image placeholder */}
        <div className="w-full h-48 bg-gradient-to-br from-blue-400 to-purple-500 relative">
          <div className="absolute top-3 right-3">
            <span
              className={`px-2 py-1 rounded-full text-xs font-medium ${
                verificationStatusColors[asset.verificationStatus]
              }`}
            >
              {verificationStatusLabels[asset.verificationStatus]}
            </span>
          </div>
          <div className="absolute bottom-3 left-3">
            <span className="px-2 py-1 rounded-full text-xs font-medium bg-white/90 text-gray-800">
              {assetTypeLabels[asset.assetType]}
            </span>
          </div>
        </div>

        {/* Content */}
        <div className="p-4 flex-1 flex flex-col">
          <h3 className="text-lg font-semibold text-gray-900 mb-2 line-clamp-2">
            {asset.title}
          </h3>

          <p className="text-sm text-gray-600 mb-3 line-clamp-2 flex-1">
            {asset.description}
          </p>

          {/* Location */}
          <div className="flex items-center text-sm text-gray-500 mb-3">
            <svg
              className="w-4 h-4 mr-1"
              fill="none"
              stroke="currentColor"
              viewBox="0 0 24 24"
            >
              <path
                strokeLinecap="round"
                strokeLinejoin="round"
                strokeWidth={2}
                d="M17.657 16.657L13.414 20.9a1.998 1.998 0 01-2.827 0l-4.244-4.243a8 8 0 1111.314 0z"
              />
              <path
                strokeLinecap="round"
                strokeLinejoin="round"
                strokeWidth={2}
                d="M15 11a3 3 0 11-6 0 3 3 0 016 0z"
              />
            </svg>
            <span>
              {asset.location.city && `${asset.location.city}, `}
              {asset.location.state && `${asset.location.state}, `}
              {asset.location.country}
            </span>
          </div>

          {/* Valuation */}
          <div className="mb-3">
            <div className="text-2xl font-bold text-gray-900">
              {formatUSD(asset.valuation)}
            </div>
            <div className="text-sm text-gray-500">
              {formatUSD(pricePerFraction)} per fraction
            </div>
          </div>

          {/* Availability */}
          <div className="mb-3">
            <div className="flex justify-between text-sm mb-1">
              <span className="text-gray-600">Available Fractions</span>
              <span className="font-medium text-gray-900">
                {asset.availableFractions} / {asset.fractionCount}
              </span>
            </div>
            <div className="w-full bg-gray-200 rounded-full h-2">
              <div
                className="bg-blue-600 h-2 rounded-full transition-all duration-300"
                style={{ width: `${availabilityPercentage}%` }}
              />
            </div>
            <div className="text-xs text-gray-500 mt-1">
              {formatPercentage(availabilityPercentage, 1)} available
            </div>
          </div>

          {/* CTA Button */}
          <button className="w-full bg-blue-600 hover:bg-blue-700 text-white font-medium py-2 px-4 rounded-lg transition-colors duration-200">
            View Details
          </button>
        </div>
      </div>
    </Link>
  );
}
