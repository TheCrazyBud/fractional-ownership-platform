import { Page, Locator } from '@playwright/test';

/**
 * Page Object Model for Governance Pages
 */
export class GovernancePage {
  readonly page: Page;
  
  // List page elements
  readonly pageTitle: Locator;
  readonly activeProposalsTab: Locator;
  readonly allProposalsTab: Locator;
  readonly loadingIndicator: Locator;
  readonly errorMessage: Locator;
  readonly emptyState: Locator;
  readonly proposalCards: Locator;
  
  // Stats elements
  readonly totalProposalsCount: Locator;
  readonly activeProposalsCount: Locator;
  readonly passedProposalsCount: Locator;
  readonly executedProposalsCount: Locator;

  constructor(page: Page) {
    this.page = page;
    
    // List page
    this.pageTitle = page.locator('h1:has-text("Governance")');
    this.activeProposalsTab = page.locator('button:has-text("Active Proposals")');
    this.allProposalsTab = page.locator('button:has-text("All Proposals")');
    this.loadingIndicator = page.locator('text=Loading proposals...');
    this.errorMessage = page.locator('text=Failed to load proposals');
    this.emptyState = page.locator('text=No proposals found');
    this.proposalCards = page.locator('[class*="bg-white rounded-lg shadow"]');
    
    // Stats
    this.totalProposalsCount = page.locator('text=Total Proposals').locator('..').locator('p').last();
    this.activeProposalsCount = page.locator('text=Active').locator('..').locator('p').last();
    this.passedProposalsCount = page.locator('text=Passed').locator('..').locator('p').last();
    this.executedProposalsCount = page.locator('text=Executed').locator('..').locator('p').last();
  }

  async goto() {
    await this.page.goto('/governance');
  }

  async switchToAllProposals() {
    await this.allProposalsTab.click();
  }

  async switchToActiveProposals() {
    await this.activeProposalsTab.click();
  }

  async clickProposal(title: string) {
    await this.page.click(`text=${title}`);
  }

  async getProposalCount(): Promise<number> {
    return await this.proposalCards.count();
  }

  async isLoading(): Promise<boolean> {
    return await this.loadingIndicator.isVisible();
  }

  async hasError(): Promise<boolean> {
    return await this.errorMessage.isVisible();
  }

  async isEmpty(): Promise<boolean> {
    return await this.emptyState.isVisible();
  }
}

/**
 * Page Object Model for Proposal Detail Page
 */
export class ProposalDetailPage {
  readonly page: Page;
  
  // Header elements
  readonly proposalTitle: Locator;
  readonly statusBadge: Locator;
  readonly typeBadge: Locator;
  readonly backButton: Locator;
  readonly votingEndNotice: Locator;
  
  // Description
  readonly description: Locator;
  
  // Voting results
  readonly votesForPercentage: Locator;
  readonly votesAgainstPercentage: Locator;
  readonly quorumProgress: Locator;
  readonly quorumReachedMessage: Locator;
  readonly totalVotesCount: Locator;
  readonly participationRate: Locator;
  
  // Vote history
  readonly voteHistory: Locator;
  readonly voteItems: Locator;
  
  // Voting interface
  readonly votingInterface: Locator;
  readonly votingPowerDisplay: Locator;
  readonly voteForButton: Locator;
  readonly voteAgainstButton: Locator;
  readonly alreadyVotedMessage: Locator;
  readonly noVotingPowerMessage: Locator;
  readonly votingError: Locator;
  
  // Sidebar
  readonly proposalInfo: Locator;
  readonly proposalId: Locator;
  readonly assetLink: Locator;

  constructor(page: Page) {
    this.page = page;
    
    // Header
    this.proposalTitle = page.locator('h1').first();
    this.statusBadge = page.locator('text=ACTIVE, text=PASSED, text=REJECTED, text=EXECUTED, text=CANCELLED').first();
    this.typeBadge = page.locator('text=Maintenance, text=Usage Scheduling, text=Asset Sale, text=Fee Adjustment, text=Governance Change').first();
    this.backButton = page.locator('text=Back to Governance');
    this.votingEndNotice = page.locator('text=Voting ends in');
    
    // Description
    this.description = page.locator('h2:has-text("Description")').locator('..').locator('p');
    
    // Voting results
    this.votesForPercentage = page.locator('text=For:').locator('..').locator('span').last();
    this.votesAgainstPercentage = page.locator('text=Against:').locator('..').locator('span').last();
    this.quorumProgress = page.locator('text=Quorum Progress');
    this.quorumReachedMessage = page.locator('text=✓ Quorum reached');
    this.totalVotesCount = page.locator('text=Total Votes').locator('..').locator('p').last();
    this.participationRate = page.locator('text=Participation').locator('..').locator('p').last();
    
    // Vote history
    this.voteHistory = page.locator('h2:has-text("Vote History")');
    this.voteItems = page.locator('text=FOR, text=AGAINST').locator('..');
    
    // Voting interface
    this.votingInterface = page.locator('text=Cast Your Vote');
    this.votingPowerDisplay = page.locator('text=Your voting power:');
    this.voteForButton = page.locator('button:has-text("Vote For")');
    this.voteAgainstButton = page.locator('button:has-text("Vote Against")');
    this.alreadyVotedMessage = page.locator('text=You have already voted on this proposal');
    this.noVotingPowerMessage = page.locator('text=You do not have voting power for this proposal');
    this.votingError = page.locator('[class*="bg-red-50"]');
    
    // Sidebar
    this.proposalInfo = page.locator('text=Proposal Information');
    this.proposalId = page.locator('text=Proposal ID').locator('..').locator('dd');
    this.assetLink = page.locator('a[href^="/assets/"]');
  }

  async goto(proposalId: string) {
    await this.page.goto(`/governance/${proposalId}`);
  }

  async voteFor() {
    await this.voteForButton.click();
  }

  async voteAgainst() {
    await this.voteAgainstButton.click();
  }

  async goBack() {
    await this.backButton.click();
  }

  async getVoteCount(): Promise<number> {
    return await this.voteItems.count();
  }

  async hasVoted(): Promise<boolean> {
    return await this.alreadyVotedMessage.isVisible();
  }

  async canVote(): Promise<boolean> {
    return await this.voteForButton.isVisible();
  }

  async getVotingPower(): Promise<string | null> {
    if (await this.votingPowerDisplay.isVisible()) {
      const text = await this.votingPowerDisplay.textContent();
      return text;
    }
    return null;
  }
}
