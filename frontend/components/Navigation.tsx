'use client';

import Link from 'next/link';
import { usePathname } from 'next/navigation';
import { useWallet } from '@/lib/wallet';
import { useKYC } from '@/lib/useKYC';
import { KYCStatusBadge } from './KYCStatusBadge';
import WalletButton from './wallet/WalletButton';

const navItems = [
  { href: '/', label: 'Home' },
  { href: '/assets', label: 'Assets' },
  { href: '/portfolio', label: 'Portfolio' },
  { href: '/governance', label: 'Governance' },
  { href: '/market', label: 'Market' },
  { href: '/bookings', label: 'Bookings' },
  { href: '/revenue', label: 'Revenue' },
  { href: '/damage', label: 'Damage' },
  { href: '/compliance', label: 'Compliance' },
  { href: '/profile', label: 'Profile' },
];

export default function Navigation() {
  const pathname = usePathname();
  const { address, isAuthenticated, activeWallet } = useWallet();
  const { status } = useKYC(address);

  // Format wallet address for display
  const formatAddress = (addr: string | null) => {
    if (!addr) return '';
    return `${addr.slice(0, 4)}...${addr.slice(-4)}`;
  };

  return (
    <nav className="bg-white shadow-sm border-b">
      <div className="container mx-auto px-4">
        <div className="flex items-center justify-between h-16">
          <div className="flex items-center space-x-8">
            <Link href="/" className="text-xl font-bold text-blue-600">
              Co-Ownership
            </Link>
            <div className="hidden md:flex space-x-4">
              {navItems.map((item) => (
                <Link
                  key={item.href}
                  href={item.href}
                  className={`px-3 py-2 rounded-md text-sm font-medium transition-colors ${
                    pathname === item.href
                      ? 'bg-blue-100 text-blue-700'
                      : 'text-gray-700 hover:bg-gray-100'
                  }`}
                >
                  {item.label}
                </Link>
              ))}
            </div>
          </div>
          <div className="flex items-center space-x-4">
            {isAuthenticated && address && (
              <div className="hidden md:flex items-center space-x-3">
                <div className="flex items-center space-x-2 text-sm text-gray-600">
                  <div className="w-2 h-2 bg-green-500 rounded-full"></div>
                  <span className="text-xs text-gray-500 capitalize">{activeWallet}</span>
                  <span>{formatAddress(address)}</span>
                </div>
                {status && (
                  <KYCStatusBadge status={status} className="text-xs" />
                )}
              </div>
            )}
            <WalletButton />
          </div>
        </div>
      </div>
    </nav>
  );
}
