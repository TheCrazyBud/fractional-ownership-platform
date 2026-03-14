# E2E Testing Guide

## Overview

This guide covers end-to-end (E2E) testing for the Co-Ownership Marketplace platform using Playwright. Our E2E tests validate complete user workflows across multiple browsers and devices.

## Table of Contents

1. [Setup](#setup)
2. [Running Tests](#running-tests)
3. [Test Structure](#test-structure)
4. [Writing Tests](#writing-tests)
5. [CI/CD Integration](#cicd-integration)
6. [Debugging](#debugging)
7. [Best Practices](#best-practices)

## Setup

### Prerequisites

- Node.js 18 or higher
- npm or yarn

### Installation

```bash
# Install dependencies
npm install

# Install Playwright browsers
npm run test:e2e:install
```

## Running Tests

### Quick Start

```bash
# Run all tests
npm run test:e2e

# Run tests in UI mode (recommended for development)
npm run test:e2e:ui

# Run tests in headed mode (see browser)
npm run test:e2e:headed

# Run tests in debug mode
npm run test:e2e:debug
```

### Browser-Specific Tests

```bash
# Run tests in specific browser
npm run test:e2e:chromium
npm run test:e2e:firefox
npm run test:e2e:webkit

# Run mobile tests
npm run test:e2e:mobile
```

### Suite-Specific Tests

```bash
# Run registration and KYC tests
npm run test:e2e:registration

# Run purchase flow tests
npm run test:e2e:purchase

# Run governance tests
npm run test:e2e:governance

# Run secondary market tests
npm run test:e2e:market
```

### Using Helper Scripts

#### Linux/Mac

```bash
# Make script executable
chmod +x scripts/run-e2e-tests.sh

# Run with options
./scripts/run-e2e-tests.sh -b firefox -s market
./scripts/run-e2e-tests.sh -u
./scripts/run-e2e-tests.sh -d -s registration
```

#### Windows

```powershell
# Run with options
.\scripts\run-e2e-tests.ps1 -Browser firefox -Suite market
.\scripts\run-e2e-tests.ps1 -UI
.\scripts\run-e2e-tests.ps1 -Debug -Suite registration
```

## Test Structure

### Directory Layout

```
frontend/e2e/
├── fixtures/           # Test data and fixtures
├── helpers/            # Helper functions and utilities
│   ├── api-mock.ts    # API mocking utilities
│   └── wallet-mock.ts # Wallet mocking utilities
├── pages/              # Page Object Models
│   ├── registration.page.ts
│   ├── kyc.page.ts
│   ├── purchase.page.ts
│   ├── governance.page.ts
│   └── market.page.ts
├── registration/       # Registration and KYC tests
├── purchase/           # Purchase flow tests
├── governance/         # Governance tests
└── market/             # Secondary market tests
```

### Test Suites

#### 1. Registration and KYC (31 tests)
- User registration flow
- KYC document upload
- KYC status updates
- Error handling

#### 2. Multi-Chain Purchase (15 tests)
- Solana purchase flow
- Ethereum purchase flow
- Bitcoin purchase flow
- Payment confirmation

#### 3. Governance (12 tests)
- Proposal creation
- Voting interface
- Vote submission
- Vote tallying

#### 4. Secondary Market (43 tests)
- Sell order creation
- Buy order fulfillment
- Order matching
- Trade execution

**Total: 101 E2E tests**

## Writing Tests

### Page Object Model Pattern

Always use Page Object Models for better maintainability:

```typescript
// pages/example.page.ts
import { Page, Locator } from '@playwright/test';

export class ExamplePage {
  readonly page: Page;
  readonly submitButton: Locator;
  
  constructor(page: Page) {
    this.page = page;
    this.submitButton = page.locator('[data-testid="submit-btn"]');
  }
  
  async goto() {
    await this.page.goto('/example');
  }
  
  async submit() {
    await this.submitButton.click();
  }
}
```

### Using Mocks

#### API Mocking

```typescript
import { mockApiResponse, mockApiError } from '../helpers/api-mock';

// Mock successful API response
await mockApiResponse(page, '/api/endpoint', {
  data: 'value'
});

// Mock API error
await mockApiError(page, '/api/endpoint', 500, 'Error message');
```

#### Wallet Mocking

```typescript
import { mockWalletConnection, mockWalletPayment } from '../helpers/wallet-mock';

// Mock wallet connection
await mockWalletConnection(page, {
  publicKey: 'TestPublicKey123',
  connected: true
});

// Mock wallet payment
await mockWalletPayment(page, {
  signature: 'tx-signature-123',
  amount: 100000,
  success: true
});
```

### Test Structure

```typescript
import { test, expect } from '@playwright/test';
import { ExamplePage } from '../pages/example.page';

test.describe('Feature Name', () => {
  let examplePage: ExamplePage;
  
  test.beforeEach(async ({ page }) => {
    examplePage = new ExamplePage(page);
    // Setup mocks and navigation
    await examplePage.goto();
  });
  
  test('should do something', async ({ page }) => {
    // Arrange
    // Act
    // Assert
    await expect(examplePage.submitButton).toBeVisible();
  });
});
```

## CI/CD Integration

### GitHub Actions

Tests run automatically on:
- Push to `main` or `develop` branches
- Pull requests
- Nightly schedule (2 AM UTC)
- Manual workflow dispatch

### Workflow Features

- **Parallel Execution**: Tests run across 3 browsers × 4 shards = 12 parallel jobs
- **Artifact Upload**: Test reports, videos, and traces uploaded on failure
- **Report Merging**: All shard results merged into single report
- **PR Comments**: Automatic test result comments on pull requests

### Configuration

See `.github/workflows/e2e-tests.yml` for full configuration.

### Environment Variables

```bash
# CI environment
CI=true

# Base URL for tests
BASE_URL=http://localhost:3000

# API URL
NEXT_PUBLIC_API_URL=http://localhost:8080

# Solana network
NEXT_PUBLIC_SOLANA_NETWORK=devnet
```

## Debugging

### Visual Debugging

```bash
# Run tests in UI mode (best for debugging)
npm run test:e2e:ui

# Run tests in headed mode
npm run test:e2e:headed

# Run tests in debug mode (step through)
npm run test:e2e:debug
```

### Viewing Reports

```bash
# Open HTML report
npm run test:e2e:report

# Or manually
npx playwright show-report
```

### Viewing Traces

Traces are automatically captured on first retry and in CI:

```bash
# View trace file
npx playwright show-trace test-results/trace.zip
```

### Screenshots and Videos

- **Screenshots**: Captured on test failure
- **Videos**: Recorded for failed tests
- Location: `test-results/` directory

### Common Issues

#### 1. Tests Timing Out

```typescript
// Increase timeout for specific test
test('slow test', async ({ page }) => {
  test.setTimeout(60000); // 60 seconds
  // test code
});
```

#### 2. Flaky Tests

```typescript
// Use auto-waiting
await expect(locator).toBeVisible();

// Add explicit waits when needed
await page.waitForLoadState('networkidle');
```

#### 3. Selector Issues

```typescript
// Use data-testid attributes (preferred)
page.locator('[data-testid="submit-btn"]')

// Use role-based selectors
page.getByRole('button', { name: 'Submit' })

// Use text content
page.getByText('Submit')
```

## Best Practices

### 1. Use Data Test IDs

Always add `data-testid` attributes to elements:

```tsx
<button data-testid="submit-btn">Submit</button>
```

### 2. Avoid Hard-Coded Waits

```typescript
// ❌ Bad
await page.waitForTimeout(5000);

// ✅ Good
await expect(element).toBeVisible();
await page.waitForLoadState('networkidle');
```

### 3. Mock External Dependencies

Always mock:
- API calls
- Wallet connections
- Blockchain transactions
- Third-party services

### 4. Keep Tests Independent

Each test should:
- Set up its own data
- Clean up after itself
- Not depend on other tests

### 5. Use Page Object Models

- Encapsulate page logic
- Improve maintainability
- Reduce code duplication

### 6. Write Descriptive Test Names

```typescript
// ❌ Bad
test('test 1', async ({ page }) => {});

// ✅ Good
test('should display error when email is invalid', async ({ page }) => {});
```

### 7. Group Related Tests

```typescript
test.describe('User Registration', () => {
  test.describe('Email Validation', () => {
    test('should accept valid email', async ({ page }) => {});
    test('should reject invalid email', async ({ page }) => {});
  });
});
```

### 8. Use Fixtures for Common Setup

```typescript
// fixtures/auth.ts
export const authenticatedUser = test.extend({
  page: async ({ page }, use) => {
    // Setup authentication
    await use(page);
    // Cleanup
  }
});
```

## Performance Tips

### 1. Run Tests in Parallel

```bash
# Playwright runs tests in parallel by default
npm run test:e2e
```

### 2. Use Sharding for Large Test Suites

```bash
# Run 1st shard of 4
npx playwright test --shard=1/4

# Run 2nd shard of 4
npx playwright test --shard=2/4
```

### 3. Skip Unnecessary Tests

```typescript
// Skip test
test.skip('not ready yet', async ({ page }) => {});

// Skip conditionally
test('mobile only', async ({ page, isMobile }) => {
  test.skip(!isMobile, 'Desktop only');
});
```

### 4. Use Test Filtering

```bash
# Run tests matching pattern
npx playwright test --grep "registration"

# Skip tests matching pattern
npx playwright test --grep-invert "slow"
```

## Maintenance

### Updating Playwright

```bash
# Update Playwright
npm install -D @playwright/test@latest

# Update browsers
npm run test:e2e:install
```

### Updating Tests

When updating tests:
1. Run tests locally first
2. Check for flakiness
3. Update page objects if UI changes
4. Update mocks if API changes
5. Run full test suite before committing

## Resources

- [Playwright Documentation](https://playwright.dev)
- [Playwright Best Practices](https://playwright.dev/docs/best-practices)
- [Playwright API Reference](https://playwright.dev/docs/api/class-playwright)
- [GitHub Actions Documentation](https://docs.github.com/en/actions)

## Support

For issues or questions:
1. Check this guide
2. Review Playwright documentation
3. Check test reports and traces
4. Ask the team in #testing channel
