import { test, expect } from '@playwright/test';
import { MarketPage } from '../pages/market.page';
import { mockWalletConnection, mockWalletSignature } from '../helpers/wallet-mock';
import { mockApiResponse, mockApiError } from '../helpers/api-mock';

test.describe('Secondary Market - Sell Order Creation', () => {
  let marketPage: MarketPage;
  
  test.beforeEach(async ({ page }) => {
    marketPage = new MarketPage(page);
    
    // Mock wallet connection
    await mockWalletConnection(page, {
      publicKey: 'SellerPublicKey123',
      connected: true
    });
    
    // Mock user authentication
    await mockApiResponse(page, '/api/auth/me', {
      id: 'user-seller-1',
      email: 'seller@example.com',
      kycStatus: 'approved',
      accreditationStatus: 'verified'
    });
    
    // Mock user portfolio with owned assets
    await mockApiResponse(page, '/api/portfolio', {
      assets: [
        {
          id: 'asset-1',
          name: 'Luxury Villa in Miami',
          ownedFractions: 50,
          totalFractions: 1000,
          currentValue: 500000
        },
        {
          id: 'asset-2',
          name: 'Beachfront Condo',
          ownedFractions: 25,
          totalFractions: 500,
          currentValue: 250000
        }
      ]
    });
    
    await marketPage.goto();
  });
  
  test('should successfully create a sell order', async ({ page }) => {
    // Mock successful sell order creation
    await mockApiResponse(page, '/api/market/orders', {
      id: 'order-sell-1',
      type: 'sell',
      assetId: 'asset-1',
      quantity: 10,
      price: 10500,
      status: 'open',
      createdAt: new Date().toISOString()
    }, 'POST');
    
    // Mock order book update
    await mockApiResponse(page, '/api/market/orders?assetId=asset-1', {
      sellOrders: [
        {
          id: 'order-sell-1',
          quantity: 10,
          price: 10500,
          status: 'open'
        }
      ],
      buyOrders: []
    });
    
    await marketPage.createSellOrder('asset-1', 10, 10500, 30);
    
    // Verify success message
    await expect(marketPage.sellOrderSuccessMessage).toBeVisible();
    await expect(marketPage.sellOrderSuccessMessage).toContainText('Sell order created successfully');
    
    // Verify order appears in order book
    await marketPage.waitForOrderToAppear('order-sell-1');
    await expect(marketPage.orderRow('order-sell-1')).toBeVisible();
    await expect(marketPage.orderPrice('order-sell-1')).toContainText('10500');
    await expect(marketPage.orderQuantity('order-sell-1')).toContainText('10');
  });
  
  test('should validate sell quantity against owned fractions', async ({ page }) => {
    await marketPage.createSellOrderButton.click();
    await marketPage.sellAssetSelect.selectOption('asset-1');
    
    // Try to sell more than owned
    await marketPage.sellQuantityInput.fill('100'); // User only owns 50
    await marketPage.sellPriceInput.fill('10000');
    await marketPage.submitSellOrderButton.click();
    
    // Verify error message
    await expect(marketPage.errorMessage).toBeVisible();
    await expect(marketPage.errorMessage).toContainText('Cannot sell more fractions than you own');
  });
  
  test('should validate minimum price requirements', async ({ page }) => {
    await marketPage.createSellOrderButton.click();
    await marketPage.sellAssetSelect.selectOption('asset-1');
    await marketPage.sellQuantityInput.fill('10');
    
    // Try to set price below minimum
    await marketPage.sellPriceInput.fill('0');
    await marketPage.submitSellOrderButton.click();
    
    // Verify error message
    await expect(marketPage.invalidPriceError).toBeVisible();
    await expect(marketPage.invalidPriceError).toContainText('Price must be greater than 0');
  });
  
  test('should handle sell order creation with expiration date', async ({ page }) => {
    await mockApiResponse(page, '/api/market/orders', {
      id: 'order-sell-2',
      type: 'sell',
      assetId: 'asset-2',
      quantity: 5,
      price: 10000,
      status: 'open',
      expiresAt: new Date(Date.now() + 7 * 24 * 60 * 60 * 1000).toISOString(),
      createdAt: new Date().toISOString()
    }, 'POST');
    
    await marketPage.createSellOrder('asset-2', 5, 10000, 7);
    
    await expect(marketPage.sellOrderSuccessMessage).toBeVisible();
    await marketPage.waitForOrderToAppear('order-sell-2');
  });
  
  test('should display sell order in user active orders', async ({ page }) => {
    await mockApiResponse(page, '/api/market/orders', {
      id: 'order-sell-3',
      type: 'sell',
      assetId: 'asset-1',
      quantity: 15,
      price: 11000,
      status: 'open',
      createdAt: new Date().toISOString()
    }, 'POST');
    
    // Mock user's active orders
    await mockApiResponse(page, '/api/market/orders/my-orders', {
      orders: [
        {
          id: 'order-sell-3',
          type: 'sell',
          assetId: 'asset-1',
          assetName: 'Luxury Villa in Miami',
          quantity: 15,
          price: 11000,
          status: 'open'
        }
      ]
    });
    
    await marketPage.createSellOrder('asset-1', 15, 11000, 30);
    
    await expect(marketPage.sellOrderSuccessMessage).toBeVisible();
    
    // Navigate to my orders section
    await page.reload();
    await expect(marketPage.activeOrderRow('order-sell-3')).toBeVisible();
  });
  
  test('should handle API errors during sell order creation', async ({ page }) => {
    await mockApiError(page, '/api/market/orders', 500, 'Internal server error', 'POST');
    
    await marketPage.createSellOrder('asset-1', 10, 10500, 30);
    
    // Verify error message
    await expect(marketPage.errorMessage).toBeVisible();
    await expect(marketPage.errorMessage).toContainText('Failed to create sell order');
  });
  
  test('should prevent selling locked fractions', async ({ page }) => {
    // Mock portfolio with locked fractions
    await mockApiResponse(page, '/api/portfolio', {
      assets: [
        {
          id: 'asset-1',
          name: 'Luxury Villa in Miami',
          ownedFractions: 50,
          lockedFractions: 20, // 20 fractions locked in pending orders
          availableFractions: 30,
          totalFractions: 1000
        }
      ]
    });
    
    await page.reload();
    await marketPage.createSellOrderButton.click();
    await marketPage.sellAssetSelect.selectOption('asset-1');
    
    // Try to sell more than available
    await marketPage.sellQuantityInput.fill('40'); // Only 30 available
    await marketPage.sellPriceInput.fill('10000');
    await marketPage.submitSellOrderButton.click();
    
    await expect(marketPage.errorMessage).toBeVisible();
    await expect(marketPage.errorMessage).toContainText('Only 30 fractions available for sale');
  });
  
  test('should update available balance after sell order creation', async ({ page }) => {
    await mockApiResponse(page, '/api/market/orders', {
      id: 'order-sell-4',
      type: 'sell',
      assetId: 'asset-1',
      quantity: 20,
      price: 10500,
      status: 'open',
      createdAt: new Date().toISOString()
    }, 'POST');
    
    // Mock updated portfolio
    await mockApiResponse(page, '/api/portfolio', {
      assets: [
        {
          id: 'asset-1',
          name: 'Luxury Villa in Miami',
          ownedFractions: 50,
          lockedFractions: 20,
          availableFractions: 30,
          totalFractions: 1000
        }
      ]
    });
    
    await marketPage.createSellOrder('asset-1', 20, 10500, 30);
    
    await expect(marketPage.sellOrderSuccessMessage).toBeVisible();
    
    // Verify balance update (implementation-specific)
    await page.reload();
    const availableBalance = page.locator('[data-testid="available-balance-asset-1"]');
    await expect(availableBalance).toContainText('30');
  });
  
  test('should require wallet signature for sell order', async ({ page }) => {
    await mockWalletSignature(page, 'signature-sell-order-1');
    
    await mockApiResponse(page, '/api/market/orders', {
      id: 'order-sell-5',
      type: 'sell',
      assetId: 'asset-1',
      quantity: 10,
      price: 10500,
      status: 'open',
      createdAt: new Date().toISOString()
    }, 'POST');
    
    await marketPage.createSellOrder('asset-1', 10, 10500, 30);
    
    // Verify wallet signature was requested
    const signatureRequest = page.locator('[data-testid="wallet-signature-request"]');
    await expect(signatureRequest).toHaveBeenCalled;
    
    await expect(marketPage.sellOrderSuccessMessage).toBeVisible();
  });
  
  test('should handle multiple assets in sell order form', async ({ page }) => {
    await marketPage.createSellOrderButton.click();
    
    // Verify both assets appear in dropdown
    const assetOptions = await marketPage.sellAssetSelect.locator('option').allTextContents();
    expect(assetOptions).toContain('Luxury Villa in Miami');
    expect(assetOptions).toContain('Beachfront Condo');
  });
});
