import { Page, Locator } from '@playwright/test';

/**
 * Page Object Model for Secondary Market Trading
 * Handles sell orders, buy orders, order matching, and trade execution
 */
export class MarketPage {
  readonly page: Page;
  
  // Navigation
  readonly marketLink: Locator;
  
  // Sell Order Form
  readonly createSellOrderButton: Locator;
  readonly sellAssetSelect: Locator;
  readonly sellQuantityInput: Locator;
  readonly sellPriceInput: Locator;
  readonly sellExpirationInput: Locator;
  readonly submitSellOrderButton: Locator;
  readonly sellOrderSuccessMessage: Locator;
  
  // Buy Order Form
  readonly createBuyOrderButton: Locator;
  readonly buyAssetSelect: Locator;
  readonly buyQuantityInput: Locator;
  readonly buyPriceInput: Locator;
  readonly buyPaymentMethodSelect: Locator;
  readonly submitBuyOrderButton: Locator;
  readonly buyOrderSuccessMessage: Locator;
  
  // Order Book
  readonly orderBookTable: Locator;
  readonly sellOrdersTab: Locator;
  readonly buyOrdersTab: Locator;
  readonly orderRow: (orderId: string) => Locator;
  readonly orderPrice: (orderId: string) => Locator;
  readonly orderQuantity: (orderId: string) => Locator;
  readonly orderStatus: (orderId: string) => Locator;
  
  // Active Orders
  readonly myOrdersSection: Locator;
  readonly activeOrderRow: (orderId: string) => Locator;
  readonly cancelOrderButton: (orderId: string) => Locator;
  readonly cancelConfirmButton: Locator;
  
  // Trade History
  readonly tradeHistorySection: Locator;
  readonly tradeRow: (tradeId: string) => Locator;
  readonly tradePrice: (tradeId: string) => Locator;
  readonly tradeQuantity: (tradeId: string) => Locator;
  readonly tradeTimestamp: (tradeId: string) => Locator;
  
  // Order Matching
  readonly matchingOrdersList: Locator;
  readonly matchingOrderRow: (orderId: string) => Locator;
  readonly acceptMatchButton: (orderId: string) => Locator;
  
  // Filters
  readonly assetFilterSelect: Locator;
  readonly priceRangeMinInput: Locator;
  readonly priceRangeMaxInput: Locator;
  readonly applyFiltersButton: Locator;
  readonly clearFiltersButton: Locator;
  
  // Error Messages
  readonly errorMessage: Locator;
  readonly insufficientBalanceError: Locator;
  readonly invalidPriceError: Locator;
  
