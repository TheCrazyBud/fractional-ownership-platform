'use client';

import { useState } from 'react';

interface WaitlistFormProps {
  onSubmit: (data: WaitlistEntry) => Promise<void> | void;
  onCancel?: () => void;
  isLoading?: boolean;
  error?: string;
}

interface WaitlistEntry {
  email: string;
  fullName: string;
  investorType: 'individual' | 'institutional' | 'accredited';
  interests: string[];
  referralSource?: string;
}

interface FormErrors {
  email?: string;
  fullName?: string;
  investorType?: string;
  interests?: string;
}

const INTEREST_OPTIONS = [
  { value: 'real-estate', label: 'Real Estate' },
  { value: 'yachts', label: 'Luxury Yachts' },
  { value: 'private-jets', label: 'Private Jets' },
  { value: 'art', label: 'Art & Collectibles' },
  { value: 'vehicles', label: 'Luxury Vehicles' },
  { value: 'other', label: 'Other Assets' },
];

export default function WaitlistForm({
  onSubmit,
  onCancel,
  isLoading: externalLoading,
  error: externalError,
}: WaitlistFormProps) {
  const [formData, setFormData] = useState<WaitlistEntry>({
    email: '',
    fullName: '',
    investorType: 'individual',
    interests: [],
    referralSource: '',
  });

  const [errors, setErrors] = useState<FormErrors>({});
  const [isSubmitting, setIsSubmitting] = useState(false);
  const [submitError, setSubmitError] = useState<string>('');

  const validateEmail = (email: string): boolean => {
    const emailRegex = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;
    return emailRegex.test(email) && email.length >= 3 && email.length <= 254;
  };

  const validateForm = (): boolean => {
    const newErrors: FormErrors = {};

    if (!formData.email) {
      newErrors.email = 'Email is required';
    } else if (!validateEmail(formData.email)) {
      newErrors.email = 'Please enter a valid email address';
    }

    if (!formData.fullName) {
      newErrors.fullName = 'Name is required';
    } else if (formData.fullName.length < 2 || formData.fullName.length > 100) {
      newErrors.fullName = 'Name must be between 2 and 100 characters';
    }

    if (!formData.investorType) {
      newErrors.investorType = 'Please select an investor type';
    }

    if (formData.interests.length === 0) {
      newErrors.interests = 'Please select at least one interest';
    }

    setErrors(newErrors);
    return Object.keys(newErrors).length === 0;
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setSubmitError('');

    if (!validateForm()) {
      return;
    }

    setIsSubmitting(true);

    try {
      // Call API route
      const response = await fetch('/api/waitlist', {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
        },
        body: JSON.stringify({
          email: formData.email,
          fullName: formData.fullName,
          investorType: formData.investorType,
          interests: formData.interests,
          referralSource: formData.referralSource || undefined,
        }),
      });

      const data = await response.json();

      if (!response.ok) {
        throw new Error(data.error || 'Failed to join waitlist');
      }

      // Call parent onSubmit handler
      await onSubmit(formData);
    } catch (error) {
      setSubmitError(
        error instanceof Error ? error.message : 'An error occurred. Please try again.'
      );
    } finally {
      setIsSubmitting(false);
    }
  };

  const handleInterestToggle = (interest: string) => {
    setFormData((prev) => ({
      ...prev,
      interests: prev.interests.includes(interest)
        ? prev.interests.filter((i) => i !== interest)
        : [...prev.interests, interest],
    }));
  };

  const isLoading = isSubmitting || externalLoading;
  const displayError = submitError || externalError;

  return (
    <form onSubmit={handleSubmit} className="space-y-6">
      <h3 className="text-2xl font-bold text-gray-900 mb-6">Join the Waitlist</h3>

      {/* Email */}
      <div>
        <label htmlFor="email" className="block text-sm font-medium text-gray-700 mb-2">
          Email Address *
        </label>
        <input
          type="email"
          id="email"
          value={formData.email}
          onChange={(e) => setFormData({ ...formData, email: e.target.value })}
          className={`w-full px-4 py-3 border rounded-lg focus:ring-2 focus:ring-blue-500 focus:border-transparent ${
            errors.email ? 'border-red-500' : 'border-gray-300'
          }`}
          placeholder="you@example.com"
          disabled={isLoading}
        />
        {errors.email && <p className="mt-1 text-sm text-red-600">{errors.email}</p>}
      </div>

      {/* Full Name */}
      <div>
        <label htmlFor="fullName" className="block text-sm font-medium text-gray-700 mb-2">
          Full Name *
        </label>
        <input
          type="text"
          id="fullName"
          value={formData.fullName}
          onChange={(e) => setFormData({ ...formData, fullName: e.target.value })}
          className={`w-full px-4 py-3 border rounded-lg focus:ring-2 focus:ring-blue-500 focus:border-transparent ${
            errors.fullName ? 'border-red-500' : 'border-gray-300'
          }`}
          placeholder="John Doe"
          disabled={isLoading}
        />
        {errors.fullName && <p className="mt-1 text-sm text-red-600">{errors.fullName}</p>}
      </div>

      {/* Investor Type */}
      <div>
        <label className="block text-sm font-medium text-gray-700 mb-2">
          Investor Type *
        </label>
        <div className="space-y-2">
          {[
            { value: 'individual', label: 'Individual Investor' },
            { value: 'institutional', label: 'Institutional Investor' },
            { value: 'accredited', label: 'Accredited Investor' },
          ].map((option) => (
            <label key={option.value} className="flex items-center">
              <input
                type="radio"
                name="investorType"
                value={option.value}
                checked={formData.investorType === option.value}
                onChange={(e) =>
                  setFormData({
                    ...formData,
                    investorType: e.target.value as WaitlistEntry['investorType'],
                  })
                }
                className="mr-3 text-blue-600 focus:ring-blue-500"
                disabled={isLoading}
              />
              <span className="text-gray-700">{option.label}</span>
            </label>
          ))}
        </div>
        {errors.investorType && (
          <p className="mt-1 text-sm text-red-600">{errors.investorType}</p>
        )}
      </div>

      {/* Interests */}
      <div>
        <label className="block text-sm font-medium text-gray-700 mb-2">
          Interests * (Select all that apply)
        </label>
        <div className="grid grid-cols-2 gap-3">
          {INTEREST_OPTIONS.map((option) => (
            <label key={option.value} className="flex items-center">
              <input
                type="checkbox"
                checked={formData.interests.includes(option.value)}
                onChange={() => handleInterestToggle(option.value)}
                className="mr-2 text-blue-600 focus:ring-blue-500 rounded"
                disabled={isLoading}
              />
              <span className="text-gray-700 text-sm">{option.label}</span>
            </label>
          ))}
        </div>
        {errors.interests && <p className="mt-1 text-sm text-red-600">{errors.interests}</p>}
      </div>

      {/* Referral Source (Optional) */}
      <div>
        <label htmlFor="referralSource" className="block text-sm font-medium text-gray-700 mb-2">
          How did you hear about us? (Optional)
        </label>
        <input
          type="text"
          id="referralSource"
          value={formData.referralSource}
          onChange={(e) => setFormData({ ...formData, referralSource: e.target.value })}
          className="w-full px-4 py-3 border border-gray-300 rounded-lg focus:ring-2 focus:ring-blue-500 focus:border-transparent"
          placeholder="Google, Twitter, Friend, etc."
          disabled={isLoading}
        />
      </div>

      {/* Error Message */}
      {displayError && (
        <div className="bg-red-50 border border-red-200 rounded-lg p-4">
          <p className="text-sm text-red-600">{displayError}</p>
        </div>
      )}

      {/* Submit Button */}
      <div className="flex gap-4">
        <button
          type="submit"
          disabled={isLoading}
          className="flex-1 px-6 py-3 bg-blue-600 text-white font-semibold rounded-lg hover:bg-blue-700 disabled:bg-gray-400 disabled:cursor-not-allowed transition-colors flex items-center justify-center"
        >
          {isLoading ? (
            <>
              <svg
                className="animate-spin -ml-1 mr-3 h-5 w-5 text-white"
                xmlns="http://www.w3.org/2000/svg"
                fill="none"
                viewBox="0 0 24 24"
              >
                <circle
                  className="opacity-25"
                  cx="12"
                  cy="12"
                  r="10"
                  stroke="currentColor"
                  strokeWidth="4"
                ></circle>
                <path
                  className="opacity-75"
                  fill="currentColor"
                  d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"
                ></path>
              </svg>
              Submitting...
            </>
          ) : (
            'Join Waitlist'
          )}
        </button>

        {onCancel && (
          <button
            type="button"
            onClick={onCancel}
            disabled={isLoading}
            className="px-6 py-3 border border-gray-300 text-gray-700 font-semibold rounded-lg hover:bg-gray-50 disabled:opacity-50 disabled:cursor-not-allowed transition-colors"
          >
            Cancel
          </button>
        )}
      </div>

      <p className="text-xs text-gray-500 text-center">
        By joining, you agree to our Terms of Service and Privacy Policy
      </p>
    </form>
  );
}
