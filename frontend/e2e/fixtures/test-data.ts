/**
 * Test data fixtures for E2E tests
 */

export const testUsers = {
  newUser: {
    email: 'test.user@example.com',
    walletAddress: '0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb',
    solanaAddress: 'DYw8jCTfwHNRJhhmFcbXvVDTqWMEVFBX6ZKUmG5CNSKK',
  },
  accreditedUser: {
    email: 'accredited@example.com',
    walletAddress: '0x8626f6940E2eb28930eFb4CeF49B2d1F2C9C1199',
    solanaAddress: 'GrDMoeqMLFjeXQ24H56S1RLgT4R76jsuWCd6SvXyGPQ5',
    income: 250000,
    netWorth: 1500000,
  },
};

export const testAssets = {
  luxuryVilla: {
    name: 'Luxury Villa in Malibu',
    description: 'Beachfront property with ocean views',
    totalValue: 5000000,
    fractionCount: 100,
    pricePerFraction: 50000,
  },
  commercialProperty: {
    name: 'Downtown Office Building',
    description: 'Prime commercial real estate',
    totalValue: 10000000,
    fractionCount: 200,
    pricePerFraction: 50000,
  },
};

export const testProposals = {
  maintenanceProposal: {
    title: 'Annual Maintenance Budget',
    description: 'Approve $50,000 for annual property maintenance',
    votingPeriodDays: 7,
  },
  renovationProposal: {
    title: 'Kitchen Renovation',
    description: 'Modernize kitchen with new appliances',
    votingPeriodDays: 14,
  },
};

export const mockWalletAddresses = {
  solana: [
    'DYw8jCTfwHNRJhhmFcbXvVDTqWMEVFBX6ZKUmG5CNSKK',
    'GrDMoeqMLFjeXQ24H56S1RLgT4R76jsuWCd6SvXyGPQ5',
    '7xKXtg2CW87d97TXJSDpbD5jBkheTqA83TZRuJosgAsU',
  ],
  ethereum: [
    '0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb',
    '0x8626f6940E2eb28930eFb4CeF49B2d1F2C9C1199',
    '0xdD2FD4581271e230360230F9337D5c0430Bf44C0',
  ],
};
