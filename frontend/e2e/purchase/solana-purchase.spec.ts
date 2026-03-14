import { test, expect } from '@playwright/test';
import { mockSolanaWallet } from '../helpers/wallet-mock';
import { mockKYCVerification, mockPaymentConfirmation } from '../helpers/api-mock';
import { testUsers, testAssets } from '../fixtures/test-data';

test.describe('Solana Purchase Flow', () => {
  test.beforeEach(async ({ page }) => {
    // Mock Solana wallet and KYC approval
    await mockSolanaWallet(page, testUsers.accreditedUser.solanaAddress);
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
          availableFractions: 50,
          totalFractions: testAssets.luxuryVilla.fractionCount,
        }),
      });
    });

    await page.goto('/assets/1');
  });

  test('should display purchase button on asset detail page', async ({ page }) => {
    await expect(page.locator('button:has-text("Invest"), button:has-text("Buy"), button:has-text("Purchase")')).toBeVisible();
  });

  test('should open purchase modal when clicking purchase button', async ({ page }) => {
    await page.click('button:has-text("Invest"), button:has-text("Buy"), button:has-text("Purchase")');
    
    // Modal should be visible
    await expect(page.locator('text=Purchase Fractions')).toBeVisible();
    await expect(page.locator('text=' + testAssets.luxuryVilla.name)).toBeVisible();
  });

  test('should allow selecting fraction quantity', async ({ page }) => {
    await page.click('button:has-text("Invest"), button:has-text("Buy"), button:has-text("Purchase")');
    
    // Change fraction count
    const fractionInput = page.locator('input[type="number"]');
    await fractionInput.fill('5');
    
    // Total should update
    const expectedTotal = 5 * testAssets.luxuryVilla.pricePerFraction;
    await expect(page.locator(`text=$${expectedTotal.toLocaleString()}`)).toBeVisible();
  });

  test('should enforce maximum fraction limit', async ({ page }) => {
    await page.click('button:has-text("Invest"), button:has-text("Buy"), button:has-text("Purchase")');
    
    const fractionInput = page.locator('input[type="number"]');
    await fractionInput.fill('100'); // More than available
    
    // Should be capped at available amount
    const value = await fractionInput.inputValue();
    expect(parseInt(value)).toBeLessThanOrEqual(50);
  });

  test('should proceed to chain selection', async ({ page }) => {
    await page.click('button:has-text("Invest"), button:has-text("Buy"), button:has-text("Purchase")');
    
    // Set fraction count
    await page.fill('input[type="number"]', '2');
    
    // Click continue
    await page.click('button:has-text("Continue to Payment")');
    
    // Chain selection should be visible
    await expect(page.locator('text=Select Payment Method')).toBeVisible();
    await expect(page.locator('text=Solana')).toBeVisible();
    await expect(page.locator('text=Bitcoin')).toBeVisible();
    await expect(page.locator('text=Ethereum')).toBeVisible();
  });

  test('should select Solana as payment chain', async ({ page }) => {
    await page.click('button:has-text("Invest"), button:has-text("Buy"), button:has-text("Purchase")');
    await page.fill('input[type="number"]', '2');
    await page.click('button:has-text("Continue to Payment")');
    
    // Mock payment address generation
    await page.route('**/api/payments/generate-address', async (route) => {
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify({
          paymentId: 'payment-123',
          address: 'DYw8jCTfwHNRJhhmFcbXvVDTqWMEVFBX6ZKUmG5CNSKK',
          chain: 'solana',
          amount: '2.5',
          expiresAt: new Date(Date.now() + 30 * 60 * 1000).toISOString(),
          priceSnapshot: {
            btcUsd: 45000,
            ethUsd: 3000,
            solUsd: 100,
          },
        }),
      });
    });
    
    // Select Solana
    await page.click('button:has-text("Solana")');
    
    // Payment screen should appear
    await expect(page.locator('text=Send exactly')).toBeVisible();
    await expect(page.locator('text=SOL, SOLANA')).toBeVisible();
  });

  test('should display payment address and QR code', async ({ page }) => {
    await page.click('button:has-text("Invest"), button:has-text("Buy"), button:has-text("Purchase")');
    await page.fill('input[type="number"]', '1');
    await page.click('button:has-text("Continue to Payment")');
    
    await page.route('**/api/payments/generate-address', async (route) => {
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify({
          paymentId: 'payment-123',
          address: 'DYw8jCTfwHNRJhhmFcbXvVDTqWMEVFBX6ZKUmG5CNSKK',
          chain: 'solana',
          amount: '500',
          expiresAt: new Date(Date.now() + 30 * 60 * 1000).toISOString(),
          priceSnapshot: {
            btcUsd: 45000,
            ethUsd: 3000,
            solUsd: 100,
          },
        }),
      });
    });
    
    await page.click('button:has-text("Solana")');
    
    // Payment address should be displayed
    await expect(page.locator('text=Payment Address')).toBeVisible();
    await expect(page.locator('code:has-text("DYw8jCTfwHNRJhhmFcbXvVDTqWMEVFBX6ZKUmG5CNSKK")')).toBeVisible();
    
    // QR code should be visible
    await expect(page.locator('img[alt="Payment QR Code"]')).toBeVisible();
  });

  test('should copy payment address to clipboard', async ({ page }) => {
    await page.click('button:has-text("Invest"), button:has-text("Buy"), button:has-text("Purchase")');
    await page.fill('input[type="number"]', '1');
    await page.click('button:has-text("Continue to Payment")');
    
    await page.route('**/api/payments/generate-address', async (route) => {
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify({
          paymentId: 'payment-123',
          address: 'DYw8jCTfwHNRJhhmFcbXvVDTqWMEVFBX6ZKUmG5CNSKK',
          chain: 'solana',
          amount: '500',
          expiresAt: new Date(Date.now() + 30 * 60 * 1000).toISOString(),
          priceSnapshot: {
            btcUsd: 45000,
            ethUsd: 3000,
            solUsd: 100,
          },
        }),
      });
    });
    
    await page.click('button:has-text("Solana")');
    
    // Mock clipboard API
    await page.evaluate(() => {
      (navigator.clipboard as any).writeText = async (text: string) => {
        (window as any).clipboardText = text;
      };
    });
    
    // Click copy button
    await page.click('button:has(svg path[d*="M8 16H6"])');
    
    // Verify clipboard content
    const clipboardText = await page.evaluate(() => (window as any).clipboardText);
    expect(clipboardText).toBe('DYw8jCTfwHNRJhhmFcbXvVDTqWMEVFBX6ZKUmG5CNSKK');
  });

  test('should display payment expiration timer', async ({ page }) => {
    await page.click('button:has-text("Invest"), button:has-text("Buy"), button:has-text("Purchase")');
    await page.fill('input[type="number"]', '1');
    await page.click('button:has-text("Continue to Payment")');
    
    await page.route('**/api/payments/generate-address', async (route) => {
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify({
          paymentId: 'payment-123',
          address: 'DYw8jCTfwHNRJhhmFcbXvVDTqWMEVFBX6ZKUmG5CNSKK',
          chain: 'solana',
          amount: '500',
          expiresAt: new Date(Date.now() + 30 * 60 * 1000).toISOString(),
          priceSnapshot: {
            btcUsd: 45000,
            ethUsd: 3000,
            solUsd: 100,
          },
        }),
      });
    });
    
    await page.click('button:has-text("Solana")');
    
    // Timer should be visible
    await expect(page.locator('text=Payment expires in')).toBeVisible();
    await expect(page.locator('text=29m, 30m')).toBeVisible();
  });

  test('should detect payment and show confirming state', async ({ page }) => {
    await page.click('button:has-text("Invest"), button:has-text("Buy"), button:has-text("Purchase")');
    await page.fill('input[type="number"]', '1');
    await page.click('button:has-text("Continue to Payment")');
    
    await page.route('**/api/payments/generate-address', async (route) => {
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify({
          paymentId: 'payment-123',
          address: 'DYw8jCTfwHNRJhhmFcbXvVDTqWMEVFBX6ZKUmG5CNSKK',
          chain: 'solana',
          amount: '500',
          expiresAt: new Date(Date.now() + 30 * 60 * 1000).toISOString(),
          priceSnapshot: {
            btcUsd: 45000,
            ethUsd: 3000,
            solUsd: 100,
          },
        }),
      });
    });
    
    // Mock payment status as detected
    await page.route('**/api/payments/status/*', async (route) => {
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify({
          status: 'detected',
          confirmations: 1,
          requiredConfirmations: 6,
        }),
      });
    });
    
    await page.click('button:has-text("Solana")');
    
    // Should show confirming state
    await expect(page.locator('text=Payment Detected')).toBeVisible({ timeout: 10000 });
    await expect(page.locator('text=Waiting for blockchain confirmation')).toBeVisible();
  });

  test('should complete purchase and show success message', async ({ page }) => {
    await page.click('button:has-text("Invest"), button:has-text("Buy"), button:has-text("Purchase")');
    await page.fill('input[type="number"]', '2');
    await page.click('button:has-text("Continue to Payment")');
    
    await page.route('**/api/payments/generate-address', async (route) => {
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify({
          paymentId: 'payment-123',
          address: 'DYw8jCTfwHNRJhhmFcbXvVDTqWMEVFBX6ZKUmG5CNSKK',
          chain: 'solana',
          amount: '1000',
          expiresAt: new Date(Date.now() + 30 * 60 * 1000).toISOString(),
          priceSnapshot: {
            btcUsd: 45000,
            ethUsd: 3000,
            solUsd: 100,
          },
        }),
      });
    });
    
    // Mock payment status as completed
    await page.route('**/api/payments/status/*', async (route) => {
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify({
          status: 'completed',
          confirmations: 6,
          requiredConfirmations: 6,
          transactionHash: 'mock-tx-hash',
        }),
      });
    });
    
    await page.click('button:has-text("Solana")');
    
    // Should show success message
    await expect(page.locator('text=Purchase Complete')).toBeVisible({ timeout: 15000 });
    await expect(page.locator('text=ownership tokens have been transferred')).toBeVisible();
    await expect(page.locator('text=Fractions Purchased: 2')).toBeVisible();
  });

  test('should handle payment generation errors', async ({ page }) => {
    await page.click('button:has-text("Invest"), button:has-text("Buy"), button:has-text("Purchase")');
    await page.fill('input[type="number"]', '1');
    await page.click('button:has-text("Continue to Payment")');
    
    // Mock payment address generation failure
    await page.route('**/api/payments/generate-address', async (route) => {
      await route.fulfill({
        status: 500,
        contentType: 'application/json',
        body: JSON.stringify({
          error: 'Failed to generate payment address',
        }),
      });
    });
    
    await page.click('button:has-text("Solana")');
    
    // Error should be displayed
    await expect(page.locator('text=Error')).toBeVisible();
    await expect(page.locator('text=Failed to generate payment address')).toBeVisible();
  });

  test('should allow going back to amount selection', async ({ page }) => {
    await page.click('button:has-text("Invest"), button:has-text("Buy"), button:has-text("Purchase")');
    await page.fill('input[type="number"]', '1');
    await page.click('button:has-text("Continue to Payment")');
    
    // Should be on chain selection
    await expect(page.locator('text=Select Payment Method')).toBeVisible();
    
    // Click back
    await page.click('button:has-text("Back")');
    
    // Should be back on amount selection
    await expect(page.locator('text=Number of Fractions')).toBeVisible();
    await expect(page.locator('input[type="number"]')).toHaveValue('1');
  });
});
