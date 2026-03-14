/**
 * Wallet mocking utilities for E2E tests
 * Simulates wallet connections without requiring actual browser extensions
 */

import { Page } from '@playwright/test';

export async function mockSolanaWallet(page: Page, address: string) {
  await page.addInitScript((walletAddress) => {
    // Mock Phantom wallet
    (window as any).solana = {
      isPhantom: true,
      publicKey: {
        toString: () => walletAddress,
        toBase58: () => walletAddress,
      },
      connect: async () => ({
        publicKey: {
          toString: () => walletAddress,
          toBase58: () => walletAddress,
        },
      }),
      disconnect: async () => {},
      signTransaction: async (tx: any) => tx,
      signAllTransactions: async (txs: any[]) => txs,
      signMessage: async (message: Uint8Array) => ({
        signature: new Uint8Array(64),
        publicKey: {
          toString: () => walletAddress,
          toBase58: () => walletAddress,
        },
      }),
    };
  }, address);
}

export async function mockEthereumWallet(page: Page, address: string) {
  await page.addInitScript((walletAddress) => {
    // Mock MetaMask
    (window as any).ethereum = {
      isMetaMask: true,
      selectedAddress: walletAddress,
      request: async ({ method, params }: any) => {
        switch (method) {
          case 'eth_requestAccounts':
            return [walletAddress];
          case 'eth_accounts':
            return [walletAddress];
          case 'eth_chainId':
            return '0x1'; // Mainnet
          case 'personal_sign':
            return '0x' + '0'.repeat(130); // Mock signature
          case 'eth_sendTransaction':
            return '0x' + '1'.repeat(64); // Mock tx hash
          default:
            return null;
        }
      },
      on: (event: string, handler: Function) => {},
      removeListener: (event: string, handler: Function) => {},
    };
  }, address);
}

export async function mockBitcoinWallet(page: Page, address: string) {
  await page.addInitScript((walletAddress) => {
    // Mock Bitcoin wallet (e.g., Xverse)
    (window as any).BitcoinProvider = {
      request: async ({ method, params }: any) => {
        switch (method) {
          case 'getAccounts':
            return [{ address: walletAddress }];
          case 'signMessage':
            return { signature: 'mock_signature' };
          case 'sendTransfer':
            return { txid: 'mock_txid' };
          default:
            return null;
        }
      },
    };
  }, address);
}
