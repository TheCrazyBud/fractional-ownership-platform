/**
 * Global wallet state manager to prevent multiple wallets from connecting simultaneously
 */

type WalletType = 'solana' | 'ethereum' | null;

class WalletStateManager {
  private activeWallet: WalletType = null;
  private listeners: Set<(wallet: WalletType) => void> = new Set();

  getActiveWallet(): WalletType {
    return this.activeWallet;
  }

  setActiveWallet(wallet: WalletType) {
    if (this.activeWallet !== wallet) {
      this.activeWallet = wallet;
      this.notifyListeners();
    }
  }

  subscribe(listener: (wallet: WalletType) => void) {
    this.listeners.add(listener);
    return () => this.listeners.delete(listener);
  }

  private notifyListeners() {
    this.listeners.forEach(listener => listener(this.activeWallet));
  }

  isWalletActive(wallet: WalletType): boolean {
    return this.activeWallet === wallet;
  }

  canConnectWallet(wallet: WalletType): boolean {
    // Allow connection if no wallet is active or if it's the same wallet
    return this.activeWallet === null || this.activeWallet === wallet;
  }
}

// Export singleton instance
export const walletStateManager = new WalletStateManager();
