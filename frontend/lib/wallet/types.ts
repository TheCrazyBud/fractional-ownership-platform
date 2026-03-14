// Wallet system types

export type WalletType = 'solana' | 'ethereum';

export interface WalletState {
  type: WalletType | null;
  address: string | null;
  isConnected: boolean;
  isConnecting: boolean;
  isAuthenticated: boolean;
  isAuthenticating: boolean;
  token: string | null;
  error: string | null;
}

export interface WalletActions {
  connect: () => Promise<boolean>;
  disconnect: () => Promise<void>;
  authenticate: () => Promise<boolean>;
}

export interface WalletHook extends WalletState, WalletActions {}
