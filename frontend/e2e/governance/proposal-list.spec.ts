import { test, expect } from '@playwright/test';
import { mockSolanaWallet } from '../helpers/wallet-mock';
import { testUsers, testProposals } from '../fixtures/test-data';

test.describe('Governance Proposal List', () => {
  test.beforeEach(async ({ page }) => {
    // Mock wallet connection
    await mockSolanaWallet(page, testUsers.accreditedUser.solanaAddress);
    
    // Mock proposals API
    await page.route('**/api/proposals/active', async (route) => {
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify([
          {
            id: 'proposal-1',
            assetId: 'asset-1',
            title: testProposals.maintenanceProposal.title,
            description: testProposals.maintenanceProposal.description,
            proposalType: 'MAINTENANCE',
            status: 'ACTIVE',
            proposer: testUsers.accreditedUser.solanaAddress,
            votingStartTime: new Date(Date.now() - 2 * 24 * 60 * 60 * 1000).toISOString(),
            votingEndTime: new Date(Date.now() + 5 * 24 * 60 * 60 * 1000).toISOString(),
            voteTally: {
              votesFor: 0.45,
              votesAgainst: 0.25,
              totalVotingPower: 1.0,
              quorumRequired: 0.5,
              quorumReached: true,
            },
          },
          {
            id: 'proposal-2',
            assetId: 'asset-1',
            title: testProposals.renovationProposal.title,
            description: testProposals.renovationProposal.description,
            proposalType: 'MAINTENANCE',
            status: 'ACTIVE',
            proposer: testUsers.accreditedUser.solanaAddress,
            votingStartTime: new Date(Date.now() - 1 * 24 * 60 * 60 * 1000).toISOString(),
            votingEndTime: new Date(Date.now() + 13 * 24 * 60 * 60 * 1000).toISOString(),
            voteTally: {
              votesFor: 0.30,
              votesAgainst: 0.15,
              totalVotingPower: 1.0,
              quorumRequired: 0.5,
              quorumReached: false,
            },
          },
        ]),
      });
    });

    await page.goto('/governance');
  });

  test('should display governance page header', async ({ page }) => {
    await expect(page.locator('h1:has-text("Governance")')).toBeVisible();
    await expect(page.locator('text=Participate in asset governance')).toBeVisible();
  });

  test('should display active proposals tab by default', async ({ page }) => {
    const activeTab = page.locator('button:has-text("Active Proposals")');
    await expect(activeTab).toHaveClass(/border-blue-500/);
  });

  test('should display list of active proposals', async ({ page }) => {
    await expect(page.locator(`text=${testProposals.maintenanceProposal.title}`)).toBeVisible();
    await expect(page.locator(`text=${testProposals.renovationProposal.title}`)).toBeVisible();
  });

  test('should display proposal status badges', async ({ page }) => {
    const statusBadges = page.locator('text=ACTIVE');
    await expect(statusBadges.first()).toBeVisible();
  });

  test('should display proposal type badges', async ({ page }) => {
    const typeBadges = page.locator('text=Maintenance');
    await expect(typeBadges.first()).toBeVisible();
  });

  test('should display voting progress bars', async ({ page }) => {
    // Check for "For" percentage
    await expect(page.locator('text=For: 45.0%').first()).toBeVisible();
    
    // Check for "Against" percentage
    await expect(page.locator('text=Against: 25.0%').first()).toBeVisible();
  });

  test('should display quorum progress', async ({ page }) => {
    await expect(page.locator('text=Quorum').first()).toBeVisible();
  });

  test('should display days remaining for active proposals', async ({ page }) => {
    await expect(page.locator('text=5 days remaining')).toBeVisible();
    await expect(page.locator('text=13 days remaining')).toBeVisible();
  });

  test('should navigate to proposal detail on click', async ({ page }) => {
    await page.click(`text=${testProposals.maintenanceProposal.title}`);
    await expect(page).toHaveURL(/\/governance\/proposal-1/);
  });

  test('should switch to all proposals tab', async ({ page }) => {
    // Mock all proposals API
    await page.route('**/api/proposals', async (route) => {
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify([
          {
            id: 'proposal-3',
            assetId: 'asset-1',
            title: 'Completed Proposal',
            description: 'This proposal has been executed',
            proposalType: 'MAINTENANCE',
            status: 'EXECUTED',
            proposer: testUsers.accreditedUser.solanaAddress,
            votingStartTime: new Date(Date.now() - 30 * 24 * 60 * 60 * 1000).toISOString(),
            votingEndTime: new Date(Date.now() - 23 * 24 * 60 * 60 * 1000).toISOString(),
            voteTally: {
              votesFor: 0.65,
              votesAgainst: 0.10,
              totalVotingPower: 1.0,
              quorumRequired: 0.5,
              quorumReached: true,
            },
          },
        ]),
      });
    });

    await page.click('button:has-text("All Proposals")');
    
    const allTab = page.locator('button:has-text("All Proposals")');
    await expect(allTab).toHaveClass(/border-blue-500/);
  });

  test('should display filters on all proposals tab', async ({ page }) => {
    await page.route('**/api/proposals', async (route) => {
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify([]),
      });
    });

    await page.click('button:has-text("All Proposals")');
    
    // Filters should be visible
    await expect(page.locator('text=Status')).toBeVisible();
    await expect(page.locator('text=Type')).toBeVisible();
  });

  test('should display stats summary', async ({ page }) => {
    await expect(page.locator('text=Total Proposals')).toBeVisible();
    await expect(page.locator('text=Active')).toBeVisible();
    await expect(page.locator('text=Passed')).toBeVisible();
    await expect(page.locator('text=Executed')).toBeVisible();
  });

  test('should display loading state', async ({ page }) => {
    await page.route('**/api/proposals/active', async (route) => {
      // Delay response to show loading state
      await new Promise(resolve => setTimeout(resolve, 1000));
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify([]),
      });
    });

    await page.goto('/governance');
    await expect(page.locator('text=Loading proposals...')).toBeVisible();
  });

  test('should display empty state when no proposals', async ({ page }) => {
    await page.route('**/api/proposals/active', async (route) => {
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify([]),
      });
    });

    await page.goto('/governance');
    await expect(page.locator('text=No proposals found')).toBeVisible();
  });

  test('should handle API errors gracefully', async ({ page }) => {
    await page.route('**/api/proposals/active', async (route) => {
      await route.fulfill({
        status: 500,
        contentType: 'application/json',
        body: JSON.stringify({ error: 'Failed to load proposals' }),
      });
    });

    await page.goto('/governance');
    await expect(page.locator('text=Failed to load proposals')).toBeVisible();
    await expect(page.locator('button:has-text("Try again")')).toBeVisible();
  });
});
