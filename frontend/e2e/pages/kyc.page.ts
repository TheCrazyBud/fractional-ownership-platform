import { Page, Locator } from '@playwright/test';

/**
 * Page Object Model for KYC Verification Flow
 */
export class KYCPage {
  readonly page: Page;
  readonly modalTitle: Locator;
  readonly sdkContainer: Locator;
  readonly loadingIndicator: Locator;
  readonly errorMessage: Locator;
  readonly skipButton: Locator;
  readonly closeButton: Locator;
  readonly successMessage: Locator;
  readonly getStartedButton: Locator;
  readonly statusBadge: Locator;
  readonly resubmitButton: Locator;
  readonly renewButton: Locator;

  constructor(page: Page) {
    this.page = page;
    this.modalTitle = page.locator('text=Identity Verification');
    this.sdkContainer = page.locator('#sumsub-websdk-container');
    this.loadingIndicator = page.locator('text=Loading verification widget');
    this.errorMessage = page.locator('text=Verification Error');
    this.skipButton = page.locator('button:has-text("Skip"), button:has-text("Later")');
    this.closeButton = page.locator('button[aria-label="Close"], button:has(svg path[d*="M6 18L18 6"])');
    this.successMessage = page.locator('text=Welcome to Co-Ownership Marketplace');
    this.getStartedButton = page.locator('button:has-text("Get Started")');
    this.statusBadge = page.locator('[data-testid="kyc-status-badge"]');
    this.resubmitButton = page.locator('button:has-text("Resubmit"), button:has-text("Try Again")');
    this.renewButton = page.locator('button:has-text("Renew"), button:has-text("Update")');
  }

  async waitForModal() {
    await this.modalTitle.waitFor({ state: 'visible', timeout: 10000 });
  }

  async skipKYC() {
    if (await this.skipButton.isVisible()) {
      await this.skipButton.click();
    }
  }

  async closeModal() {
    await this.closeButton.click();
  }

  async completeKYC() {
    await this.getStartedButton.click();
  }

  async isModalVisible(): Promise<boolean> {
    return await this.modalTitle.isVisible();
  }

  async isSuccessVisible(): Promise<boolean> {
    return await this.successMessage.isVisible();
  }

  async getErrorMessage(): Promise<string | null> {
    if (await this.errorMessage.isVisible()) {
      return await this.errorMessage.textContent();
    }
    return null;
  }

  async getKYCStatus(): Promise<string | null> {
    if (await this.statusBadge.isVisible()) {
      return await this.statusBadge.textContent();
    }
    return null;
  }

  async resubmitKYC() {
    await this.resubmitButton.click();
  }

  async renewKYC() {
    await this.renewButton.click();
  }

  async simulateKYCCompletion() {
    // Simulate KYC completion event
    await this.page.evaluate(() => {
      window.dispatchEvent(new CustomEvent('kyc-complete'));
    });
  }
}
