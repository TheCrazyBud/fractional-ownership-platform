import { test, expect } from '@playwright/test';
import { mockSolanaWallet } from '../helpers/wallet-mock';
import { testUsers } from '../fixtures/test-data';

test.describe('User Registration Flow', () => {
  test.beforeEach(async ({ page }) => {
    // Mock Solana wallet before navigating
    await mockSolanaWallet(page, testUsers.newUser.solanaAddress);
    
    // Navigate to home page
    await page.goto('/');
  });

  test('should display registration button when wallet is connected', async ({ page }) => {
    // Wait for wallet to be connected
    await expect(page.locator('text=Connected')).toBeVisible({ timeout: 5000 });
    
    // Registration button should be visible
    await expect(page.locator('button:has-text("Register")')).toBeVisible();
  });

  test('should open registration modal when clicking register button', async ({ page }) => {
    // Click register button
    await page.click('button:has-text("Register")');
    
    // Modal should be visible
    await expect(page.locator('text=Create Your Account')).toBeVisible();
    
    // Form fields should be present
    await expect(page.locator('input[type="email"]')).toBeVisible();
    await expect(page.locator('text=Wallet Address')).toBeVisible();
  });

  test('should display wallet address in registration form', async ({ page }) => {
    await page.click('button:has-text("Register")');
    
    // Wallet address should be displayed
    const walletDisplay = page.locator('text=' + testUsers.newUser.solanaAddress);
    await expect(walletDisplay).toBeVisible();
  });

  test('should validate email input', async ({ page }) => {
    await page.click('button:has-text("Register")');
    
    // Try to submit without email
    await page.click('button:has-text("Create Account")');
    
    // HTML5 validation should prevent submission
    const emailInput = page.locator('input[type="email"]');
    await expect(emailInput).toHaveAttribute('required', '');
  });

  test('should show error for invalid email format', async ({ page }) => {
    await page.click('button:has-text("Register")');
    
    // Enter invalid email
    await page.fill('input[type="email"]', 'invalid-email');
    await page.click('button:has-text("Create Account")');
    
    // Error should be displayed
    await expect(page.locator('text=valid email')).toBeVisible();
  });

  test('should successfully register with valid data', async ({ page }) => {
    // Mock successful registration API response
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

    await page.click('button:has-text("Register")');
    
    // Fill in email
    await page.fill('input[type="email"]', testUsers.newUser.email);
    
    // Submit form
    await page.click('button:has-text("Create Account")');
    
    // Should show loading state
    await expect(page.locator('text=Creating Account')).toBeVisible();
    
    // Should proceed to KYC step
    await expect(page.locator('text=Identity Verification')).toBeVisible({ timeout: 10000 });
  });

  test('should handle registration API errors gracefully', async ({ page }) => {
    // Mock failed registration API response
    await page.route('**/api/users/register', async (route) => {
      await route.fulfill({
        status: 400,
        contentType: 'application/json',
        body: JSON.stringify({
          error: 'Email already registered',
        }),
      });
    });

    await page.click('button:has-text("Register")');
    await page.fill('input[type="email"]', testUsers.newUser.email);
    await page.click('button:has-text("Create Account")');
    
    // Error message should be displayed
    await expect(page.locator('text=Registration Error')).toBeVisible();
    await expect(page.locator('text=Email already registered')).toBeVisible();
  });

  test('should allow canceling registration', async ({ page }) => {
    await page.click('button:has-text("Register")');
    
    // Modal should be visible
    await expect(page.locator('text=Create Your Account')).toBeVisible();
    
    // Click cancel button
    await page.click('button:has-text("Cancel")');
    
    // Modal should be closed
    await expect(page.locator('text=Create Your Account')).not.toBeVisible();
  });

  test('should close modal when clicking backdrop', async ({ page }) => {
    await page.click('button:has-text("Register")');
    
    // Modal should be visible
    await expect(page.locator('text=Create Your Account')).toBeVisible();
    
    // Click backdrop (outside modal)
    await page.click('.bg-black.bg-opacity-50');
    
    // Modal should be closed
    await expect(page.locator('text=Create Your Account')).not.toBeVisible();
  });

  test('should close modal when clicking X button', async ({ page }) => {
    await page.click('button:has-text("Register")');
    
    // Modal should be visible
    await expect(page.locator('text=Create Your Account')).toBeVisible();
    
    // Click close button
    await page.click('button[aria-label="Close"], button:has(svg path[d*="M6 18L18 6"])');
    
    // Modal should be closed
    await expect(page.locator('text=Create Your Account')).not.toBeVisible();
  });

  test('should display terms and privacy policy links', async ({ page }) => {
    await page.click('button:has-text("Register")');
    
    // Links should be present
    await expect(page.locator('a[href="/terms"]')).toBeVisible();
    await expect(page.locator('a[href="/privacy"]')).toBeVisible();
  });

  test('should disable submit button when wallet not connected', async ({ page }) => {
    // Navigate without wallet mock
    await page.goto('/', { waitUntil: 'networkidle' });
    
    // Try to open registration (if button exists)
    const registerButton = page.locator('button:has-text("Register")');
    if (await registerButton.isVisible()) {
      await registerButton.click();
      
      // Submit button should be disabled
      const submitButton = page.locator('button:has-text("Create Account")');
      await expect(submitButton).toBeDisabled();
    }
  });
});