  constructor(page: Page) {
    this.page = page;
    
    // Navigation
    this.marketLink = page.locator('[data-testid="nav-market"]');
    
    // Sell Order Form
    this.createSellOrderButton = page.locator('[data-testid="create-sell-order-btn"]');
    this.sellAssetSelect = page.locator('[data-testid="sell-asset-select"]');
    this.sellQuantityInput = page.locator('[data-testid="sell-quantity-input"]');
    this.sellPriceInput = page.locator('[data-testid="sell-price-input"]');
    this.sellExpirationInput = page.locator('[data-testid="sell-expiration-input"]');
    this.submitSellOrderButton = page.locator('[data-testid="submit-sell-order-btn"]');
    this.sellOrderSuccessMessage = page.locator('[data-testid="sell-order-success"]');
    
    // Buy Order Form
    this.createBuyOrderButton = page.locator('[data-testid="create-buy-order-btn"]');
    this.buyAssetSelect = page.locator('[data-testid="buy-asset-select"]');
    this.buyQuantityInput = page.locator('[data-testid="buy-quantity-input"]');
    this.buyPriceInput = page.locator('[data-testid="buy-price-input"]');
    this.buyPaymentMethodSelect = page.locator('[data-testid="buy-payment-method-select"]');
    this.submitBuyOrderButton = page.locator('[data-testid="submit-buy-order-btn"]');
    this.buyOrderSuccessMessage = page.locator('[data-testid="buy-order-success"]');
    
    // Order Book
    this.orderBookTable = page.locator('[data-testid="order-book-table"]');
    this.sellOrdersTab = page.locator('[data-testid="sell-orders-tab"]');
    this.buyOrdersTab = page.locator('[data-testid="buy-orders-tab"]');
    this.orderRow = (orderId: string) => page.locator(`[data-testid="order-row-${orderId}"]`);
    this.orderPrice = (orderId: string) => page.locator(`[data-testid="order-price-${orderId}"]`);
    this.orderQuantity = (orderId: string) => page.locator(`[data-testid="order-quantity-${orderId}"]`);
    this.orderStatus = (orderId: string) => page.locator(`[data-testid="order-status-${orderId}"]`);
    
    // Active Orders
    this.myOrdersSection = page.locator('[data-testid="my-orders-section"]');
    this.activeOrderRow = (orderId: string) => page.locator(`[data-testid="active-order-${orderId}"]`);
    this.cancelOrderButton = (orderId: string) => page.locator(`[data-testid="cancel-order-${orderId}"]`);
    this.cancelConfirmButton = page.locator('[data-testid="cancel-confirm-btn"]');
    
    // Trade History
    this.tradeHistorySection = page.locator('[data-testid="trade-history-section"]');
    this.tradeRow = (tradeId: string) => page.locator(`[data-testid="trade-row-${tradeId}"]`);
    this.tradePrice = (tradeId: string) => page.locator(`[data-testid="trade-price-${tradeId}"]`);
    this.tradeQuantity = (tradeId: string) => page.locator(`[data-testid="trade-quantity-${tradeId}"]`);
    this.tradeTimestamp = (tradeId: string) => page.locator(`[data-testid="trade-timestamp-${tradeId}"]`);
    
    // Order Matching
    this.matchingOrdersList = page.locator('[data-testid="matching-orders-list"]');
    this.matchingOrderRow = (orderId: string) => page.locator(`[data-testid="matching-order-${orderId}"]`);
    this.acceptMatchButton = (orderId: string) => page.locator(`[data-testid="accept-match-${orderId}"]`);
    
    // Filters
    this.assetFilterSelect = page.locator('[data-testid="asset-filter-select"]');
    this.priceRangeMinInput = page.locator('[data-testid="price-range-min"]');
    this.priceRangeMaxInput = page.locator('[data-testid="price-range-max"]');
    this.applyFiltersButton = page.locator('[data-testid="apply-filters-btn"]');
    this.clearFiltersButton = page.locator('[data-testid="clear-filters-btn"]');
    
    // Error Messages
    this.errorMessage = page.locator('[data-testid="error-message"]');
    this.insufficientBalanceError = page.locator('[data-testid="insufficient-balance-error"]');
    this.invalidPriceError = page.locator('[data-testid="invalid-price-error"]');
  }
  
  async goto() {
    await this.page.goto('/market');
    await this.page.waitForLoadState('networkidle');
  }
  
  async navigateToMarket() {
    await this.marketLink.click();
    await this.page.waitForLoadState('networkidle');
  }
  
  async createSellOrder(assetId: string, quantity: number, price: number, expirationDays: number = 30) {
    await this.createSellOrderButton.click();
    await this.sellAssetSelect.selectOption(assetId);
    await this.sellQuantityInput.fill(quantity.toString());
    await this.sellPriceInput.fill(price.toString());
    await this.sellExpirationInput.fill(expirationDays.toString());
    await this.submitSellOrderButton.click();
  }
  
  async createBuyOrder(assetId: string, quantity: number, price: number, paymentMethod: string = 'solana') {
    await this.createBuyOrderButton.click();
    await this.buyAssetSelect.selectOption(assetId);
    await this.buyQuantityInput.fill(quantity.toString());
    await this.buyPriceInput.fill(price.toString());
    await this.buyPaymentMethodSelect.selectOption(paymentMethod);
    await this.submitBuyOrderButton.click();
  }
  
  async cancelOrder(orderId: string) {
    await this.cancelOrderButton(orderId).click();
    await this.cancelConfirmButton.click();
  }
  
  async acceptMatchingOrder(orderId: string) {
    await this.acceptMatchButton(orderId).click();
  }
  
  async filterByAsset(assetId: string) {
    await this.assetFilterSelect.selectOption(assetId);
    await this.applyFiltersButton.click();
  }
  
  async filterByPriceRange(min: number, max: number) {
    await this.priceRangeMinInput.fill(min.toString());
    await this.priceRangeMaxInput.fill(max.toString());
    await this.applyFiltersButton.click();
  }
  
  async clearFilters() {
    await this.clearFiltersButton.click();
  }
  
  async waitForOrderToAppear(orderId: string) {
    await this.orderRow(orderId).waitFor({ state: 'visible', timeout: 10000 });
  }
  
  async waitForTradeToAppear(tradeId: string) {
    await this.tradeRow(tradeId).waitFor({ state: 'visible', timeout: 10000 });
  }
  
  async getOrderStatus(orderId: string): Promise<string> {
    return await this.orderStatus(orderId).textContent() || '';
  }
  
  async getOrderPrice(orderId: string): Promise<string> {
    return await this.orderPrice(orderId).textContent() || '';
  }
  
  async getOrderQuantity(orderId: string): Promise<string> {
    return await this.orderQuantity(orderId).textContent() || '';
  }
}
