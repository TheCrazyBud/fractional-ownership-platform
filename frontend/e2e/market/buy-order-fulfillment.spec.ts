import { test, expect } from '@playwright/test';
import { MarketPage } from '../pages/market.page';
import { mockWalletConnection, mockWalletSignature, mockWalletPayment } from '../helpers/wallet-mock';
import { mockApiResponse, mockApiError } from '../helpers/api-mock';

test.describe('Secondary Market - Buy Order Fulfillment', () => {
  let marketPage: MarketPage;
  
  test.beforeEach(async ({ page }) => {
    marketPage = new MarketPage(page);
    
    // Mock wallet connection
    await mockWalletConnection(page, {
      publicKey: 'BuyerPublicKey456',
      connected: true
    });
    
    // Mock user authentication
    await mockApiResponse(page, '/api/auth/me', {
      id: 'user-buyer-1',
      email: 'buyer@example.com',
      kycStatus: 'approved',
      accreditationStatus: 'verified'
    });
    
    // Mock available sell orders
    await mockApiResponse(page, '/api/market/orders?type=sell', {
      orders: [
        {
          id: 'order-sell-1',
          type: 'sell',
          assetId: 'asset-1',
          assetName: 'Luxury Villa in Miami',
          quantity: 10,
          price: 10500,
          sellerId: 'user-seller-1',
          status: 'open',
          createdAt: new Date().toISOString()
        },
        {
          id: 'order-sell-2',
          type: 'sell',
          assetId: 'asset-1',
          assetName: 'Luxury Villa in Miami',
          quantity: 5,
          price: 11000,
          sellerId: 'user-seller-2',
          status: 'open',
          createdAt: new Date().toISOString()
        }
      ]
    });
    
    await marketPage.goto();
  });
  
  test('should successfully create and fulfill a buy order', async ({ page }) => {
    await mockWalletPayment(page, {
      signature: 'payment-signature-1',
      amount: 105000, // 10 fractions * 10500
      success: true
    });
    
    // Mock buy order creation
    await mockApiResponse(page, '/api/market/orders', {
      id: 'order-buy-1',
      type: 'buy',
      assetId: 'asset-1',
      quantity: 10,
      price: 10500,
      status: 'pending',
      createdAt: new Date().toISOString()
    }, 'POST');
    
    // Mock order matching
    await mockApiResponse(page, '/api/market/orders/order-buy-1/match', {
      matchedOrders: [
        {
          id: 'order-sell-1',
          quantity: 10,
          price: 10500
        }
      ]
    });
    
    // Mock trade execution
    await mockApiResponse(page, '/api/market/trades', {
      id: 'trade-1',
      buyOrderId: 'order-buy-1',
      sellOrderId: 'order-sell-1',
      assetId: 'asset-1',
      quantity: 10,
      price: 10500,
      totalAmount: 105000,
      status: 'completed',
      executedAt: new Date().toISOString()
    }, 'POST');
    
    await marketPage.createBuyOrder('asset-1', 10, 10500, 'solana');
    
    // Verify success message
    await expect(marketPage.buyOrderSuccessMessage).toBeVisible();
    await expect(marketPage.buyOrderSuccessMessage).toContainText('Buy order created and matched successfully');
    
    // Verify trade appears in history
    await marketPage.waitForTradeToAppear('trade-1');
    await expect(marketPage.tradeRow('trade-1')).toBeVisible();
  });
  
  test('should handle partial order fulfillment', async ({ page }) => {
    await mockWalletPayment(page, {
      signature: 'payment-signature-2',
      amount: 52500, // 5 fractions * 10500
      success: true
    });
    
    // Mock buy order for 10 fractions
    await mockApiResponse(page, '/api/market/orders', {
      id: 'order-buy-2',
      type: 'buy',
      assetId: 'asset-1',
      quantity: 10,
      price: 10500,
      status: 'pending',
      createdAt: new Date().toISOString()
    }, 'POST');
    
    // Mock partial match (only 5 fractions available at this price)
    await mockApiResponse(page, '/api/market/orders/order-buy-2/match', {
      matchedOrders: [
        {
          id: 'order-sell-1',
          quantity: 5, // Only 5 available
          price: 10500
        }
      ],
      remainingQuantity: 5
    });
    
    // Mock partial trade execution
    await mockApiResponse(page, '/api/market/trades', {
      id: 'trade-2',
      buyOrderId: 'order-buy-2',
      sellOrderId: 'order-sell-1',
      assetId: 'asset-1',
      quantity: 5,
      price: 10500,
      totalAmount: 52500,
      status: 'completed',
      executedAt: new Date().toISOString()
    }, 'POST');
    
    await marketPage.createBuyOrder('asset-1', 10, 10500, 'solana');
    
    // Verify partial fulfillment message
    await expect(marketPage.buyOrderSuccessMessage).toBeVisible();
    await expect(marketPage.buyOrderSuccessMessage).toContainText('Partially filled: 5 of 10 fractions');
    
    // Verify remaining order is still open
    const orderStatus = await marketPage.getOrderStatus('order-buy-2');
    expect(orderStatus).toContain('partially_filled');
  });
  
  test('should validate sufficient wallet balance', async ({ page }) => {
    // Mock insufficient balance
    await mockWalletConnection(page, {
      publicKey: 'BuyerPublicKey456',
      connected: true,
      balance: 50000 // Not enough for 10 fractions at 10500 each
    });
    
    await marketPage.createBuyOrderButton.click();
    await marketPage.buyAssetSelect.selectOption('asset-1');
    await marketPage.buyQuantityInput.fill('10');
    await marketPage.buyPriceInput.fill('10500');
    await marketPage.submitBuyOrderButton.click();
    
    // Verify insufficient balance error
    await expect(marketPage.insufficientBalanceError).toBeVisible();
    await expect(marketPage.insufficientBalanceError).toContainText('Insufficient balance');
  });
  
  test('should handle multiple payment methods', async ({ page }) => {
    // Test Ethereum payment
    await mockWalletPayment(page, {
      signature: 'eth-payment-signature-1',
      amount: 105000,
      success: true,
      chain: 'ethereum'
    });
    
    await mockApiResponse(page, '/api/market/orders', {
      id: 'order-buy-3',
      type: 'buy',
      assetId: 'asset-1',
      quantity: 10,
      price: 10500,
      paymentMethod: 'ethereum',
      status: 'pending',
      createdAt: new Date().toISOString()
    }, 'POST');
    
    await marketPage.createBuyOrder('asset-1', 10, 10500, 'ethereum');
    
    await expect(marketPage.buyOrderSuccessMessage).toBeVisible();
  });
  
  test('should display matching orders before purchase', async ({ page }) => {
    await marketPage.createBuyOrderButton.click();
    await marketPage.buyAssetSelect.selectOption('asset-1');
    await marketPage.buyQuantityInput.fill('10');
    await marketPage.buyPriceInput.fill('11000');
    
    // Mock matching orders endpoint
    await mockApiResponse(page, '/api/market/orders/matching', {
      matches: [
        {
          id: 'order-sell-1',
          quantity: 10,
          price: 10500,
          seller: 'user-seller-1'
        },
        {
          id: 'order-sell-2',
          quantity: 5,
          price: 11000,
          seller: 'user-seller-2'
        }
      ]
    });
    
    // Verify matching orders are displayed
    await expect(marketPage.matchingOrdersList).toBeVisible();
    await expect(marketPage.matchingOrderRow('order-sell-1')).toBeVisible();
    await expect(marketPage.matchingOrderRow('order-sell-2')).toBeVisible();
  });
  
  test('should handle order expiration', async ({ page }) => {
    // Mock expired sell order
    await mockApiResponse(page, '/api/market/orders?type=sell', {
      orders: [
        {
          id: 'order-sell-expired',
          type: 'sell',
          assetId: 'asset-1',
          quantity: 10,
          price: 10500,
          status: 'expired',
          expiresAt: new Date(Date.now() - 1000).toISOString()
        }
      ]
    });
    
    await page.reload();
    
    // Verify expired order is not shown or marked as expired
    const expiredOrder = marketPage.orderRow('order-sell-expired');
    await expect(expiredOrder).not.toBeVisible();
  });
  
  test('should enforce transfer restrictions', async ({ page }) => {
    await mockApiResponse(page, '/api/market/orders', {
      id: 'order-buy-4',
      type: 'buy',
      assetId: 'asset-1',
      quantity: 10,
      price: 10500,
      status: 'pending',
      createdAt: new Date().toISOString()
    }, 'POST');
    
    // Mock transfer restriction check failure
    await mockApiError(page, '/api/market/orders/order-buy-4/match', 403, 
      'Transfer restricted: Buyer not accredited', 'POST');
    
    await marketPage.createBuyOrder('asset-1', 10, 10500, 'solana');
    
    // Verify restriction error
    await expect(marketPage.errorMessage).toBeVisible();
    await expect(marketPage.errorMessage).toContainText('Transfer restricted');
  });
  
  test('should update portfolio after successful trade', async ({ page }) => {
    await mockWalletPayment(page, {
      signature: 'payment-signature-3',
      amount: 105000,
      success: true
    });
    
    await mockApiResponse(page, '/api/market/orders', {
      id: 'order-buy-5',
      type: 'buy',
      assetId: 'asset-1',
      quantity: 10,
      price: 10500,
      status: 'pending',
      createdAt: new Date().toISOString()
    }, 'POST');
    
    await mockApiResponse(page, '/api/market/trades', {
      id: 'trade-3',
      buyOrderId: 'order-buy-5',
      sellOrderId: 'order-sell-1',
      assetId: 'asset-1',
      quantity: 10,
      price: 10500,
      status: 'completed',
      executedAt: new Date().toISOString()
    }, 'POST');
    
    // Mock updated portfolio
    await mockApiResponse(page, '/api/portfolio', {
      assets: [
        {
          id: 'asset-1',
          name: 'Luxury Villa in Miami',
          ownedFractions: 10,
          totalFractions: 1000,
          currentValue: 105000
        }
      ]
    });
    
    await marketPage.createBuyOrder('asset-1', 10, 10500, 'solana');
    
    await expect(marketPage.buyOrderSuccessMessage).toBeVisible();
    
    // Navigate to portfolio to verify update
    await page.goto('/portfolio');
    const assetCard = page.locator('[data-testid="asset-card-asset-1"]');
    await expect(assetCard).toContainText('10 fractions');
  });
  
  test('should handle payment confirmation timeout', async ({ page }) => {
    // Mock payment timeout
    await mockWalletPayment(page, {
      signature: null,
      amount: 105000,
      success: false,
      error: 'Payment confirmation timeout'
    });
    
    await marketPage.createBuyOrder('asset-1', 10, 10500, 'solana');
    
    // Verify timeout error
    await expect(marketPage.errorMessage).toBeVisible();
    await expect(marketPage.errorMessage).toContainText('Payment confirmation timeout');
  });
  
  test('should display trade execution details', async ({ page }) => {
    await mockWalletPayment(page, {
      signature: 'payment-signature-4',
      amount: 105000,
      success: true
    });
    
    await mockApiResponse(page, '/api/market/orders', {
      id: 'order-buy-6',
      type: 'buy',
      assetId: 'asset-1',
      quantity: 10,
      price: 10500,
      status: 'pending',
      createdAt: new Date().toISOString()
    }, 'POST');
    
    await mockApiResponse(page, '/api/market/trades', {
      id: 'trade-4',
      buyOrderId: 'order-buy-6',
      sellOrderId: 'order-sell-1',
      assetId: 'asset-1',
      assetName: 'Luxury Villa in Miami',
      quantity: 10,
      price: 10500,
      totalAmount: 105000,
      fees: 1050, // 1% fee
      netAmount: 103950,
      status: 'completed',
      executedAt: new Date().toISOString(),
      transactionHash: 'tx-hash-123'
    }, 'POST');
    
    await marketPage.createBuyOrder('asset-1', 10, 10500, 'solana');
    
    await expect(marketPage.buyOrderSuccessMessage).toBeVisible();
    
    // Verify trade details
    await marketPage.waitForTradeToAppear('trade-4');
    const tradeDetails = page.locator('[data-testid="trade-details-trade-4"]');
    await expect(tradeDetails).toContainText('10 fractions');
    await expect(tradeDetails).toContainText('10500');
    await expect(tradeDetails).toContainText('105000');
    await expect(tradeDetails).toContainText('tx-hash-123');
  });
});
