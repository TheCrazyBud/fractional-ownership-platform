import { test, expect } from '@playwright/test';
import { MarketPage } from '../pages/market.page';
import { mockWalletConnection, mockWalletPayment } from '../helpers/wallet-mock';
import { mockApiResponse } from '../helpers/api-mock';

test.describe('Secondary Market - Order Matching', () => {
  let marketPage: MarketPage;
  
  test.beforeEach(async ({ page }) => {
    marketPage = new MarketPage(page);
    
    await mockWalletConnection(page, {
      publicKey: 'TraderPublicKey789',
      connected: true
    });
    
    await mockApiResponse(page, '/api/auth/me', {
      id: 'user-trader-1',
      email: 'trader@example.com',
      kycStatus: 'approved',
      accreditationStatus: 'verified'
    });
    
    await marketPage.goto();
  });
  
  test('should match buy order with exact price sell order', async ({ page }) => {
    // Mock sell orders
    await mockApiResponse(page, '/api/market/orders?type=sell&assetId=asset-1', {
      orders: [
        {
          id: 'order-sell-1',
          quantity: 10,
          price: 10500,
          status: 'open'
        }
      ]
    });
    
    await mockWalletPayment(page, {
      signature: 'match-payment-1',
      amount: 105000,
      success: true
    });
    
    // Mock buy order creation
    await mockApiResponse(page, '/api/market/orders', {
      id: 'order-buy-1',
      type: 'buy',
      assetId: 'asset-1',
      quantity: 10,
      price: 10500,
      status: 'pending'
    }, 'POST');
    
    // Mock exact match
    await mockApiResponse(page, '/api/market/orders/order-buy-1/match', {
      matched: true,
      matchedOrders: [
        {
          id: 'order-sell-1',
          quantity: 10,
          price: 10500,
          matchType: 'exact'
        }
      ]
    });
    
    await mockApiResponse(page, '/api/market/trades', {
      id: 'trade-1',
      buyOrderId: 'order-buy-1',
      sellOrderId: 'order-sell-1',
      quantity: 10,
      price: 10500,
      status: 'completed'
    }, 'POST');
    
    await marketPage.createBuyOrder('asset-1', 10, 10500, 'solana');
    
    await expect(marketPage.buyOrderSuccessMessage).toBeVisible();
    await expect(marketPage.buyOrderSuccessMessage).toContainText('Order matched and executed');
  });
  
  test('should match buy order with lower price sell orders', async ({ page }) => {
    // Mock sell orders at different prices
    await mockApiResponse(page, '/api/market/orders?type=sell&assetId=asset-1', {
      orders: [
        {
          id: 'order-sell-1',
          quantity: 5,
          price: 10000,
          status: 'open'
        },
        {
          id: 'order-sell-2',
          quantity: 5,
          price: 10200,
          status: 'open'
        }
      ]
    });
    
    await mockWalletPayment(page, {
      signature: 'match-payment-2',
      amount: 102000, // 5*10000 + 5*10200
      success: true
    });
    
    await mockApiResponse(page, '/api/market/orders', {
      id: 'order-buy-2',
      type: 'buy',
      assetId: 'asset-1',
      quantity: 10,
      price: 10500, // Willing to pay up to 10500
      status: 'pending'
    }, 'POST');
    
    // Mock multiple matches at better prices
    await mockApiResponse(page, '/api/market/orders/order-buy-2/match', {
      matched: true,
      matchedOrders: [
        {
          id: 'order-sell-1',
          quantity: 5,
          price: 10000,
          matchType: 'better_price'
        },
        {
          id: 'order-sell-2',
          quantity: 5,
          price: 10200,
          matchType: 'better_price'
        }
      ],
      averagePrice: 10100
    });
    
    await mockApiResponse(page, '/api/market/trades', {
      trades: [
        {
          id: 'trade-2a',
          buyOrderId: 'order-buy-2',
          sellOrderId: 'order-sell-1',
          quantity: 5,
          price: 10000,
          status: 'completed'
        },
        {
          id: 'trade-2b',
          buyOrderId: 'order-buy-2',
          sellOrderId: 'order-sell-2',
          quantity: 5,
          price: 10200,
          status: 'completed'
        }
      ]
    }, 'POST');
    
    await marketPage.createBuyOrder('asset-1', 10, 10500, 'solana');
    
    await expect(marketPage.buyOrderSuccessMessage).toBeVisible();
    await expect(marketPage.buyOrderSuccessMessage).toContainText('Average price: 10100');
  });
  
  test('should handle no matching orders', async ({ page }) => {
    // Mock no sell orders available
    await mockApiResponse(page, '/api/market/orders?type=sell&assetId=asset-1', {
      orders: []
    });
    
    await mockApiResponse(page, '/api/market/orders', {
      id: 'order-buy-3',
      type: 'buy',
      assetId: 'asset-1',
      quantity: 10,
      price: 10500,
      status: 'open'
    }, 'POST');
    
    // Mock no matches found
    await mockApiResponse(page, '/api/market/orders/order-buy-3/match', {
      matched: false,
      matchedOrders: [],
      message: 'No matching sell orders found'
    });
    
    await marketPage.createBuyOrder('asset-1', 10, 10500, 'solana');
    
    // Verify order is created but not matched
    await expect(marketPage.buyOrderSuccessMessage).toBeVisible();
    await expect(marketPage.buyOrderSuccessMessage).toContainText('Order created, waiting for match');
    
    const orderStatus = await marketPage.getOrderStatus('order-buy-3');
    expect(orderStatus).toContain('open');
  });
  
  test('should prioritize best price matches', async ({ page }) => {
    // Mock sell orders at various prices
    await mockApiResponse(page, '/api/market/orders?type=sell&assetId=asset-1', {
      orders: [
        {
          id: 'order-sell-1',
          quantity: 10,
          price: 10000,
          status: 'open',
          createdAt: '2024-01-01T10:00:00Z'
        },
        {
          id: 'order-sell-2',
          quantity: 10,
          price: 10200,
          status: 'open',
          createdAt: '2024-01-01T09:00:00Z'
        },
        {
          id: 'order-sell-3',
          quantity: 10,
          price: 9800,
          status: 'open',
          createdAt: '2024-01-01T11:00:00Z'
        }
      ]
    });
    
    await mockWalletPayment(page, {
      signature: 'match-payment-3',
      amount: 98000,
      success: true
    });
    
    await mockApiResponse(page, '/api/market/orders', {
      id: 'order-buy-4',
      type: 'buy',
      assetId: 'asset-1',
      quantity: 10,
      price: 10500,
      status: 'pending'
    }, 'POST');
    
    // Mock best price match (lowest sell price)
    await mockApiResponse(page, '/api/market/orders/order-buy-4/match', {
      matched: true,
      matchedOrders: [
        {
          id: 'order-sell-3',
          quantity: 10,
          price: 9800,
          matchType: 'best_price'
        }
      ]
    });
    
    await mockApiResponse(page, '/api/market/trades', {
      id: 'trade-3',
      buyOrderId: 'order-buy-4',
      sellOrderId: 'order-sell-3',
      quantity: 10,
      price: 9800,
      status: 'completed'
    }, 'POST');
    
    await marketPage.createBuyOrder('asset-1', 10, 10500, 'solana');
    
    await expect(marketPage.buyOrderSuccessMessage).toBeVisible();
    
    // Verify best price was matched
    await marketPage.waitForTradeToAppear('trade-3');
    const tradePrice = await marketPage.tradePrice('trade-3');
    expect(tradePrice).toContain('9800');
  });
  
  test('should handle time priority for same price orders', async ({ page }) => {
    // Mock sell orders at same price, different times
    await mockApiResponse(page, '/api/market/orders?type=sell&assetId=asset-1', {
      orders: [
        {
          id: 'order-sell-1',
          quantity: 10,
          price: 10500,
          status: 'open',
          createdAt: '2024-01-01T10:00:00Z'
        },
        {
          id: 'order-sell-2',
          quantity: 10,
          price: 10500,
          status: 'open',
          createdAt: '2024-01-01T09:00:00Z' // Earlier order
        }
      ]
    });
    
    await mockWalletPayment(page, {
      signature: 'match-payment-4',
      amount: 105000,
      success: true
    });
    
    await mockApiResponse(page, '/api/market/orders', {
      id: 'order-buy-5',
      type: 'buy',
      assetId: 'asset-1',
      quantity: 10,
      price: 10500,
      status: 'pending'
    }, 'POST');
    
    // Mock match with earlier order (time priority)
    await mockApiResponse(page, '/api/market/orders/order-buy-5/match', {
      matched: true,
      matchedOrders: [
        {
          id: 'order-sell-2',
          quantity: 10,
          price: 10500,
          matchType: 'time_priority'
        }
      ]
    });
    
    await mockApiResponse(page, '/api/market/trades', {
      id: 'trade-4',
      buyOrderId: 'order-buy-5',
      sellOrderId: 'order-sell-2',
      quantity: 10,
      price: 10500,
      status: 'completed'
    }, 'POST');
    
    await marketPage.createBuyOrder('asset-1', 10, 10500, 'solana');
    
    await expect(marketPage.buyOrderSuccessMessage).toBeVisible();
    
    // Verify earlier order was matched
    await marketPage.waitForTradeToAppear('trade-4');
  });
  
  test('should handle partial quantity matching', async ({ page }) => {
    // Mock sell order with partial quantity
    await mockApiResponse(page, '/api/market/orders?type=sell&assetId=asset-1', {
      orders: [
        {
          id: 'order-sell-1',
          quantity: 7, // Less than requested
          price: 10500,
          status: 'open'
        }
      ]
    });
    
    await mockWalletPayment(page, {
      signature: 'match-payment-5',
      amount: 73500, // 7 * 10500
      success: true
    });
    
    await mockApiResponse(page, '/api/market/orders', {
      id: 'order-buy-6',
      type: 'buy',
      assetId: 'asset-1',
      quantity: 10,
      price: 10500,
      status: 'pending'
    }, 'POST');
    
    // Mock partial match
    await mockApiResponse(page, '/api/market/orders/order-buy-6/match', {
      matched: true,
      partial: true,
      matchedOrders: [
        {
          id: 'order-sell-1',
          quantity: 7,
          price: 10500,
          matchType: 'partial'
        }
      ],
      remainingQuantity: 3
    });
    
    await mockApiResponse(page, '/api/market/trades', {
      id: 'trade-5',
      buyOrderId: 'order-buy-6',
      sellOrderId: 'order-sell-1',
      quantity: 7,
      price: 10500,
      status: 'completed'
    }, 'POST');
    
    await marketPage.createBuyOrder('asset-1', 10, 10500, 'solana');
    
    await expect(marketPage.buyOrderSuccessMessage).toBeVisible();
    await expect(marketPage.buyOrderSuccessMessage).toContainText('Partially filled: 7 of 10');
    
    // Verify remaining order is still open
    const orderStatus = await marketPage.getOrderStatus('order-buy-6');
    expect(orderStatus).toContain('partially_filled');
  });
  
  test('should display matching orders preview before confirmation', async ({ page }) => {
    await mockApiResponse(page, '/api/market/orders?type=sell&assetId=asset-1', {
      orders: [
        {
          id: 'order-sell-1',
          quantity: 5,
          price: 10000,
          status: 'open'
        },
        {
          id: 'order-sell-2',
          quantity: 5,
          price: 10200,
          status: 'open'
        }
      ]
    });
    
    await marketPage.createBuyOrderButton.click();
    await marketPage.buyAssetSelect.selectOption('asset-1');
    await marketPage.buyQuantityInput.fill('10');
    await marketPage.buyPriceInput.fill('10500');
    
    // Mock matching preview
    await mockApiResponse(page, '/api/market/orders/preview-match', {
      potentialMatches: [
        {
          id: 'order-sell-1',
          quantity: 5,
          price: 10000,
          seller: 'user-seller-1'
        },
        {
          id: 'order-sell-2',
          quantity: 5,
          price: 10200,
          seller: 'user-seller-2'
        }
      ],
      totalQuantity: 10,
      averagePrice: 10100,
      totalCost: 101000
    });
    
    // Verify preview is displayed
    const matchPreview = page.locator('[data-testid="match-preview"]');
    await expect(matchPreview).toBeVisible();
    await expect(matchPreview).toContainText('2 matching orders');
    await expect(matchPreview).toContainText('Average price: 10100');
    await expect(matchPreview).toContainText('Total cost: 101000');
  });
  
  test('should handle cross-asset matching restrictions', async ({ page }) => {
    // Attempt to match orders from different assets (should fail)
    await mockApiResponse(page, '/api/market/orders', {
      id: 'order-buy-7',
      type: 'buy',
      assetId: 'asset-1',
      quantity: 10,
      price: 10500,
      status: 'pending'
    }, 'POST');
    
    await mockApiResponse(page, '/api/market/orders/order-buy-7/match', {
      matched: false,
      error: 'Cannot match orders from different assets'
    });
    
    await marketPage.createBuyOrder('asset-1', 10, 10500, 'solana');
    
    // Verify error handling
    await expect(marketPage.errorMessage).toBeVisible();
  });
  
  test('should update order book after successful match', async ({ page }) => {
    await mockWalletPayment(page, {
      signature: 'match-payment-6',
      amount: 105000,
      success: true
    });
    
    await mockApiResponse(page, '/api/market/orders', {
      id: 'order-buy-8',
      type: 'buy',
      assetId: 'asset-1',
      quantity: 10,
      price: 10500,
      status: 'pending'
    }, 'POST');
    
    await mockApiResponse(page, '/api/market/orders/order-buy-8/match', {
      matched: true,
      matchedOrders: [
        {
          id: 'order-sell-1',
          quantity: 10,
          price: 10500
        }
      ]
    });
    
    await mockApiResponse(page, '/api/market/trades', {
      id: 'trade-6',
      buyOrderId: 'order-buy-8',
      sellOrderId: 'order-sell-1',
      quantity: 10,
      price: 10500,
      status: 'completed'
    }, 'POST');
    
    // Mock updated order book (sell order removed)
    await mockApiResponse(page, '/api/market/orders?type=sell&assetId=asset-1', {
      orders: [] // Sell order fulfilled and removed
    });
    
    await marketPage.createBuyOrder('asset-1', 10, 10500, 'solana');
    
    await expect(marketPage.buyOrderSuccessMessage).toBeVisible();
    
    // Verify order book updated
    await page.reload();
    await expect(marketPage.orderRow('order-sell-1')).not.toBeVisible();
  });
});
