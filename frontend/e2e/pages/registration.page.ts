import { Page, Locator } from '@playwright/test';

/**
 * Page Object Model for Registration Flow
 */
export class RegistrationPage {
  readonly page: Page;
  readonly registerButton: Locator;
  readonly modalTitle: Locator;
  readonly emailInput: Locator;
  readonly walletAddressDisplay: Locator;
  readonly submitButton: Locator;
  readonly cancelButton: Locator;
  readonly closeButton: Locator;
  readonly errorMessage: Locator;
  readonly loadingIndicator: Locator;
  readonly termsLink: Locator;
  readonly privacyLink: Locator;

  constructor(page: Page) {
    this.page = page;
    this.registerButton = page.locator('button:has-text("Register")');
    this.modalTitle = page.locator('text=Create Your Account');
    this.emailInput = page.locator('input[type="email"]');
    this.walletAddressDisplay = page.locator('text=Wallet Address').locator('..').locator('div.font-mono');
    this.submitButton = page.locator('button:has-text("Create Account")');
    this.cancelButton = page.locator('button:has-text("Cancel")');
    this.closeButton = page.locator('button[aria-label="Close"], button:has(svg path[d*="M6 18L18 6"])');
    this.errorMessage = page.locator('text=Registration Error');
    this.loadingIndicator = page.locator('text=Creating Account');
    this.termsLink = page.locator('a[href="/terms"]');
    this.privacyLink = page.locator('a[href="/privacy"]');
  }

  async openRegistrationModal() {
    await this.registerButton.click();
    await this.modalTitle.waitFor({ state: 'visible' });
  }

  async fillEmail(email: string) {
    await this.emailInput.fill(email);
  }

  async submitRegistration() {
    await this.submitButton.click();
  }

  async register(email: string) {
    await this.openRegistrationModal();
    await this.fillEmail(email);
    await this.submitRegistration();
  }

  async cancelRegistration() {
    await this.cancelButton.click();
  }

  async closeModal() {
    await this.closeButton.click();
  }

  async isModalVisible(): Promise<boolean> {
    return await this.modalTitle.isVisible();
  }

  async getErrorMessage(): Promise<string | null> {
    if (await this.errorMessage.isVisible()) {
      return await this.errorMessage.textContent();
    }
    return null;
  }
}
