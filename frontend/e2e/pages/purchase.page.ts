import { Page, Locator } from '@playwright/test';

/**
 * Page Object Model for Purchase Flow
 */
export class PurchasePage {
  readonly page: Page;
  readonly purchaseButton: Locator;
  readonly modalTitle: Locator;
  readonly fractionInput: Locator;
  readonly totalPrice: Locator;
  readonly continueButton: Locator;
  readonly backButton: Locator;
  readonly closeButton: Locator;
  readonly errorMessage: Locator;
  
  // Chain selection
  readonly solanaButton: Locator;
  readonly ethereumButton: Locator;
  readonly bitcoinButton: Locator;
  
  // Payment screen
  readonly paymentAddress: Locator;
  readonly qrCode: Locator;
  readonly copyButton: Locator;
  readonly paymentTimer: Locator;
  readonly cryptoAmount: Locator;
  
  // Status screens
  readonly confirmingMessage: Locator;
  readonly successMessage: Locator;
  readonly viewPortfolioButton: Locator;

  constructor(page: Page) {
    this.page = page;
    this.purchaseButton = page.locator('button:has-text("Invest"), button:has-text("Buy"), button:has-text("Purchase")');
    this.modalTitle = page.locator('text=Purchase Fractions');
    this.fractionInput = page.locator('input[type="number"]');
    this.totalPrice = page.locator('text=Total').locator('..').locator('span').last();
    this.continueButton = page.locator('button:has-text("Continue to Payment")');
    this.backButton = page.locator('button:has-text("Back")');
    this.closeButton = page.locator('button:has(svg path[d*="M6 18L18 6"])');
    this.errorMessage = page.locator('text=Error');
    
    // Chain selection
    this.solanaButton = page.locator('button:has-text("Solana")');
    this.ethereumButton = page.locator('button:has-text("Ethereum")');
    this.bitcoinButton = page.locator('button:has-text("Bitcoin")');
    
    // Payment screen
    this.paymentAddress = page.locator('code');
    this.qrCode = page.locator('img[alt="Payment QR Code"]');
    this.copyButton = page.locator('button:has(svg path[d*="M8 16H6"])');
    this.paymentTimer = page.locator('text=Payment expires in');
    this.cryptoAmount = page.locator('text=Send exactly').locator('..').locator('div').nth(1);
    
    // Status screens
    this.confirmingMessage = page.locator('text=Payment Detected');
    this.successMessage = page.locator('text=Purchase Complete');
    this.viewPortfolioButton = page.locator('button:has-text("View Portfolio")');
  }

  async openPurchaseModal() {
    await this.purchaseButton.click();
    await this.modalTitle.waitFor({ state: 'visible' });
  }

  async setFractionCount(count: number) {
    await this.fractionInput.fill(count.toString());
  }

  async proceedToChainSelection() {
    await this.continueButton.click();
  }

  async selectChain(chain: 'solana' | 'ethereum' | 'bitcoin') {
    const button = chain === 'solana' ? this.solanaButton :
                   chain === 'ethereum' ? this.ethereumButton :
                   this.bitcoinButton;
    await button.click();
  }

  async completePurchase(fractionCount: number, chain: 'solana' | 'ethereum' | 'bitcoin') {
    await this.openPurchaseModal();
    await this.setFractionCount(fractionCount);
    await this.proceedToChainSelection();
    await this.selectChain(chain);
  }

  async copyPaymentAddress() {
    await this.copyButton.click();
  }

  async goBack() {
    await this.backButton.click();
  }

  async closeModal() {
    await this.closeButton.click();
  }

  async isModalVisible(): Promise<boolean> {
    return await this.modalTitle.isVisible();
  }

  async getPaymentAddress(): Promise<string | null> {
    if (await this.paymentAddress.isVisible()) {
      return await this.paymentAddress.textContent();
    }
    return null;
  }

  async isSuccessVisible(): Promise<boolean> {
    return await this.successMessage.isVisible();
  }
}
