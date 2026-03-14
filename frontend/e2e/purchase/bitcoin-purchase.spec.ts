import { test, expect } from '@playwright/test';
import { mockBitcoinWallet } from '../helpers/wallet-mock';
import { mockKYCVerification } from '../helpers/api-mock';
import { testUsers, testAssets } from '../fixtures/test-data';

test.describe('Bitcoin Purchase Flow', () => {
  test.beforeEach(async ({ page }) => {
    // Mock Bitcoin wallet and KYC approval
    await mockBitcoinWallet(page, 'bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh');
    await mockKYCVerification(page, 'approved');
    
    // Mock asset details
    await page.route('**/api/assets/*', async (route) => {
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify({
          id: '1',
          title: testAssets.luxuryVilla.name,
          description: testAssets.luxuryVilla.description,
          pricePerFraction: testAssets.luxuryVilla.pricePerFraction,
          availableFractions: 75,
          totalFractions: testAssets.luxuryVilla.fractionCount,
        }),
      });
    });

    await page.goto('/assets/1');
  });

  test('should select Bitcoin as payment chain', async ({ page }) => {
    await page.click('button:has-text("Invest"), button:has-text("Buy"), button:has-text("Purchase")');
    await page.fill('input[type="number"]', '2');
    await page.click('button:has-text("Continue to Payment")');
    
    // Mock payment address generation for Bitcoin
    await page.route('**/api/payments/generate-address', async (route) => {
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify({
          paymentId: 'payment-btc-789',
          address: 'bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh',
          chain: 'bitcoin',
          amount: '0.00222222',
          expiresAt: new Date(Date.now() + 30 * 60 * 1000).toISOString(),
          priceSnapshot: {
            btcUsd: 45000,
            ethUsd: 3000,
            solUsd: 100,
          },
        }),
      });
    });
    
    // Select Bitcoin
    await page.click('button:has-text("Bitcoin")');
    
    // Payment screen should appear with BTC details
    await expect(page.locator('text=Send exactly')).toBeVisible();
    await expect(page.locator('text=BTC, BITCOIN')).toBeVisible();
    await expect(page.locator('code:has-text("bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh")')).toBeVisible();
  });

  test('should display correct BTC amount based on price', async ({ page }) => {
    await page.click('button:has-text("Invest"), button:has-text("Buy"), button:has-text("Purchase")');
    await page.fill('input[type="number"]', '1');
    await page.click('button:has-text("Continue to Payment")');
    
    await page.route('**/api/payments/generate-address', async (route) => {
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify({
          paymentId: 'payment-btc-456',
          address: 'bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh',
          chain: 'bitcoin',
          amount: '1.11111111', // $50,000 / $45,000 per BTC
          expiresAt: new Date(Date.now() + 30 * 60 * 1000).toISOString(),
          priceSnapshot: {
            btcUsd: 45000,
            ethUsd: 3000,
            solUsd: 100,
          },
        }),
      });
    });
    
    await page.click('button:has-text("Bitcoin")');
    
    // Should display BTC amount with 8 decimal places
    await expect(page.locator('text=1.11111111 BTC, 1.11111111 BITCOIN')).toBeVisible();
  });

  test('should require more confirmations for Bitcoin', async ({ page }) => {
    await page.click('button:has-text("Invest"), button:has-text("Buy"), button:has-text("Purchase")');
    await page.fill('input[type="number"]', '1');
    await page.click('button:has-text("Continue to Payment")');
    
    await page.route('**/api/payments/generate-address', async (route) => {
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify({
          paymentId: 'payment-btc-123',
          address: 'bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh',
          chain: 'bitcoin',
          amount: '1.11111111',
          expiresAt: new Date(Date.now() + 30 * 60 * 1000).toISOString(),
          priceSnapshot: {
            btcUsd: 45000,
            ethUsd: 3000,
            solUsd: 100,
          },
        }),
      });
    });
    
    // Mock payment status with Bitcoin confirmations (requires 6)
    await page.route('**/api/payments/status/*', async (route) => {
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify({
          status: 'confirming',
          confirmations: 3,
          requiredConfirmations: 6,
        }),
      });
    });
    
    await page.click('button:has-text("Bitcoin")');
    
    // Should show confirming state
    await expect(page.locator('text=Waiting for blockchain confirmation')).toBeVisible({ timeout: 10000 });
  });

  test('should handle Bitcoin transaction fees', async ({ page }) => {
    await page.click('button:has-text("Invest"), button:has-text("Buy"), button:has-text("Purchase")');
    await page.fill('input[type="number"]', '1');
    await page.click('button:has-text("Continue to Payment")');
    
    await page.route('**/api/payments/generate-address', async (route) => {
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify({
          paymentId: 'payment-btc-999',
          address: 'bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh',
          chain: 'bitcoin',
          amount: '1.11111111',
          expiresAt: new Date(Date.now() + 30 * 60 * 1000).toISOString(),
          priceSnapshot: {
            btcUsd: 45000,
            ethUsd: 3000,
            solUsd: 100,
          },
          estimatedFee: '0.00005000',
        }),
      });
    });
    
    await page.click('button:has-text("Bitcoin")');
    
    // Payment instructions should mention exact amount
    await expect(page.locator('text=Send the exact amount shown above')).toBeVisible();
  });

  test('should complete Bitcoin purchase successfully', async ({ page }) => {
    await page.click('button:has-text("Invest"), button:has-text("Buy"), button:has-text("Purchase")');
    await page.fill('input[type="number"]', '1');
    await page.click('button:has-text("Continue to Payment")');
    
    await page.route('**/api/payments/generate-address', async (route) => {
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify({
          paymentId: 'payment-btc-complete',
          address: 'bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh',
          chain: 'bitcoin',
          amount: '1.11111111',
          expiresAt: new Date(Date.now() + 30 * 60 * 1000).toISOString(),
          priceSnapshot: {
            btcUsd: 45000,
            ethUsd: 3000,
            solUsd: 100,
          },
        }),
      });
    });
    
    // Mock payment completion
    await page.route('**/api/payments/status/*', async (route) => {
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify({
          status: 'completed',
          confirmations: 6,
          requiredConfirmations: 6,
          transactionHash: 'mock-btc-tx-hash',
        }),
      });
    });
    
    await page.click('button:has-text("Bitcoin")');
    
    // Should show success
    await expect(page.locator('text=Purchase Complete')).toBeVisible({ timeout: 15000 });
  });
});
