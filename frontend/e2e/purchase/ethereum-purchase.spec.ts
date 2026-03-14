import { test, expect } from '@playwright/test';
import { mockEthereumWallet } from '../helpers/wallet-mock';
import { mockKYCVerification } from '../helpers/api-mock';
import { testUsers, testAssets } from '../fixtures/test-data';

test.describe('Ethereum Purchase Flow', () => {
  test.beforeEach(async ({ page }) => {
    // Mock Ethereum wallet and KYC approval
    await mockEthereumWallet(page, testUsers.accreditedUser.walletAddress);
    await mockKYCVerification(page, 'approved');
    
    // Mock asset details
    await page.route('**/api/assets/*', async (route) => {
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify({
          id: '1',
          title: testAssets.commercialProperty.name,
          description: testAssets.commercialProperty.description,
          pricePerFraction: testAssets.commercialProperty.pricePerFraction,
          availableFractions: 100,
          totalFractions: testAssets.commercialProperty.fractionCount,
        }),
      });
    });

    await page.goto('/assets/1');
  });

  test('should select Ethereum as payment chain', async ({ page }) => {
    await page.click('button:has-text("Invest"), button:has-text("Buy"), button:has-text("Purchase")');
    await page.fill('input[type="number"]', '3');
    await page.click('button:has-text("Continue to Payment")');
    
    // Mock payment address generation for Ethereum
    await page.route('**/api/payments/generate-address', async (route) => {
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify({
          paymentId: 'payment-eth-456',
          address: '0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb',
          chain: 'ethereum',
          amount: '0.05',
          expiresAt: new Date(Date.now() + 30 * 60 * 1000).toISOString(),
          priceSnapshot: {
            btcUsd: 45000,
            ethUsd: 3000,
            solUsd: 100,
          },
        }),
      });
    });
    
    // Select Ethereum
    await page.click('button:has-text("Ethereum")');
    
    // Payment screen should appear with ETH details
    await expect(page.locator('text=Send exactly')).toBeVisible();
    await expect(page.locator('text=ETH, ETHEREUM')).toBeVisible();
    await expect(page.locator('code:has-text("0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb")')).toBeVisible();
  });

  test('should display correct ETH amount based on price', async ({ page }) => {
    await page.click('button:has-text("Invest"), button:has-text("Buy"), button:has-text("Purchase")');
    await page.fill('input[type="number"]', '1');
    await page.click('button:has-text("Continue to Payment")');
    
    await page.route('**/api/payments/generate-address', async (route) => {
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify({
          paymentId: 'payment-eth-789',
          address: '0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb',
          chain: 'ethereum',
          amount: '16.666666', // $50,000 / $3,000 per ETH
          expiresAt: new Date(Date.now() + 30 * 60 * 1000).toISOString(),
          priceSnapshot: {
            btcUsd: 45000,
            ethUsd: 3000,
            solUsd: 100,
          },
        }),
      });
    });
    
    await page.click('button:has-text("Ethereum")');
    
    // Should display ETH amount
    await expect(page.locator('text=16.666666 ETH, 16.666666 ETHEREUM')).toBeVisible();
  });

  test('should monitor Ethereum payment confirmations', async ({ page }) => {
    await page.click('button:has-text("Invest"), button:has-text("Buy"), button:has-text("Purchase")');
    await page.fill('input[type="number"]', '1');
    await page.click('button:has-text("Continue to Payment")');
    
    await page.route('**/api/payments/generate-address', async (route) => {
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify({
          paymentId: 'payment-eth-101',
          address: '0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb',
          chain: 'ethereum',
          amount: '16.666666',
          expiresAt: new Date(Date.now() + 30 * 60 * 1000).toISOString(),
          priceSnapshot: {
            btcUsd: 45000,
            ethUsd: 3000,
            solUsd: 100,
          },
        }),
      });
    });
    
    let statusCallCount = 0;
    await page.route('**/api/payments/status/*', async (route) => {
      statusCallCount++;
      
      // Simulate progression: pending -> detected -> completed
      let status = 'pending';
      if (statusCallCount > 2) status = 'detected';
      if (statusCallCount > 4) status = 'completed';
      
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify({
          status,
          confirmations: Math.min(statusCallCount, 12),
          requiredConfirmations: 12,
        }),
      });
    });
    
    await page.click('button:has-text("Ethereum")');
    
    // Should eventually show success
    await expect(page.locator('text=Purchase Complete')).toBeVisible({ timeout: 30000 });
  });

  test('should handle Ethereum network congestion', async ({ page }) => {
    await page.click('button:has-text("Invest"), button:has-text("Buy"), button:has-text("Purchase")');
    await page.fill('input[type="number"]', '1');
    await page.click('button:has-text("Continue to Payment")');
    
    await page.route('**/api/payments/generate-address', async (route) => {
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify({
          paymentId: 'payment-eth-202',
          address: '0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb',
          chain: 'ethereum',
          amount: '16.666666',
          expiresAt: new Date(Date.now() + 30 * 60 * 1000).toISOString(),
          priceSnapshot: {
            btcUsd: 45000,
            ethUsd: 3000,
            solUsd: 100,
          },
        }),
      });
    });
    
    // Mock slow confirmation
    await page.route('**/api/payments/status/*', async (route) => {
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify({
          status: 'confirming',
          confirmations: 3,
          requiredConfirmations: 12,
          estimatedTimeRemaining: 600, // 10 minutes
        }),
      });
    });
    
    await page.click('button:has-text("Ethereum")');
    
    // Should show confirming state
    await expect(page.locator('text=Waiting for blockchain confirmation')).toBeVisible({ timeout: 10000 });
  });
});
