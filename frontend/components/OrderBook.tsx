'use client';

import { OrderBook as OrderBookType, OrderBookEntry } from '@/lib/types';
import { formatUSD, formatNumber } from '@/lib/utils';

interface OrderBookProps {
  orderBook: OrderBookType;
  onSelectOrder?: (pricePerFraction: number) => void;
}

export default function OrderBook({ orderBook, onSelectOrder }: OrderBookProps) {
  const maxVolume = Math.max(
    ...orderBook.sellOrders.map((entry) => entry.totalFractions),
    1
  );

  const priceChangeColor = orderBook.priceChange24h >= 0 ? 'text-green-600' : 'text-red-600';
  const priceChangeSign = orderBook.priceChange24h >= 0 ? '+' : '';

  return (
    <div className="bg-white rounded-lg shadow-md p-6">
      <div className="mb-6">
        <h2 className="text-2xl font-bold text-gray-900 mb-2">
          {orderBook.assetTitle}
        </h2>
        <div className="flex items-center gap-4 text-sm">
          {orderBook.lastTradePrice && (
            <div>
              <span className="text-gray-600">Last Price: </span>
              <span className="font-semibold text-gray-900">
                {formatUSD(orderBook.lastTradePrice)}
              </span>
            </div>
          )}
          <div>
            <span className="text-gray-600">24h Change: </span>
            <span className={`font-semibold ${priceChangeColor}`}>
              {priceChangeSign}{orderBook.priceChange24h.toFixed(2)}%
            </span>
          </div>
          <div>
            <span className="text-gray-600">24h Volume: </span>
            <span className="font-semibold text-gray-900">
              {formatNumber(orderBook.volume24h)} fractions
            </span>
          </div>
        </div>
      </div>

      <div className="space-y-2">
        <div className="grid grid-cols-3 gap-4 text-sm font-medium text-gray-600 pb-2 border-b">
          <div>Price (USD)</div>
          <div className="text-right">Fractions</div>
          <div className="text-right">Total (USD)</div>
        </div>

        {orderBook.sellOrders.length === 0 ? (
          <div className="text-center py-8 text-gray-500">
            <p>No sell orders available</p>
            <p className="text-sm mt-1">Be the first to list fractions for sale</p>
          </div>
        ) : (
          <div className="space-y-1">
            {orderBook.sellOrders.map((entry, index) => {
              const volumePercentage = (entry.totalFractions / maxVolume) * 100;
              const totalValue = entry.pricePerFraction * entry.totalFractions;

              return (
                <div
                  key={index}
                  className="relative grid grid-cols-3 gap-4 text-sm py-2 px-3 rounded hover:bg-gray-50 cursor-pointer transition-colors"
                  onClick={() => onSelectOrder?.(entry.pricePerFraction)}
                >
                  {/* Volume bar background */}
                  <div
                    className="absolute inset-y-0 right-0 bg-red-50 rounded"
                    style={{ width: `${volumePercentage}%` }}
                  />

                  {/* Content */}
                  <div className="relative font-medium text-red-600">
                    {formatUSD(entry.pricePerFraction)}
                  </div>
                  <div className="relative text-right text-gray-900">
                    {formatNumber(entry.totalFractions)}
                    {entry.orderCount > 1 && (
                      <span className="text-xs text-gray-500 ml-1">
                        ({entry.orderCount} orders)
                      </span>
                    )}
                  </div>
                  <div className="relative text-right text-gray-600">
                    {formatUSD(totalValue)}
                  </div>
                </div>
              );
            })}
          </div>
        )}
      </div>

      {orderBook.sellOrders.length > 0 && (
        <div className="mt-4 pt-4 border-t text-sm text-gray-600">
          <div className="flex justify-between">
            <span>Total Available:</span>
            <span className="font-medium text-gray-900">
              {formatNumber(
                orderBook.sellOrders.reduce((sum, entry) => sum + entry.totalFractions, 0)
              )}{' '}
              fractions
            </span>
          </div>
        </div>
      )}
    </div>
  );
}
