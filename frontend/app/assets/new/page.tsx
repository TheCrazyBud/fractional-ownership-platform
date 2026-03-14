'use client';

import { useState } from 'react';
import { useRouter } from 'next/navigation';
import { api } from '@/lib/api';

interface AssetFormData {
  title: string;
  description: string;
  location: string;
  propertyType: string;
  totalValue: string;
  fractionCount: string;
  pricePerFraction: string;
}

export default function NewAssetPage() {
  const router = useRouter();
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [formData, setFormData] = useState<AssetFormData>({
    title: '',
    description: '',
    location: '',
    propertyType: 'REAL_ESTATE',
    totalValue: '',
    fractionCount: '',
    pricePerFraction: '',
  });

  const handleInputChange = (e: React.ChangeEvent<HTMLInputElement | HTMLTextAreaElement | HTMLSelectElement>) => {
    const { name, value } = e.target;
    setFormData(prev => ({
      ...prev,
      [name]: value
    }));

    // Auto-calculate price per fraction
    if (name === 'totalValue' || name === 'fractionCount') {
      const total = name === 'totalValue' ? parseFloat(value) : parseFloat(formData.totalValue);
      const fractions = name === 'fractionCount' ? parseInt(value) : parseInt(formData.fractionCount);
      
      if (total && fractions && fractions > 0) {
        setFormData(prev => ({
          ...prev,
          [name]: value,
          pricePerFraction: (total / fractions).toFixed(2)
        }));
      }
    }
  };

  const handleSubmit = async (e: React.FormEvent<HTMLFormElement>) => {
    e.preventDefault();
    
    console.log('=== FORM SUBMISSION STARTED ===');
    console.log('API URL:', process.env.NEXT_PUBLIC_API_URL || 'http://localhost:8083/api');
    
    setLoading(true);
    setError(null);

    // Add timeout to prevent infinite loading
    const timeoutId = setTimeout(() => {
      setError('Request timed out. Please check if the backend is running on port 8083.');
      setLoading(false);
    }, 15000); // 15 second timeout

    try {
      // Parse location from the location string (e.g., "Malibu, California, USA")
      const locationParts = formData.location.split(',').map(s => s.trim());
      const location = {
        city: locationParts[0] || null,
        state: locationParts[1] || null,
        country: locationParts[2] || null,
      };

      const assetData = {
        asset_type: formData.propertyType,
        title: formData.title,
        description: formData.description,
        valuation: formData.totalValue,
        location,
        fraction_count: parseInt(formData.fractionCount),
      };

      console.log('Sending asset data:', JSON.stringify(assetData, null, 2));
      console.log('Making POST request to: /assets');
      
      const response: any = await api.asset.create(assetData);
      
      clearTimeout(timeoutId); // Clear timeout on success
      
      console.log('Response received:', JSON.stringify(response, null, 2));
      
      // Redirect to the new asset's detail page
      if (response && response.id) {
        console.log('Redirecting to asset page:', `/assets/${response.id}`);
        router.push(`/assets/${response.id}`);
      } else {
        setError('Asset created but no ID returned');
      }
    } catch (err: any) {
      clearTimeout(timeoutId); // Clear timeout on error
      console.error('=== ERROR CREATING ASSET ===');
      console.error('Error type:', err.constructor.name);
      console.error('Error message:', err.message);
      console.error('Error status:', err.status);
      console.error('Error data:', err.data);
      console.error('Full error:', err);
      
      // Provide more specific error messages
      if (err.message?.includes('fetch') || err.message?.includes('Network')) {
        setError('Cannot connect to backend server. Please ensure the backend is running on port 8083.');
      } else if (err.status === 400) {
        setError(`Validation error: ${err.data?.message || err.message}`);
      } else {
        setError(err.message || 'Failed to create asset listing. Check console for details.');
      }
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="container mx-auto px-4 py-8">
      <div className="max-w-3xl mx-auto">
        <div className="mb-6">
          <button
            onClick={() => router.back()}
            className="text-blue-600 hover:text-blue-800 flex items-center"
          >
            <svg className="w-5 h-5 mr-1" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 19l-7-7 7-7" />
            </svg>
            Back to Assets
          </button>
        </div>

        <div className="bg-white rounded-lg shadow-md p-8">
          <h1 className="text-3xl font-bold mb-2">List New Asset</h1>
          <p className="text-gray-600 mb-8">
            Create a new fractional ownership listing for your property
          </p>

          {error && (
            <div className="bg-red-50 border border-red-200 rounded-lg p-4 mb-6">
              <p className="text-red-800">{error}</p>
            </div>
          )}

          <form onSubmit={handleSubmit} className="space-y-6">
            {/* Asset Title */}
            <div>
              <label htmlFor="title" className="block text-sm font-medium text-gray-700 mb-2">
                Asset Title *
              </label>
              <input
                type="text"
                id="title"
                name="title"
                required
                value={formData.title}
                onChange={handleInputChange}
                className="w-full px-4 py-2 border border-gray-300 rounded-lg focus:ring-2 focus:ring-blue-500 focus:border-transparent"
                placeholder="e.g., Luxury Beachfront Villa in Malibu"
              />
            </div>

            {/* Description */}
            <div>
              <label htmlFor="description" className="block text-sm font-medium text-gray-700 mb-2">
                Description *
              </label>
              <textarea
                id="description"
                name="description"
                required
                value={formData.description}
                onChange={handleInputChange}
                rows={4}
                className="w-full px-4 py-2 border border-gray-300 rounded-lg focus:ring-2 focus:ring-blue-500 focus:border-transparent"
                placeholder="Provide a detailed description of the property..."
              />
            </div>

            {/* Location */}
            <div>
              <label htmlFor="location" className="block text-sm font-medium text-gray-700 mb-2">
                Location *
              </label>
              <input
                type="text"
                id="location"
                name="location"
                required
                value={formData.location}
                onChange={handleInputChange}
                className="w-full px-4 py-2 border border-gray-300 rounded-lg focus:ring-2 focus:ring-blue-500 focus:border-transparent"
                placeholder="e.g., Malibu, California, USA"
              />
            </div>

            {/* Property Type */}
            <div>
              <label htmlFor="propertyType" className="block text-sm font-medium text-gray-700 mb-2">
                Asset Type *
              </label>
              <select
                id="propertyType"
                name="propertyType"
                required
                value={formData.propertyType}
                onChange={handleInputChange}
                className="w-full px-4 py-2 border border-gray-300 rounded-lg focus:ring-2 focus:ring-blue-500 focus:border-transparent"
              >
                <option value="REAL_ESTATE">Real Estate</option>
                <option value="VEHICLE">Vehicle</option>
                <option value="MACHINERY">Machinery</option>
                <option value="ART">Art</option>
                <option value="BUSINESS">Business</option>
                <option value="DIGITAL">Digital Asset</option>
              </select>
            </div>

            <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
              {/* Total Value */}
              <div>
                <label htmlFor="totalValue" className="block text-sm font-medium text-gray-700 mb-2">
                  Total Value (USD) *
                </label>
                <input
                  type="number"
                  id="totalValue"
                  name="totalValue"
                  required
                  min="0"
                  step="0.01"
                  value={formData.totalValue}
                  onChange={handleInputChange}
                  className="w-full px-4 py-2 border border-gray-300 rounded-lg focus:ring-2 focus:ring-blue-500 focus:border-transparent"
                  placeholder="1000000"
                />
              </div>

              {/* Fraction Count */}
              <div>
                <label htmlFor="fractionCount" className="block text-sm font-medium text-gray-700 mb-2">
                  Number of Fractions *
                </label>
                <input
                  type="number"
                  id="fractionCount"
                  name="fractionCount"
                  required
                  min="1"
                  step="1"
                  value={formData.fractionCount}
                  onChange={handleInputChange}
                  className="w-full px-4 py-2 border border-gray-300 rounded-lg focus:ring-2 focus:ring-blue-500 focus:border-transparent"
                  placeholder="100"
                />
              </div>
            </div>

            {/* Price Per Fraction (Auto-calculated) */}
            <div>
              <label htmlFor="pricePerFraction" className="block text-sm font-medium text-gray-700 mb-2">
                Price Per Fraction (USD)
              </label>
              <input
                type="number"
                id="pricePerFraction"
                name="pricePerFraction"
                readOnly
                value={formData.pricePerFraction}
                className="w-full px-4 py-2 border border-gray-300 rounded-lg bg-gray-50 text-gray-600"
                placeholder="Auto-calculated"
              />
              <p className="text-sm text-gray-500 mt-1">
                Automatically calculated based on total value and fraction count
              </p>
            </div>

            {/* Info Box */}
            <div className="bg-blue-50 border border-blue-200 rounded-lg p-4">
              <h3 className="font-semibold text-blue-900 mb-2">What happens next?</h3>
              <ul className="text-sm text-blue-800 space-y-1">
                <li>• Your asset will be submitted for verification</li>
                <li>• Platform administrators will review your listing</li>
                <li>• You'll need to provide legal documentation</li>
                <li>• Once approved, your asset will be available for investment</li>
              </ul>
            </div>

            {/* Submit Button */}
            <div className="flex gap-4">
              <button
                type="button"
                onClick={() => router.back()}
                className="flex-1 px-6 py-3 border border-gray-300 rounded-lg text-gray-700 hover:bg-gray-50 transition-colors"
              >
                Cancel
              </button>
              <button
                type="submit"
                disabled={loading}
                className="flex-1 px-6 py-3 bg-blue-600 text-white rounded-lg hover:bg-blue-700 transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
              >
                {loading ? 'Creating Listing...' : 'Create Listing'}
              </button>
            </div>
          </form>
        </div>
      </div>
    </div>
  );
}
