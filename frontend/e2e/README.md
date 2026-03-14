# E2E Testing with Playwright

This directory contains end-to-end tests for the co-ownership marketplace frontend.

## Setup

1. Install dependencies:
```bash
npm install
npx playwright install
```

2. Start the development server (in another terminal):
```bash
npm run dev
```

3. Run tests:
```bash
npm run test:e2e
```

## Test Structure

```
e2e/
├── fixtures/          # Test data and fixtures
│   └── test-data.ts   # Reusable test data
├── helpers/           # Test utilities
│   ├── wallet-mock.ts # Wallet mocking utilities
│   └── api-mock.ts    # API mocking utilities
├── registration/      # Registration and KYC tests
├── purchase/          # Multi-chain purchase tests
├── governance/        # Governance voting tests
└── market/            # Secondary market tests
```

## Running Tests

### All tests
```bash
npm run test:e2e
```

### Specific test file
```bash
npx playwright test e2e/registration/kyc-flow.spec.ts
```

### With UI mode (interactive)
```bash
npm run test:e2e:ui
```

### In headed mode (see browser)
```bash
npm run test:e2e:headed
```

### Debug mode
```bash
npm run test:e2e:debug
```

### View test report
```bash
npm run test:e2e:report
```

## Test Configuration

- **Base URL**: http://localhost:3000 (configurable via BASE_URL env var)
- **Browsers**: Chromium, Firefox, WebKit, Mobile Chrome, Mobile Safari
- **Screenshots**: Captured on failure
- **Videos**: Retained on failure
- **Traces**: Captured on first retry

## Mocking

### Wallet Mocking
Tests use mocked wallet providers to avoid requiring actual browser extensions:
- Solana (Phantom)
- Ethereum (MetaMask)
- Bitcoin (Xverse)

### API Mocking
Backend API calls can be mocked for isolated frontend testing:
- KYC verification status
- Accreditation status
- Payment confirmations
- Asset listings
- Proposals

## CI/CD Integration

Tests are configured to run in CI with:
- 2 retries on failure
- Single worker for stability
- HTML, JSON, and JUnit reporters
- Screenshot and video capture on failure

## Best Practices

1. Use page object model for reusable page interactions
2. Use test fixtures for consistent test data
3. Mock external dependencies (wallets, APIs) when appropriate
4. Use descriptive test names
5. Keep tests independent and isolated
6. Clean up test data after each test
7. Use appropriate waits (avoid hard-coded timeouts)
8. Test critical user flows end-to-end
9. Test error scenarios and edge cases
10. Keep tests maintainable and readable
