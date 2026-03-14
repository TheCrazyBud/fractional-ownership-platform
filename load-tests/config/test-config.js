// Load Test Configuration
// Centralized configuration for all load test scenarios

export const config = {
  // Base URL for the API
  baseUrl: __ENV.BASE_URL || 'http://localhost:8080',
  
  // Frontend URL
  frontendUrl: __ENV.FRONTEND_URL || 'http://localhost:3000',
  
  // Test duration settings
  duration: {
    normal: '30m',      // Normal load test duration
    peak: '15m',        // Peak load test duration
    stress: '60m',      // Stress test duration
    endurance: '24h',   // Endurance test duration
  },
  
  // Virtual user (VU) settings
  users: {
    normal: 100,        // Normal concurrent users
    peak: 500,          // Peak concurrent users
    stress: 1000,       // Stress test max users
    endurance: 50,      // Endurance test users
  },
  
  // Ramp-up settings
  rampUp: {
    normal: '5m',       // Time to ramp up to normal load
    peak: '2m',         // Time to ramp up to peak load
    stress: '10m',      // Time to ramp up for stress test
    endurance: '5m',    // Time to ramp up for endurance test
  },
  
  // Ramp-down settings
  rampDown: {
    normal: '5m',
    peak: '2m',
    stress: '5m',
    endurance: '5m',
  },
  
  // Think time (pause between requests)
  thinkTime: {
    min: 1,             // Minimum think time in seconds
    max: 5,             // Maximum think time in seconds
  },
  
  // Thresholds for success criteria
  thresholds: {
    // HTTP request duration
    http_req_duration: ['p(95)<2000', 'p(99)<5000'], // 95% < 2s, 99% < 5s
    
    // HTTP request failure rate
    http_req_failed: ['rate<0.01'], // Less than 1% failure rate
    
    // Checks (assertions) pass rate
    checks: ['rate>0.95'], // More than 95% of checks pass
    
    // Iteration duration
    iteration_duration: ['p(95)<10000'], // 95% of iterations < 10s
  },
  
  // API endpoints
  endpoints: {
    // Authentication
    register: '/api/auth/register',
    login: '/api/auth/login',
    logout: '/api/auth/logout',
    
    // Assets
    listAssets: '/api/assets',
    getAsset: '/api/assets/:id',
    searchAssets: '/api/assets/search',
    
    // Investments
    createInvestment: '/api/investments',
    getInvestments: '/api/investments',
    
    // Portfolio
    getPortfolio: '/api/portfolio',
    getPortfolioValue: '/api/portfolio/value',
    
    // Market
    listOrders: '/api/market/orders',
    createOrder: '/api/market/orders',
    getOrderBook: '/api/market/orders/book',
    
    // Governance
    listProposals: '/api/governance/proposals',
    getProposal: '/api/governance/proposals/:id',
    vote: '/api/governance/proposals/:id/vote',
  },
  
  // Test data ranges
  testData: {
    assetCount: 100,        // Number of test assets
    userCount: 1000,        // Number of test users
    proposalCount: 50,      // Number of test proposals
  },
};

// Export helper functions
export function getEndpoint(name, params = {}) {
  let endpoint = config.endpoints[name];
  
  // Replace path parameters
  Object.keys(params).forEach(key => {
    endpoint = endpoint.replace(`:${key}`, params[key]);
  });
  
  return `${config.baseUrl}${endpoint}`;
}

export function randomThinkTime() {
  const min = config.thinkTime.min;
  const max = config.thinkTime.max;
  return Math.random() * (max - min) + min;
}

export function getRandomAssetId() {
  return `asset-${Math.floor(Math.random() * config.testData.assetCount) + 1}`;
}

export function getRandomUserId() {
  return `user-${Math.floor(Math.random() * config.testData.userCount) + 1}`;
}

export function getRandomProposalId() {
  return `proposal-${Math.floor(Math.random() * config.testData.proposalCount) + 1}`;
}
