import { test, expect } from '@playwright/test';
import { MarketPage } from '../pages/market.page';
import { mockWalletConnection, mockWalletPayment } from '../helpers/wallet-mock';
import { mockApiResponse, mockApiError } from '../helpers/api-mock';

test.describe('Secondary Market - Trade Execution', () => {
  let marketPage: MarketPage;
  
  test.beforeEach(async ({ page }) => {
    marketPage = new MarketPage(page);
    
    await mockWalletConnection(page, {
      publicKey: 'ExecutorPublicKey999',
      connected: true
    });
    
    await mockApiResponse(page, '/api/auth/me', {
      id: 'user-executor-1',
      email: 'executor@example.com',
      kycStatus: 'approved',
      accreditationStatus: 'verified'
    });
    
    await marketPage.goto();
  });
  
  test('should execute trade with blockchain confirmation', async ({ page }) => {
    await mockWalletPayment(page, {
      signature: 'blockchain-tx-1',
      amount: 105000,
      success: true,
      confirmations: 3
    });
    
    await mockApiResponse(page, '/api/market/orders', {
      id: 'order-buy-1',
      type: 'buy',
      assetId: 'asset-1',
      quantity: 10,
      price: 10500,
      status: 'pending'
    }, 'POST');
    
    await mockApiResponse(page, '/api/market/orders/order-buy-1/match', {
      matched: true,
      matchedOrders: [{ id: 'order-sell-1', quantity: 10, price: 10500 }]
    });
    
    // Mock trade execution with blockchain confirmation
    await mockApiResponse(page, '/api/market/trades', {
      id: 'trade-1',
      buyOrderId: 'order-buy-1',
      sellOrderId: 'order-sell-1',
      assetId: 'asset-1',
      quantity: 10,
      price: 10500,
      totalAmount: 105000,
      status: 'pending_confirmation',
      blockchainTxHash: 'blockchain-tx-1',
      createdAt: new Date().toISOString()
    }, 'POST');
    
    // Mock confirmation update
    await mockApiResponse(page, '/api/market/trades/trade-1', {
      id: 'trade-1',
      status: 'completed',
      blockchainTxHash: 'blockchain-tx-1',
      confirmations: 3,
      confirmedAt: new Date().toISOString()
    });
    
    await marketPage.createBuyOrder('asset-1', 10, 10500, 'solana');
    
    // Verify trade execution
    await expect(marketPage.buyOrderSuccessMessage).toBeVisible();
    await marketPage.waitForTradeToAppear('trade-1');
    
    // Verify blockchain confirmation
    const tradeStatus = page.locator('[data-testid="trade-status-trade-1"]');
    await expect(tradeStatus).toContainText('Confirmed');
  });
  
  test('should handle trade execution failure', async ({ page }) => {
    await mockWalletPayment(page, {
      signature: null,
      amount: 105000,
      success: false,
      error: 'Transaction failed'
    });
    
    await mockApiResponse(page, '/api/market/orders', {
      id: 'order-buy-2',
      type: 'buy',
      assetId: 'asset-1',
      quantity: 10,
      price: 10500,
      status: 'pending'
    }, 'POST');
    
    await mockApiError(page, '/api/market/trades', 500, 'Trade execution failed', 'POST');
    
    await marketPage.createBuyOrder('asset-1', 10, 10500, 'solana');
    
    // Verify error handling
    await expect(marketPage.errorMessage).toBeVisible();
    await expect(marketPage.errorMessage).toContainText('Trade execution failed');
    
    // Verify order status reverted
    const orderStatus = await marketPage.getOrderStatus('order-buy-2');
    expect(orderStatus).toContain('failed');
  });
  
  test('should calculate and display trade fees', async ({ page }) => {
    await mockWalletPayment(page, {
      signature: 'fee-tx-1',
      amount: 106050, // 105000 + 1050 fee (1%)
      success: true
    });
    
    await mockApiResponse(page, '/api/market/orders', {
      id: 'order-buy-3',
      type: 'buy',
      assetId: 'asset-1',
      quantity: 10,
      price: 10500,
      status: 'pending'
    }, 'POST');
    
    await mockApiResponse(page, '/api/market/trades', {
      id: 'trade-2',
      buyOrderId: 'order-buy-3',
      sellOrderId: 'order-sell-1',
      assetId: 'asset-1',
      quantity: 10,
      price: 10500,
      subtotal: 105000,
      platformFee: 1050,
      blockchainFee: 50,
      totalAmount: 106100,
      status: 'completed'
    }, 'POST');
    
    await marketPage.createBuyOrder('asset-1', 10, 10500, 'solana');
    
    await expect(marketPage.buyOrderSuccessMessage).toBeVisible();
    await marketPage.waitForTradeToAppear('trade-2');
    
    // Verify fee breakdown
    const feeBreakdown = page.locator('[data-testid="fee-breakdown-trade-2"]');
    await expect(feeBreakdown).toContainText('Subtotal: 105000');
    await expect(feeBreakdown).toContainText('Platform Fee: 1050');
    await expect(feeBreakdown).toContainText('Blockchain Fee: 50');
    await expect(feeBreakdown).toContainText('Total: 106100');
  });
  
  test('should update ownership records after trade', async ({ page }) => {
    await mockWalletPayment(page, {
      signature: 'ownership-tx-1',
      amount: 105000,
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
    
    await mockApiResponse(page, '/api/market/trades', {
      id: 'trade-3',
      buyOrderId: 'order-buy-4',
      sellOrderId: 'order-sell-1',
      assetId: 'asset-1',
      quantity: 10,
      price: 10500,
      status: 'completed'
    }, 'POST');
    
    // Mock ownership update
    await mockApiResponse(page, '/api/assets/asset-1/ownership', {
      transfers: [
        {
          from: 'user-seller-1',
          to: 'user-executor-1',
          quantity: 10,
          tradeId: 'trade-3',
          timestamp: new Date().toISOString()
        }
      ]
    });
    
    await marketPage.createBuyOrder('asset-1', 10, 10500, 'solana');
    
    await expect(marketPage.buyOrderSuccessMessage).toBeVisible();
    
    // Verify ownership transfer
    await page.goto('/assets/asset-1');
    const ownershipHistory = page.locator('[data-testid="ownership-history"]');
    await expect(ownershipHistory).toContainText('Transferred 10 fractions');
  });
  
  test('should handle concurrent trade execution', async ({ page }) => {
    // Simulate two buyers trying to buy the same sell order
    await mockWalletPayment(page, {
      signature: 'concurrent-tx-1',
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
    
    // Mock race condition - order already filled
    await mockApiError(page, '/api/market/trades', 409, 
      'Sell order already filled by another buyer', 'POST');
    
    await marketPage.createBuyOrder('asset-1', 10, 10500, 'solana');
    
    // Verify conflict handling
    await expect(marketPage.errorMessage).toBeVisible();
    await expect(marketPage.errorMessage).toContainText('Order already filled');
  });
  
  test('should record trade in history', async ({ page }) => {
    await mockWalletPayment(page, {
      signature: 'history-tx-1',
      amount: 105000,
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
    
    await mockApiResponse(page, '/api/market/trades', {
      id: 'trade-4',
      buyOrderId: 'order-buy-6',
      sellOrderId: 'order-sell-1',
      assetId: 'asset-1',
      assetName: 'Luxury Villa in Miami',
      quantity: 10,
      price: 10500,
      totalAmount: 105000,
      buyer: 'user-executor-1',
      seller: 'user-seller-1',
      status: 'completed',
      executedAt: new Date().toISOString()
    }, 'POST');
    
    // Mock trade history
    await mockApiResponse(page, '/api/market/trades/history', {
      trades: [
        {
          id: 'trade-4',
          assetName: 'Luxury Villa in Miami',
          quantity: 10,
          price: 10500,
          totalAmount: 105000,
          type: 'buy',
          executedAt: new Date().toISOString()
        }
      ]
    });
    
    await marketPage.createBuyOrder('asset-1', 10, 10500, 'solana');
    
    await expect(marketPage.buyOrderSuccessMessage).toBeVisible();
    
    // Navigate to trade history
    await page.reload();
    await expect(marketPage.tradeHistorySection).toBeVisible();
    await expect(marketPage.tradeRow('trade-4')).toBeVisible();
    await expect(marketPage.tradeRow('trade-4')).toContainText('Luxury Villa in Miami');
    await expect(marketPage.tradeRow('trade-4')).toContainText('10 fractions');
  });
  
  test('should handle multi-chain trade execution', async ({ page }) => {
    // Test Ethereum trade execution
    await mockWalletPayment(page, {
      signature: 'eth-trade-tx-1',
      amount: 105000,
      success: true,
      chain: 'ethereum'
    });
    
    await mockApiResponse(page, '/api/market/orders', {
      id: 'order-buy-7',
      type: 'buy',
      assetId: 'asset-1',
      quantity: 10,
      price: 10500,
      paymentMethod: 'ethereum',
      status: 'pending'
    }, 'POST');
    
    await mockApiResponse(page, '/api/market/trades', {
      id: 'trade-5',
      buyOrderId: 'order-buy-7',
      sellOrderId: 'order-sell-1',
      assetId: 'asset-1',
      quantity: 10,
      price: 10500,
      paymentMethod: 'ethereum',
      blockchainTxHash: 'eth-trade-tx-1',
      status: 'completed'
    }, 'POST');
    
    await marketPage.createBuyOrder('asset-1', 10, 10500, 'ethereum');
    
    await expect(marketPage.buyOrderSuccessMessage).toBeVisible();
    await marketPage.waitForTradeToAppear('trade-5');
    
    // Verify Ethereum transaction details
    const tradeDetails = page.locator('[data-testid="trade-details-trade-5"]');
    await expect(tradeDetails).toContainText('Ethereum');
  });
  
  test('should send notifications after trade execution', async ({ page }) => {
    await mockWalletPayment(page, {
      signature: 'notify-tx-1',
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
    
    await mockApiResponse(page, '/api/market/trades', {
      id: 'trade-6',
      buyOrderId: 'order-buy-8',
      sellOrderId: 'order-sell-1',
      assetId: 'asset-1',
      quantity: 10,
      price: 10500,
      status: 'completed'
    }, 'POST');
    
    // Mock notification creation
    await mockApiResponse(page, '/api/notifications', {
      notifications: [
        {
          id: 'notif-1',
          type: 'trade_executed',
          message: 'Your buy order for 10 fractions was executed',
          tradeId: 'trade-6',
          read: false
        }
      ]
    });
    
    await marketPage.createBuyOrder('asset-1', 10, 10500, 'solana');
    
    await expect(marketPage.buyOrderSuccessMessage).toBeVisible();
    
    // Verify notification appears
    const notificationBadge = page.locator('[data-testid="notification-badge"]');
    await expect(notificationBadge).toBeVisible();
    await expect(notificationBadge).toContainText('1');
  });
  
  test('should handle trade cancellation before execution', async ({ page }) => {
    await mockApiResponse(page, '/api/market/orders', {
      id: 'order-buy-9',
      type: 'buy',
      assetId: 'asset-1',
      quantity: 10,
      price: 10500,
      status: 'open'
    }, 'POST');
    
    // No match found, order stays open
    await mockApiResponse(page, '/api/market/orders/order-buy-9/match', {
      matched: false
    });
    
    await marketPage.createBuyOrder('asset-1', 10, 10500, 'solana');
    
    await expect(marketPage.buyOrderSuccessMessage).toBeVisible();
    
    // Mock order cancellation
    await mockApiResponse(page, '/api/market/orders/order-buy-9', {
      id: 'order-buy-9',
      status: 'cancelled',
      cancelledAt: new Date().toISOString()
    }, 'DELETE');
    
    await page.reload();
    await marketPage.cancelOrder('order-buy-9');
    
    // Verify cancellation
    const cancelMessage = page.locator('[data-testid="cancel-success"]');
    await expect(cancelMessage).toBeVisible();
    await expect(cancelMessage).toContainText('Order cancelled successfully');
  });
  
  test('should validate trade execution permissions', async ({ page }) => {
    // Mock user without proper permissions
    await mockApiResponse(page, '/api/auth/me', {
      id: 'user-executor-1',
      email: 'executor@example.com',
      kycStatus: 'pending', // Not approved
      accreditationStatus: 'not_verified'
    });
    
    await page.reload();
    
    await marketPage.createBuyOrderButton.click();
    
    // Verify permission error
    await expect(marketPage.errorMessage).toBeVisible();
    await expect(marketPage.errorMessage).toContainText('KYC verification required');
  });
});
