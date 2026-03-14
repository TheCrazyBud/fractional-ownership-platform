'use client';

import { KYCStatus } from '@/lib/types';

interface KYCStatusBadgeProps {
  status: KYCStatus | null;
  className?: string;
}

export function KYCStatusBadge({ status, className = '' }: KYCStatusBadgeProps) {
  if (!status) {
    return (
      <span className={`inline-flex items-center px-3 py-1 rounded-full text-sm font-medium bg-gray-100 text-gray-800 ${className}`}>
        Not Started
      </span>
    );
  }

  const statusConfig = {
    [KYCStatus.PENDING]: {
      label: 'Pending Review',
      bgColor: 'bg-yellow-100',
      textColor: 'text-yellow-800',
      icon: '⏳',
    },
    [KYCStatus.APPROVED]: {
      label: 'Verified',
      bgColor: 'bg-green-100',
      textColor: 'text-green-800',
      icon: '✓',
    },
    [KYCStatus.REJECTED]: {
      label: 'Rejected',
      bgColor: 'bg-red-100',
      textColor: 'text-red-800',
      icon: '✗',
    },
    [KYCStatus.EXPIRED]: {
      label: 'Expired',
      bgColor: 'bg-orange-100',
      textColor: 'text-orange-800',
      icon: '⚠',
    },
  };

  const config = statusConfig[status];

  return (
    <span className={`inline-flex items-center gap-1 px-3 py-1 rounded-full text-sm font-medium ${config.bgColor} ${config.textColor} ${className}`}>
      <span>{config.icon}</span>
      <span>{config.label}</span>
    </span>
  );
}
