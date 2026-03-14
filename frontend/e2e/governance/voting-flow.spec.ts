import { test, expect } from '@playwright/test';
import { mockSolanaWallet } from '../helpers/wallet-mock';
import { testUsers, testProposals } from '../fixtures/test-data';

test.describe('Governance Voting Flow', () => {
  const proposalId = 'proposal-123';
  const userAddress = testUsers.accreditedUser.solanaAddress;

  test.beforeEach(async ({ page }) => {
    // Mock wallet connection with signing capability
    await mockSolanaWallet(page, userAddress);
    
    // Mock proposal detail API
    await page.route(`**/api/proposals/${proposalId}`, async (route) => {
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify({
          id: proposalId,
          assetId: 'asset-1',
          title: testProposals.maintenanceProposal.title,
          description: testProposals.maintenanceProposal.description,
          proposalType: 'MAINTENANCE',
          status: 'ACTIVE',
          proposer: userAddress,
          votingStartTime: new Date(Date.now() - 2 * 24 * 60 * 60 * 1000).toISOString(),
          votingEndTime: new Date(Date.now() + 5 * 24 * 60 * 60 * 1000).toISOString(),
          voteTally: {
            votesFor: 0.35,
            votesAgainst: 0.20,
            totalVotingPower: 1.0,
            quorumRequired: 0.5,
            quorumReached: true,
          },
        }),
      });
    });

    // Mock votes API
    await page.route(`**/api/proposals/${proposalId}/votes`, async (route) => {
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify([
          {
            id: 'vote-1',
            voter_address: 'GrDMoeqMLFjeXQ24H56S1RLgT4R76jsuWCd6SvXyGPQ5',
            support: true,
            voting_power: 0.25,
            voted_at: new Date(Date.now() - 1 * 24 * 60 * 60 * 1000).toISOString(),
          },
          {
            id: 'vote-2',
            voter_address: '7xKXtg2CW87d97TXJSDpbD5jBkheTqA83TZRuJosgAsU',
            support: false,
            voting_power: 0.15,
            voted_at: new Date(Date.now() - 12 * 60 * 60 * 1000).toISOString(),
          },
        ]),
      });
    });

    // Mock voting power API
    await page.route(`**/api/proposals/${proposalId}/voting-power/${userAddress}`, async (route) => {
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify({ voting_power: 0.10 }),
      });
    });

    await page.goto(`/governance/${proposalId}`);
  });

  test('should display proposal details', async ({ page }) => {
    await expect(page.locator(`h1:has-text("${testProposals.maintenanceProposal.title}")`)).toBeVisible();
    await expect(page.locator(`text=${testProposals.maintenanceProposal.description}`)).toBeVisible();
  });

  test('should display proposal status and type', async ({ page }) => {
    await expect(page.locator('text=ACTIVE')).toBeVisible();
    await expect(page.locator('text=Maintenance')).toBeVisible();
  });

  test('should display voting end time', async ({ page }) => {
    await expect(page.locator('text=Voting ends in 5 days')).toBeVisible();
  });

  test('should display voting results', async ({ page }) => {
    await expect(page.locator('text=For: 35.00%')).toBeVisible();
    await expect(page.locator('text=Against: 20.00%')).toBeVisible();
  });

  test('should display quorum progress', async ({ page }) => {
    await expect(page.locator('text=Quorum Progress')).toBeVisible();
    await expect(page.locator('text=✓ Quorum reached')).toBeVisible();
  });

  test('should display vote history', async ({ page }) => {
    await expect(page.locator('text=Vote History')).toBeVisible();
    await expect(page.locator('text=FOR').first()).toBeVisible();
    await expect(page.locator('text=AGAINST').first()).toBeVisible();
  });

  test('should display voting interface for eligible users', async ({ page }) => {
    await expect(page.locator('text=Cast Your Vote')).toBeVisible();
    await expect(page.locator('text=Your voting power: 10.00%')).toBeVisible();
    await expect(page.locator('button:has-text("Vote For")')).toBeVisible();
    await expect(page.locator('button:has-text("Vote Against")')).toBeVisible();
  });

  test('should submit vote for proposal', async ({ page }) => {
    // Mock vote submission
    await page.route(`**/api/proposals/${proposalId}/vote`, async (route) => {
      const request = route.request();
      const postData = JSON.parse(request.postData() || '{}');
      
      expect(postData.support).toBe(true);
      expect(postData.signature).toBeDefined();
      
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify({ success: true }),
      });
    });

    // Mock updated proposal data after voting
    await page.route(`**/api/proposals/${proposalId}`, async (route) => {
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify({
          id: proposalId,
          assetId: 'asset-1',
          title: testProposals.maintenanceProposal.title,
          description: testProposals.maintenanceProposal.description,
          proposalType: 'MAINTENANCE',
          status: 'ACTIVE',
          proposer: userAddress,
          votingStartTime: new Date(Date.now() - 2 * 24 * 60 * 60 * 1000).toISOString(),
          votingEndTime: new Date(Date.now() + 5 * 24 * 60 * 60 * 1000).toISOString(),
          voteTally: {
            votesFor: 0.45,
            votesAgainst: 0.20,
            totalVotingPower: 1.0,
            quorumRequired: 0.5,
            quorumReached: true,
          },
        }),
      });
    }, { times: 2 });

    await page.click('button:has-text("Vote For")');
    
    // Should show success state
    await expect(page.locator('text=You have already voted on this proposal')).toBeVisible({ timeout: 10000 });
  });

  test('should submit vote against proposal', async ({ page }) => {
    // Mock vote submission
    await page.route(`**/api/proposals/${proposalId}/vote`, async (route) => {
      const request = route.request();
      const postData = JSON.parse(request.postData() || '{}');
      
      expect(postData.support).toBe(false);
      
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify({ success: true }),
      });
    });

    await page.click('button:has-text("Vote Against")');
    
    // Should show success state
    await expect(page.locator('text=You have already voted on this proposal')).toBeVisible({ timeout: 10000 });
  });

  test('should display already voted message', async ({ page }) => {
    // Mock votes API to include user's vote
    await page.route(`**/api/proposals/${proposalId}/votes`, async (route) => {
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify([
          {
            id: 'vote-user',
            voter_address: userAddress,
            support: true,
            voting_power: 0.10,
            voted_at: new Date().toISOString(),
          },
        ]),
      });
    });

    await page.reload();
    
    await expect(page.locator('text=You have already voted on this proposal')).toBeVisible();
    await expect(page.locator('button:has-text("Vote For")')).not.toBeVisible();
  });

  test('should handle voting errors', async ({ page }) => {
    // Mock vote submission failure
    await page.route(`**/api/proposals/${proposalId}/vote`, async (route) => {
      await route.fulfill({
        status: 400,
        contentType: 'application/json',
        body: JSON.stringify({ error: 'Voting period has ended' }),
      });
    });

    await page.click('button:has-text("Vote For")');
    
    await expect(page.locator('text=Voting period has ended')).toBeVisible();
  });

  test('should display no voting power message', async ({ page }) => {
    // Mock zero voting power
    await page.route(`**/api/proposals/${proposalId}/voting-power/${userAddress}`, async (route) => {
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify({ voting_power: 0 }),
      });
    });

    await page.reload();
    
    await expect(page.locator('text=You do not have voting power for this proposal')).toBeVisible();
    await expect(page.locator('text=You must own tokens of this asset to vote')).toBeVisible();
  });

  test('should navigate back to governance page', async ({ page }) => {
    await page.click('text=Back to Governance');
    await expect(page).toHaveURL('/governance');
  });

  test('should display proposal information sidebar', async ({ page }) => {
    await expect(page.locator('text=Proposal Information')).toBeVisible();
    await expect(page.locator('text=Proposal ID')).toBeVisible();
    await expect(page.locator('text=Asset ID')).toBeVisible();
    await expect(page.locator('text=Voting Start')).toBeVisible();
    await expect(page.locator('text=Voting End')).toBeVisible();
    await expect(page.locator('text=Quorum Required')).toBeVisible();
  });

  test('should link to asset detail page', async ({ page }) => {
    const assetLink = page.locator('a[href="/assets/asset-1"]');
    await expect(assetLink).toBeVisible();
  });

  test('should disable voting buttons while submitting', async ({ page }) => {
    // Mock slow vote submission
    await page.route(`**/api/proposals/${proposalId}/vote`, async (route) => {
      await new Promise(resolve => setTimeout(resolve, 2000));
      await route.fulfill({
        status: 200,
        contentType: 'application/json',
        body: JSON.stringify({ success: true }),
      });
    });

    await page.click('button:has-text("Vote For")');
    
    // Buttons should be disabled
    await expect(page.locator('button:has-text("Voting...")')).toBeDisabled();
  });

  test('should display participation rate', async ({ page }) => {
    await expect(page.locator('text=Participation')).toBeVisible();
    await expect(page.locator('text=55.0%')).toBeVisible(); // 35% + 20%
  });

  test('should display total votes count', async ({ page }) => {
    await expect(page.locator('text=Total Votes')).toBeVisible();
    await expect(page.locator('text=2').first()).toBeVisible();
  });
});
