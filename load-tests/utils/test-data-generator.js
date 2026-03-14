// Test Data Generator
// Generates realistic test data for load testing

import { randomString, randomIntBetween, randomItem } from 'k6';

// User data generator
export function generateUser() {
  const userId = randomString(10);
  return {
    email: `user-${userId}@loadtest.com`,
    password: 'LoadTest123!',
    firstName: randomItem(['John', 'Jane', 'Bob', 'Alice', 'Charlie', 'Diana']),
    lastName: randomItem(['Smith', 'Johnson', 'Williams', 'Brown', 'Jones', 'Garcia']),
    country: randomItem(['US', 'UK', 'CA', 'AU', 'DE', 'FR']),
    dateOfBirth: '1990-01-01',
  };
}

// Asset search query generator
export function generateSearchQuery() {
  const queries = [
    'luxury villa',
    'beachfront',
    'downtown apartment',
    'mountain cabin',
    'commercial property',
    'vacation home',
    'investment property',
    'rental property',
  ];
  
  return {
    query: randomItem(queries),
    minPrice: randomIntBetween(100000, 500000),
    maxPrice: randomIntBetween(500000, 2000000),
    location: randomItem(['Miami', 'Los Angeles', 'New York', 'San Francisco', 'Seattle']),
  };
}

// Investment data generator
export function generateInvestment(assetId) {
  return {
    assetId: assetId,
    amount: randomIntBetween(1000, 50000),
    fractions: randomIntBetween(1, 100),
    paymentMethod: randomItem(['solana', 'ethereum', 'bitcoin']),
  };
}

// Market order generator
export function generateMarketOrder(assetId, type = 'buy') {
  const baseOrder = {
    assetId: assetId,
    quantity: randomIntBetween(1, 50),
    price: randomIntBetween(5000, 20000),
  };
  
  if (type === 'buy') {
    return {
      ...baseOrder,
      type: 'buy',
      paymentMethod: randomItem(['solana', 'ethereum']),
    };
  } else {
    return {
      ...baseOrder,
      type: 'sell',
      expirationDays: randomIntBetween(7, 90),
    };
  }
}

// Governance vote generator
export function generateVote(proposalId) {
  return {
    proposalId: proposalId,
    vote: randomItem(['for', 'against', 'abstain']),
    votingPower: randomIntBetween(1, 1000),
  };
}

// Portfolio filter generator
export function generatePortfolioFilter() {
  return {
    sortBy: randomItem(['value', 'performance', 'name', 'date']),
    order: randomItem(['asc', 'desc']),
    includeHistory: Math.random() > 0.5,
  };
}

// Pagination parameters generator
export function generatePagination() {
  return {
    page: randomIntBetween(1, 10),
    limit: randomItem([10, 20, 50, 100]),
  };
}

// Random delay generator (for think time)
export function randomDelay(min = 1, max = 5) {
  return randomIntBetween(min, max);
}

// Weighted random choice
export function weightedRandomChoice(choices) {
  // choices is an array of {value, weight} objects
  const totalWeight = choices.reduce((sum, choice) => sum + choice.weight, 0);
  let random = Math.random() * totalWeight;
  
  for (const choice of choices) {
    random -= choice.weight;
    if (random <= 0) {
      return choice.value;
    }
  }
  
  return choices[choices.length - 1].value;
}

// User behavior pattern generator
export function generateUserBehavior() {
  // Weighted distribution of user actions
  return weightedRandomChoice([
    { value: 'browse', weight: 70 },      // 70% browse assets
    { value: 'invest', weight: 20 },      // 20% make investments
    { value: 'portfolio', weight: 10 },   // 10% check portfolio
  ]);
}

// Generate realistic email
export function generateEmail(prefix = 'user') {
  const domains = ['gmail.com', 'yahoo.com', 'outlook.com', 'test.com'];
  const timestamp = Date.now();
  const random = randomString(6);
  return `${prefix}-${timestamp}-${random}@${randomItem(domains)}`;
}

// Generate realistic wallet address
export function generateWalletAddress(chain = 'solana') {
  const chars = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789';
  let address = '';
  
  const length = chain === 'solana' ? 44 : 42;
  
  for (let i = 0; i < length; i++) {
    address += chars.charAt(Math.floor(Math.random() * chars.length));
  }
  
  if (chain === 'ethereum') {
    address = '0x' + address.substring(0, 40);
  }
  
  return address;
}

// Generate test asset data
export function generateAsset() {
  const types = ['residential', 'commercial', 'vacation', 'rental'];
  const locations = ['Miami, FL', 'Los Angeles, CA', 'New York, NY', 'Austin, TX', 'Seattle, WA'];
  
  return {
    name: `${randomItem(['Luxury', 'Modern', 'Classic', 'Premium'])} ${randomItem(['Villa', 'Condo', 'Apartment', 'House'])}`,
    type: randomItem(types),
    location: randomItem(locations),
    totalValue: randomIntBetween(500000, 5000000),
    totalFractions: randomItem([100, 500, 1000, 5000]),
    description: 'Load test asset for performance testing',
  };
}

// Generate batch of test data
export function generateTestDataBatch(count, generator) {
  const batch = [];
  for (let i = 0; i < count; i++) {
    batch.push(generator());
  }
  return batch;
}

// Export all generators
export default {
  generateUser,
  generateSearchQuery,
  generateInvestment,
  generateMarketOrder,
  generateVote,
  generatePortfolioFilter,
  generatePagination,
  randomDelay,
  weightedRandomChoice,
  generateUserBehavior,
  generateEmail,
  generateWalletAddress,
  generateAsset,
  generateTestDataBatch,
};
