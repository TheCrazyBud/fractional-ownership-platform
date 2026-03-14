/**
 * API mocking utilities for E2E tests
 * Intercepts and mocks backend API calls
 */

import { Page, Route } from '@playwright/test';

export async function mockKYCVerification(page: Page, status: 'pending' | 'approved' | 'rejected' = 'approved') {
  await page.route('**/api/kyc/status', async (route: Route) => {
    await route.fulfill({
      status: 200,
      contentType: 'application/json',
      body: JSON.stringify({
        status,
        verifiedAt: status === 'approved' ? new Date().toISOString() : null,
      }),
    });
  });
}

export async function mockAccreditationStatus(page: Page, isAccredited: boolean = true) {
  await page.route('**/api/accreditation/status', async (route: Route) => {
    await route.fulfill({
      status: 200,
      contentType: 'application/json',
      body: JSON.stringify({
        isAccredited,
        verifiedAt: isAccredited ? new Date().toISOString() : null,
        method: isAccredited ? 'income' : null,
      }),
    });
  });
}

export async function mockPaymentConfirmation(page: Page, success: boolean = true) {
  await page.route('**/api/payments/confirm', async (route: Route) => {
    await route.fulfill({
      status: success ? 200 : 400,
      contentType: 'application/json',
      body: JSON.stringify(
        success
          ? {
              transactionId: 'mock_tx_' + Date.now(),
              status: 'confirmed',
              confirmations: 6,
            }
          : {
              error: 'Payment failed',
            }
      ),
    });
  });
}

export async function mockAssetList(page: Page, assets: any[] = []) {
  await page.route('**/api/assets*', async (route: Route) => {
    await route.fulfill({
      status: 200,
      contentType: 'application/json',
      body: JSON.stringify({
        assets,
        total: assets.length,
        page: 1,
        pageSize: 20,
      }),
    });
  });
}

export async function mockProposalList(page: Page, proposals: any[] = []) {
  await page.route('**/api/governance/proposals*', async (route: Route) => {
    await route.fulfill({
      status: 200,
      contentType: 'application/json',
      body: JSON.stringify({
        proposals,
        total: proposals.length,
      }),
    });
  });
}
