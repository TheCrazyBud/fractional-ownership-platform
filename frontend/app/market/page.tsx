'use client';

import { useState, useEffect } from 'react';
import { useWallet } from '@/lib/wallet';
import { useRouter } from 'next/navigation';
import {
  Asset,
  MarketOrder,
  OrderBook as OrderBookType,
  Trade,
  PaymentChain,
  OrderStatus,
} from '@/lib/types';
import { api } from '@/lib/api';
import OrderBook from '@/components/OrderBook';
import SellOrderForm from '@/components/SellOrderForm';
import BuyOrderModal from '@/components/BuyOrderModal';
import TradeHistory from '@/components/TradeHistory';
import ActiveOrders from '@/components/ActiveOrders';
import { KYCGuard } from '@/components/KYCGuard';

export default function MarketPage() {
  const { address } = useWallet();
  const router = useRouter();

  const [selectedAssetId, setSelectedAssetId] = useState<string | null>(null);
  const [assets, setAssets] = useState<Asset[]>([]);
  const [orderBook, setOrderBook] = useState<OrderBookType | null>(null);
  const [trades, setTrades] = useState<Trade[]>([]);
  const [userOrders, setUserOrders] = useState<MarketOrder[]>([]);
  const [userAssets, setUserAssets] = useState<{ [assetId: string]: number }>({});

  const [showSellForm, setShowSellForm] = useState(false);
  const [selectedOrder, setSelectedOrder] = useState<MarketOrder | null>(null);
  const [showBuyModal, setShowBuyModal] = useState(false);

  const [isLoading, setIsLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    loadMarketData();
  }, []);

  useEffect(() => {
    if (address) {
      loadUserData();
    }
  }, [address]);

  useEffect(() => {
    if (selectedAssetId) {
      loadAssetMarketData(selectedAssetId);
    }
  }, [selectedAssetId]);

  const loadMarketData = async () => {
    setIsLoading(true);
    setError(null);

    try {
      // Load assets with available market orders
      const assetsData = await api.asset.getAll({ hasMarketOrders: true }) as Asset[];
      setAssets(assetsData);

      // Select first asset by default
      if (assetsData.length > 0 && !selectedAssetId) {
        setSelectedAssetId(assetsData[0].id);
      }
    } catch (err: any) {
      console.error('Error loading market data:', err);
      setError(err.message || 'Failed to load market data');
    } finally {
      setIsLoading(false);
    }
  };

  const loadUserData = async () => {
    if (!address) return;

    try {
      // Load user's active orders
      const ordersData = await api.market.getUserOrders(address) as MarketOrder[];
      setUserOrders(ordersData);

      // Load user's portfolio to get owned fractions
      // This would come from the portfolio API
      // For now, using mock data
      setUserAssets({
        // assetId: fractionCount
      });
    } catch (err: any) {
      console.error('Error loading user data:', err);
    }
  };

  const loadAssetMarketData = async (assetId: string) => {
    try {
      // Load order book
      const orderBookData = await api.market.getOrderBook(assetId) as OrderBookType;
      setOrderBook(orderBookData);

      // Load recent trades
      const tradesData = await api.market.getTrades({ assetId, limit: 10 }) as Trade[];
      setTrades(tradesData);
    } catch (err: any) {
      console.error('Error loading asset market data:', err);
    }
  };

  const handleCreateSellOrder = async (data: {
    fractionCount: number;
    pricePerFraction: number;
    expiresInDays?: number;
  }) => {
    if (!address || !selectedAssetId) return;

    try {
      await api.market.createSellOrder({
        assetId: selectedAssetId,
        sellerAddress: address,
        fractionCount: data.fractionCount,
        pricePerFraction: data.pricePerFraction,
        expiresInDays: data.expiresInDays,
      });

      // Refresh data
      await loadUserData();
      await loadAssetMarketData(selectedAssetId);
      setShowSellForm(false);

      alert('Sell order created successfully!');
    } catch (err: any) {
      throw new Error(err.message || 'Failed to create sell order');
    }
  };

  const handleBuyOrder = async (data: {
    fractionCount: number;
    paymentChain: PaymentChain;
  }) => {
    if (!address || !selectedOrder) return;

    try {
      const result = await api.market.fillBuyOrder(selectedOrder.id, {
        buyerAddress: address,
        fractionCount: data.fractionCount,
        paymentChain: data.paymentChain,
      });

      // Redirect to payment page
      router.push(`/payment/${result.paymentId}`);
    } catch (err: any) {
      throw new Error(err.message || 'Failed to process buy order');
    }
  };

  const handleCancelOrder = async (orderId: string) => {
    if (!confirm('Are you sure you want to cancel this order?')) return;

    try {
      await api.market.cancelOrder(orderId);

      // Refresh data
      await loadUserData();
      if (selectedAssetId) {
        await loadAssetMarketData(selectedAssetId);
      }

      alert('Order cancelled successfully!');
    } catch (err: any) {
      alert(err.message || 'Failed to cancel order');
    }
  };

  const handleSelectOrderFromBook = (pricePerFraction: number) => {
    // Find an order at this price
    const order = orderBook?.sellOrders.find(
      (entry) => entry.pricePerFraction === pricePerFraction
    );
    if (order) {
      // Create a mock order for the modal
      // In a real implementation, you'd fetch the actual order
      setSelectedOrder({
        id: 'temp',
        assetId: selectedAssetId!,
        assetTitle: orderBook!.assetTitle,
        sellerAddress: 'unknown',
        fractionCount: order.totalFractions,
        pricePerFraction: order.pricePerFraction,
        totalPrice: order.pricePerFraction * order.totalFractions,
        paymentToken: 'USDC',
        status: OrderStatus.ACTIVE,
        createdAt: new Date().toISOString(),
      });
      setShowBuyModal(true);
    }
  };

  const selectedAsset = assets.find((a) => a.id === selectedAssetId);
  const userFractions = selectedAssetId ? userAssets[selectedAssetId] || 0 : 0;

  return (
    <KYCGuard userId={address || null}>
      <div className="container mx-auto px-4 py-8">
        {/* Header */}
        <div className="mb-8">
          <h1 className="text-3xl font-bold mb-2">Secondary Market</h1>
          <p className="text-gray-600">
            Trade ownership fractions with other users. Buy and sell fractions at market prices.
          </p>
        </div>

        {/* Loading State */}
        {isLoading && (
          <div className="text-center py-12">
            <div className="inline-block animate-spin rounded-full h-12 w-12 border-b-2 border-blue-600"></div>
            <p className="mt-4 text-gray-600">Loading market data...</p>
          </div>
        )}

        {/* Error State */}
        {error && (
          <div className="bg-red-50 border border-red-200 rounded-lg p-4 mb-6">
            <p className="text-red-700">{error}</p>
            <button
              onClick={loadMarketData}
              className="mt-2 text-sm text-red-600 hover:text-red-800 underline"
            >
              Try again
            </button>
          </div>
        )}

        {/* Main Content */}
        {!isLoading && !error && (
          <>
            {/* Asset Selector */}
            {assets.length > 0 && (
              <div className="mb-6">
                <label className="block text-sm font-medium text-gray-700 mb-2">
                  Select Asset
                </label>
                <select
                  value={selectedAssetId || ''}
                  onChange={(e) => setSelectedAssetId(e.target.value)}
                  className="w-full md:w-96 px-4 py-2 border border-gray-300 rounded-lg focus:ring-2 focus:ring-blue-500 focus:border-transparent"
                >
                  {assets.map((asset) => (
                    <option key={asset.id} value={asset.id}>
                      {asset.title}
                    </option>
                  ))}
                </select>
              </div>
            )}

            {/* Empty State */}
            {assets.length === 0 && (
              <div className="text-center py-12 bg-gray-50 rounded-lg">
                <svg
                  className="mx-auto h-12 w-12 text-gray-400"
                  fill="none"
                  stroke="currentColor"
                  viewBox="0 0 24 24"
                >
                  <path
                    strokeLinecap="round"
                    strokeLinejoin="round"
                    strokeWidth={2}
                    d="M3 3h2l.4 2M7 13h10l4-8H5.4M7 13L5.4 5M7 13l-2.293 2.293c-.63.63-.184 1.707.707 1.707H17m0 0a2 2 0 100 4 2 2 0 000-4zm-8 2a2 2 0 11-4 0 2 2 0 014 0z"
                  />
                </svg>
                <h3 className="mt-2 text-sm font-medium text-gray-900">No market activity</h3>
                <p className="mt-1 text-sm text-gray-500">
                  There are no assets with active market orders at the moment.
                </p>
              </div>
            )}

            {/* Market Interface */}
            {selectedAssetId && orderBook && selectedAsset && (
              <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">
                {/* Left Column - Order Book and Sell Form */}
                <div className="lg:col-span-2 space-y-6">
                  {/* Order Book */}
                  <OrderBook
                    orderBook={orderBook}
                    onSelectOrder={handleSelectOrderFromBook}
                  />

                  {/* Sell Form Toggle */}
                  {address && userFractions > 0 && !showSellForm && (
                    <button
                      onClick={() => setShowSellForm(true)}
                      className="w-full px-6 py-3 bg-green-600 text-white font-medium rounded-lg hover:bg-green-700 transition-colors"
                    >
                      Create Sell Order
                    </button>
                  )}

                  {/* Sell Form */}
                  {showSellForm && selectedAsset && (
                    <SellOrderForm
                      asset={selectedAsset}
                      userFractions={userFractions}
                      onSubmit={handleCreateSellOrder}
                      onCancel={() => setShowSellForm(false)}
                    />
                  )}

                  {/* No Fractions Message */}
                  {address && userFractions === 0 && (
                    <div className="bg-blue-50 border border-blue-200 rounded-lg p-4">
                      <p className="text-blue-800 text-sm">
                        You don't own any fractions of this asset. Purchase fractions from the{' '}
                        <a href={`/assets/${selectedAssetId}`} className="underline font-medium">
                          asset detail page
                        </a>{' '}
                        to start selling.
                      </p>
                    </div>
                  )}
                </div>

                {/* Right Column - Trade History and Active Orders */}
                <div className="space-y-6">
                  <TradeHistory trades={trades} />
                  {address && (
                    <ActiveOrders
                      orders={userOrders}
                      onCancelOrder={handleCancelOrder}
                    />
                  )}
                </div>
              </div>
            )}
          </>
        )}

        {/* Buy Order Modal */}
        {selectedOrder && (
          <BuyOrderModal
            order={selectedOrder}
            isOpen={showBuyModal}
            onClose={() => {
              setShowBuyModal(false);
              setSelectedOrder(null);
            }}
            onConfirm={handleBuyOrder}
          />
        )}

        {/* Market Stats */}
        {!isLoading && !error && assets.length > 0 && (
          <div className="mt-8 grid grid-cols-1 md:grid-cols-4 gap-4">
            <div className="bg-white rounded-lg shadow p-4">
              <p className="text-sm text-gray-600">Assets Trading</p>
              <p className="text-2xl font-bold text-gray-900">{assets.length}</p>
            </div>
            <div className="bg-white rounded-lg shadow p-4">
              <p className="text-sm text-gray-600">Active Orders</p>
              <p className="text-2xl font-bold text-blue-600">
                {userOrders.filter((o) => o.status === OrderStatus.ACTIVE).length}
              </p>
            </div>
            <div className="bg-white rounded-lg shadow p-4">
              <p className="text-sm text-gray-600">24h Volume</p>
              <p className="text-2xl font-bold text-green-600">
                {orderBook?.volume24h || 0}
              </p>
            </div>
            <div className="bg-white rounded-lg shadow p-4">
              <p className="text-sm text-gray-600">Recent Trades</p>
              <p className="text-2xl font-bold text-purple-600">{trades.length}</p>
            </div>
          </div>
        )}
      </div>
    </KYCGuard>
  );
}

