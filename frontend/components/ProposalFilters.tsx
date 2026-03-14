'use client';

import { ProposalStatus, ProposalType } from '@/lib/types';

interface ProposalFiltersProps {
  selectedStatus: ProposalStatus | 'ALL';
  selectedType: ProposalType | 'ALL';
  onStatusChange: (status: ProposalStatus | 'ALL') => void;
  onTypeChange: (type: ProposalType | 'ALL') => void;
}

const statusOptions: Array<{ value: ProposalStatus | 'ALL'; label: string }> = [
  { value: 'ALL', label: 'All Statuses' },
  { value: ProposalStatus.ACTIVE, label: 'Active' },
  { value: ProposalStatus.PASSED, label: 'Passed' },
  { value: ProposalStatus.REJECTED, label: 'Rejected' },
  { value: ProposalStatus.EXECUTED, label: 'Executed' },
  { value: ProposalStatus.CANCELLED, label: 'Cancelled' },
];

const typeOptions: Array<{ value: ProposalType | 'ALL'; label: string }> = [
  { value: 'ALL', label: 'All Types' },
  { value: ProposalType.MAINTENANCE, label: 'Maintenance' },
  { value: ProposalType.USAGE_SCHEDULING, label: 'Usage Scheduling' },
  { value: ProposalType.ASSET_SALE, label: 'Asset Sale' },
  { value: ProposalType.FEE_ADJUSTMENT, label: 'Fee Adjustment' },
  { value: ProposalType.GOVERNANCE_CHANGE, label: 'Governance Change' },
];

export default function ProposalFilters({
  selectedStatus,
  selectedType,
  onStatusChange,
  onTypeChange,
}: ProposalFiltersProps) {
  return (
    <div className="bg-white rounded-lg shadow-md p-4 mb-6">
      <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
        <div>
          <label htmlFor="status-filter" className="block text-sm font-medium text-gray-700 mb-2">
            Status
          </label>
          <select
            id="status-filter"
            value={selectedStatus}
            onChange={(e) => onStatusChange(e.target.value as ProposalStatus | 'ALL')}
            className="w-full px-3 py-2 border border-gray-300 rounded-md focus:outline-none focus:ring-2 focus:ring-blue-500"
          >
            {statusOptions.map((option) => (
              <option key={option.value} value={option.value}>
                {option.label}
              </option>
            ))}
          </select>
        </div>

        <div>
          <label htmlFor="type-filter" className="block text-sm font-medium text-gray-700 mb-2">
            Type
          </label>
          <select
            id="type-filter"
            value={selectedType}
            onChange={(e) => onTypeChange(e.target.value as ProposalType | 'ALL')}
            className="w-full px-3 py-2 border border-gray-300 rounded-md focus:outline-none focus:ring-2 focus:ring-blue-500"
          >
            {typeOptions.map((option) => (
              <option key={option.value} value={option.value}>
                {option.label}
              </option>
            ))}
          </select>
        </div>
      </div>
    </div>
  );
}
