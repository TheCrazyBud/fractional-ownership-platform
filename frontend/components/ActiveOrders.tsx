'use client';

import { MarketOrder, OrderStatus } from '@/lib/types';
import { formatUSD, formatNumber } from '@/lib/utils';

interface ActiveOrdersProps {
  orders: MarketOrder[];
  onCancelOrder: (orderId: string) => Promise<void>;
  isLoading?: boolean;
}

export default function ActiveOrders({ orders, onCancelOrder, isLoading }: ActiveOrdersProps) {
  const formatDate = (dateString: string) => {
    return new Date(dateString).toLocaleDateString('en-US', {
      month: 'short',
      day: 'numeric',
      year: 'numeric',
    });
  };

  const getStatusColor = (status: OrderStatus) => {
    switch (status) {
      case OrderStatus.ACTIVE:
        return 'bg-green-100 text-green-800';
      case OrderStatus.FILLED:
        return 'bg-blue-100 text-blue-800';
      case OrderStatus.CANCELLED:
        return 'bg-gray-100 text-gray-800';
      case OrderStatus.EXPIRED:
        return 'bg-red-100 text-red-800';
      default:
        return 'bg-gray-100 text-gray-800';
    }
  };

  if (isLoading) {
    return (
      <div className="bg-white rounded-lg shadow-md p-6">
        <h2 className="text-xl font-bold text-gray-900 mb-4">Your Active Orders</h2>
        <div className="space-y-3">
          {[1, 2].map((i) => (
            <div key={i} className="animate-pulse">
              <div className="h-24 bg-gray-200 rounded"></div>
            </div>
          ))}
        </div>
      </div>
    );
  }

  const activeOrders = orders.filter((order) => order.status === OrderStatus.ACTIVE);

  return (
    <div className="bg-white rounded-lg shadow-md p-6">
      <h2 className="text-xl font-bold text-gray-900 mb-4">Your Active Orders</h2>

      {activeOrders.length === 0 ? (
        <div className="text-center py-8 text-gray-500">
          <svg
            className="mx-auto h-12 w-12 text-gray-400 mb-2"
            fill="none"
            stroke="currentColor"
            viewBox="0 0 24 24"
          >
            <path
              strokeLinecap="round"
              strokeLinejoin="round"
              strokeWidth={2}
              d="M9 12h6m-6 4h6m2 5H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z"
            />
          </svg>
          <p>No active orders</p>
          <p className="text-sm mt-1">Create a sell order to start trading</p>
        </div>
      ) : (
        <div className="space-y-4">
          {activeOrders.map((order) => (
            <div
              key={order.id}
              className="border border-gray-200 rounded-lg p-4 hover:shadow-md transition-shadow"
            >
              <div className="flex justify-between items-start mb-3">
                <div className="flex-1">
                  <h3 className="font-semibold text-gray-900">{order.assetTitle}</h3>
                  <span className={`inline-block mt-1 px-2 py-1 rounded text-xs font-medium ${getStatusColor(order.status)}`}>
                    {order.status}
                  </span>
                </div>
                <div className="text-right">
                  <div className="text-lg font-bold text-gray-900">
                    {formatUSD(order.totalPrice)}
                  </div>
                  <div className="text-sm text-gray-500">
                    {formatNumber(order.fractionCount)} fractions
                  </div>
                </div>
              </div>

              <div className="grid grid-cols-2 gap-4 mb-3 text-sm">
                <div>
                  <span className="text-gray-600">Price per Fraction:</span>
                  <div className="font-semibold text-gray-900">
                    {formatUSD(order.pricePerFraction)}
                  </div>
                </div>
                <div>
                  <span className="text-gray-600">Payment Token:</span>
                  <div className="font-semibold text-gray-900">
                    {order.paymentToken}
                  </div>
                </div>
              </div>

              <div className="flex justify-between items-center pt-3 border-t border-gray-100 text-sm">
                <div className="text-gray-600">
                  Created: {formatDate(order.createdAt)}
                  {order.expiresAt && (
                    <span className="ml-2">
                      • Expires: {formatDate(order.expiresAt)}
                    </span>
                  )}
                </div>
                {order.status === OrderStatus.ACTIVE && (
                  <button
                    onClick={() => onCancelOrder(order.id)}
                    className="px-4 py-2 text-sm font-medium text-red-600 hover:text-red-800 hover:bg-red-50 rounded transition-colors"
                  >
                    Cancel Order
                  </button>
                )}
              </div>
            </div>
          ))}
        </div>
      )}

      {orders.length > activeOrders.length && (
        <div className="mt-4 pt-4 border-t">
          <button className="text-sm text-blue-600 hover:text-blue-800 font-medium">
            View Order History ({orders.length - activeOrders.length} completed)
          </button>
        </div>
      )}
    </div>
  );
}
