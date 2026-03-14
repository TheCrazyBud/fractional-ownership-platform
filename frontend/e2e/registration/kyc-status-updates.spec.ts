import { test, expect } from '@playwright/test';
import { mockSolanaWallet } from '../helpers/wallet-mock';
import { mockKYCVerification } from '../helpers/api-mock';
import { testUsers } from '../fixtures/test-data';

test.describe('KYC Status Updates', () => {
  test.beforeEach(async ({ page }) => {
    // Mock Solana wallet
    await mockSolanaWallet(page, testUsers.newUser.solanaAddress);
    await page.goto('/');
  });

  test('should display pending KYC status badge', async ({ page }) => {
    // Mock pending KYC status
    await mockKYCVerification(page, 'pending');
    
    // Navigate to profile or dashboard
    await page.goto('/profile');
    
    // Pending badge should be visible
    await expect(page.locator('text=Pending, Under Review')).toBeVisible();
    await expect(page.locator('[data-testid="kyc-status-badge"]')).toHaveClass(/pending|yellow|warning/);
  });

  test('should display approved KYC status badge', async ({ page }) => {
    // Mock approved KYC status
    await mockKYCVerification(page, 'approved');
    
    await page.goto('/profile');
    
    // Approved badge should be visible
    await expect(page.locator('text=Verified, Approved')).toBeVisible();
    await expect(page.locator('[data-testid="kyc-status-badge"]')).toHaveClass(/approved|green|success/);
  });

  test('should display rejected KYC status badge', async ({ page }) => {
    // Mock rejected KYC status
    await mockKYCVerification(page, 'rejected');
    
    await page.goto('/profile');
    
    // Rejected badge should be visible
    await expect(page.locator('text=Rejected, Failed')).toBeVisible();
    await expect(page.locator('[data-testid="kyc-status-badge"]')).toHaveClass(/rejected|red|error/);
  });

  test('should allow resubmitting KYC after rejection', async ({ page }) => {
    // Mock rejected KYC status
    await mockKYCVerification(page, 'rejected');
    
    await page.goto('/profile');
    
    // Should show resubmit button
    await expect(page.locator('button:has-text("Resubmit"), button:has-text("Try Again")')).toBeVisible();
    
    // Click resubmit
    await page.click('button:has-text("Resubmit"), button:has-text("Try Again")');
    
    // KYC modal should open
    await expect(page.locator('text=Identity Verification')).toBeVisible();
  });

  test('should show KYC required message for restricted features', async ({ page }) => {
    // Mock no KYC status
    await page.route('**/api/kyc/status', async (route) => {
      await route.fulfill({
        status: 404,
        contentType: 'application/json',
        body: JSON.stringify({
          error: 'KYC not started',
        }),
      });
    });
    
    // Try to access investment feature
    await page.goto('/assets/1');
    await page.click('button:has-text("Invest"), button:has-text("Buy")');
    
    // Should show KYC required message
    await expect(page.locator('text=KYC verification required, Complete identity verification')).toBeVisible();
    
    // Should have button to start KYC
    await expect(page.locator('button:has-text("Verify Identity"), button:has-text("Start KYC")')).toBeVisible();
  });

  test('should poll for KYC status updates', async ({ page }) => {
    let statusCallCount = 0;
    
    // Mock KYC status that changes from pending to approved
    await page.route('**/api/kyc/status', async (route) => {
      statusCallCount++;
      
      const status = statusCallCount < 3 ? 'pending' : 'approved';
      
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify({
          status,
          verified_at: status === 'approved' ? new Date().toISOString() : null,
        }),
      });
    });
    
    await page.goto('/profile');
    
    // Initially should show pending
    await expect(page.locator('text=Pending')).toBeVisible();
    
    // Wait for status to update to approved
    await expect(page.locator('text=Verified, Approved')).toBeVisible({ timeout: 15000 });
    
    // Should have made multiple status check calls
    expect(statusCallCount).toBeGreaterThan(1);
  });

  test('should display KYC expiration warning', async ({ page }) => {
    // Mock KYC status with expiration warning
    const expirationDate = new Date();
    expirationDate.setDate(expirationDate.getDate() + 15); // Expires in 15 days
    
    await page.route('**/api/kyc/status', async (route) => {
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify({
          status: 'approved',
          verified_at: new Date(Date.now() - 350 * 24 * 60 * 60 * 1000).toISOString(), // 350 days ago
          expires_at: expirationDate.toISOString(),
        }),
      });
    });
    
    await page.goto('/profile');
    
    // Should show expiration warning
    await expect(page.locator('text=expires, expiring soon, renew')).toBeVisible();
    await expect(page.locator('button:has-text("Renew"), button:has-text("Update")')).toBeVisible();
  });

  test('should block investment when KYC is expired', async ({ page }) => {
    // Mock expired KYC status
    await page.route('**/api/kyc/status', async (route) => {
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify({
          status: 'expired',
          verified_at: new Date(Date.now() - 400 * 24 * 60 * 60 * 1000).toISOString(),
          expires_at: new Date(Date.now() - 35 * 24 * 60 * 60 * 1000).toISOString(),
        }),
      });
    });
    
    // Try to invest
    await page.goto('/assets/1');
    await page.click('button:has-text("Invest"), button:has-text("Buy")');
    
    // Should show expired KYC message
    await expect(page.locator('text=KYC expired, verification has expired, renew')).toBeVisible();
    await expect(page.locator('button:has-text("Renew Verification")')).toBeVisible();
  });

  test('should show document upload progress', async ({ page }) => {
    // Mock KYC token
    await page.route('**/api/kyc/token', async (route) => {
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify({
          access_token: 'mock-token',
          applicant_id: 'mock-applicant',
        }),
      });
    });
    
    await page.goto('/profile');
    await page.click('button:has-text("Start KYC"), button:has-text("Verify Identity")');
    
    // KYC modal should open
    await expect(page.locator('text=Identity Verification')).toBeVisible();
    
    // Should show document upload instructions
    await expect(page.locator('text=Upload, document, ID, passport')).toBeVisible();
  });
});
