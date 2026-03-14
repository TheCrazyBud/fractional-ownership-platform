import { test, expect } from '@playwright/test';
import { mockSolanaWallet } from '../helpers/wallet-mock';
import { mockKYCVerification } from '../helpers/api-mock';
import { testUsers } from '../fixtures/test-data';

test.describe('KYC Verification Flow', () => {
  test.beforeEach(async ({ page }) => {
    // Mock Solana wallet
    await mockSolanaWallet(page, testUsers.newUser.solanaAddress);
    
    // Mock successful registration
    await page.route('**/api/users/register', async (route) => {
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify({
          user_id: 'test-user-123',
          email: testUsers.newUser.email,
          wallet_address: testUsers.newUser.solanaAddress,
        }),
      });
    });

    // Navigate and complete registration
    await page.goto('/');
    await page.click('button:has-text("Register")');
    await page.fill('input[type="email"]', testUsers.newUser.email);
    await page.click('button:has-text("Create Account")');
  });

  test('should display KYC modal after successful registration', async ({ page }) => {
    // KYC modal should appear
    await expect(page.locator('text=Identity Verification')).toBeVisible({ timeout: 10000 });
    await expect(page.locator('text=KYC')).toBeVisible();
  });

  test('should display KYC requirements and instructions', async ({ page }) => {
    await expect(page.locator('text=Identity Verification')).toBeVisible({ timeout: 10000 });
    
    // Should show what documents are needed
    await expect(page.locator('text=government-issued ID, passport, driver')).toBeVisible();
  });

  test('should initialize Sumsub SDK widget', async ({ page }) => {
    // Mock Sumsub SDK initialization
    await page.route('**/api/kyc/token', async (route) => {
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify({
          access_token: 'mock-access-token',
          applicant_id: 'mock-applicant-id',
        }),
      });
    });

    await expect(page.locator('text=Identity Verification')).toBeVisible({ timeout: 10000 });
    
    // Should show loading state initially
    await expect(page.locator('text=Loading verification widget')).toBeVisible();
    
    // SDK container should be present
    await expect(page.locator('#sumsub-websdk-container')).toBeVisible();
  });

  test('should handle KYC token generation errors', async ({ page }) => {
    // Mock failed token generation
    await page.route('**/api/kyc/token', async (route) => {
      await route.fulfill({
        status: 500,
        contentType: 'application/json',
        body: JSON.stringify({
          error: 'Failed to generate KYC token',
        }),
      });
    });

    await expect(page.locator('text=Identity Verification')).toBeVisible({ timeout: 10000 });
    
    // Error should be displayed
    await expect(page.locator('text=Verification Error')).toBeVisible();
    await expect(page.locator('text=Failed to generate KYC token')).toBeVisible();
  });

  test('should allow skipping KYC for later', async ({ page }) => {
    await expect(page.locator('text=Identity Verification')).toBeVisible({ timeout: 10000 });
    
    // Look for skip button
    const skipButton = page.locator('button:has-text("Skip"), button:has-text("Later")');
    if (await skipButton.isVisible()) {
      await skipButton.click();
      
      // Should close modal and return to main page
      await expect(page.locator('text=Identity Verification')).not.toBeVisible();
    }
  });

  test('should close KYC modal when clicking close button', async ({ page }) => {
    await expect(page.locator('text=Identity Verification')).toBeVisible({ timeout: 10000 });
    
    // Click close button
    await page.click('button[aria-label="Close"], button:has(svg path[d*="M6 18L18 6"])');
    
    // Modal should be closed
    await expect(page.locator('text=Identity Verification')).not.toBeVisible();
  });

  test('should display success message after KYC completion', async ({ page }) => {
    // Mock KYC completion
    await page.route('**/api/kyc/status', async (route) => {
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify({
          status: 'approved',
          verified_at: new Date().toISOString(),
        }),
      });
    });

    await expect(page.locator('text=Identity Verification')).toBeVisible({ timeout: 10000 });
    
    // Simulate KYC completion (this would normally happen via Sumsub SDK)
    await page.evaluate(() => {
      // Trigger completion event
      window.dispatchEvent(new CustomEvent('kyc-complete'));
    });
    
    // Success message should appear
    await expect(page.locator('text=Welcome to Co-Ownership Marketplace')).toBeVisible({ timeout: 10000 });
    await expect(page.locator('text=verified')).toBeVisible();
  });

  test('should handle KYC rejection gracefully', async ({ page }) => {
    // Mock KYC rejection
    await page.route('**/api/kyc/status', async (route) => {
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify({
          status: 'rejected',
          rejection_reason: 'Document quality insufficient',
        }),
      });
    });

    await expect(page.locator('text=Identity Verification')).toBeVisible({ timeout: 10000 });
    
    // Error message should be displayed
    await expect(page.locator('text=Verification Error, rejected')).toBeVisible();
  });

  test('should show pending status during review', async ({ page }) => {
    // Mock pending KYC status
    await page.route('**/api/kyc/status', async (route) => {
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify({
          status: 'pending',
          submitted_at: new Date().toISOString(),
        }),
      });
    });

    await expect(page.locator('text=Identity Verification')).toBeVisible({ timeout: 10000 });
    
    // Pending status should be indicated
    await expect(page.locator('text=pending, review, processing')).toBeVisible();
  });
});

test.describe('Complete Registration and KYC Flow', () => {
  test('should complete full registration and KYC flow end-to-end', async ({ page }) => {
    // Mock wallet
    await mockSolanaWallet(page, testUsers.newUser.solanaAddress);
    
    // Mock registration API
    await page.route('**/api/users/register', async (route) => {
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify({
          user_id: 'test-user-123',
          email: testUsers.newUser.email,
          wallet_address: testUsers.newUser.solanaAddress,
        }),
      });
    });

    // Mock KYC token generation
    await page.route('**/api/kyc/token', async (route) => {
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify({
          access_token: 'mock-access-token',
          applicant_id: 'mock-applicant-id',
        }),
      });
    });

    // Mock KYC status as approved
    await page.route('**/api/kyc/status', async (route) => {
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify({
          status: 'approved',
          verified_at: new Date().toISOString(),
        }),
      });
    });

    // Navigate to home
    await page.goto('/');
    
    // Step 1: Open registration
    await page.click('button:has-text("Register")');
    await expect(page.locator('text=Create Your Account')).toBeVisible();
    
    // Step 2: Fill registration form
    await page.fill('input[type="email"]', testUsers.newUser.email);
    await page.click('button:has-text("Create Account")');
    
    // Step 3: KYC modal should appear
    await expect(page.locator('text=Identity Verification')).toBeVisible({ timeout: 10000 });
    
    // Step 4: Simulate KYC completion
    await page.evaluate(() => {
      window.dispatchEvent(new CustomEvent('kyc-complete'));
    });
    
    // Step 5: Success message
    await expect(page.locator('text=Welcome to Co-Ownership Marketplace')).toBeVisible({ timeout: 10000 });
    
    // Step 6: Close and verify user is registered
    await page.click('button:has-text("Get Started")');
    
    // Should be back on main page with user logged in
    await expect(page.locator('text=Connected')).toBeVisible();
  });
});
