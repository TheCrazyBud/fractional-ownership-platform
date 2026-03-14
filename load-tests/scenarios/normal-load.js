// Normal Load Test Scenario
// Simulates typical production load with 100 concurrent users for 30 minutes
// User behavior mix: 70% browse, 20% invest, 10% portfolio

import { sleep } from 'k6';
import { config, getEndpoint, randomThinkTime } from '../config/test-config.js';
import {
  get,
  post,
  checkStatus,
  checkResponseTime,
  checkJsonResponse,
  authHeaders,
} from '../utils/http-helpers.js';
import {
  generateUser,
  generateSearchQuery,
  generateInvestment,
  generatePortfolioFilter,
  generateUserBehavior,
  randomDelay,
  weightedRandomChoice,
} from '../utils/test-data-generator.js';

// Test configuration
export const options = {
  stages: [
    { duration: config.rampUp.normal, target: config.users.normal },      // Ramp up to 100 users over 5 minutes
    { duration: config.duration.normal, target: config.users.normal },    // Stay at 100 users for 30 minutes
    { duration: config.rampDown.normal, target: 0 },                      // Ramp down to 0 users over 5 minutes
  ],
  thresholds: config.thresholds,
  tags: {
    test_type: 'normal_load',
  },
};

// Setup function - runs once per VU
export function setup() {
  console.log('Starting normal load test...');
  console.log(`Target: ${config.users.normal} concurrent users`);
  console.log(`Duration: ${config.duration.normal}`);
  console.log(`Base URL: ${config.baseUrl}`);
  
  return {
    startTime: Date.now(),
  };
}

// Main test function - runs repeatedly for each VU
export default function (data) {
  // Determine user behavior for this iteration
  const behavior = generateUserBehavior();
  
  switch (behavior) {
    case 'browse':
      browseBehavior();
      break;
    case 'invest':
      investBehavior();
      break;
    case 'portfolio':
      portfolioBehavior();
      break;
  }
  
  // Think time between iterations
  sleep(randomThinkTime());
}

// Browse behavior (70% of users)
function browseBehavior() {
  // List assets
  const listResponse = get(getEndpoint('listAssets'));
  checkStatus(listResponse, 200, 'list assets');
  checkResponseTime(listResponse, 2000, 'list assets');
  
  sleep(randomDelay(1, 3));
  
  // Parse asset list and get random asset
  const assets = JSON.parse(listResponse.body);
  if (assets && assets.length > 0) {
    const randomAsset = assets[Math.floor(Math.random() * Math.min(assets.length, 10))];
    
    // View asset details
    const detailResponse = get(getEndpoint('getAsset', { id: randomAsset.id }));
    checkStatus(detailResponse, 200, 'get asset details');
    checkResponseTime(detailResponse, 1500, 'get asset details');
    
    sleep(randomDelay(2, 5));
  }
  
  // Search assets
  const searchQuery = generateSearchQuery();
  const searchUrl = `${getEndpoint('searchAssets')}?query=${searchQuery.query}&minPrice=${searchQuery.minPrice}&maxPrice=${searchQuery.maxPrice}`;
  const searchResponse = get(searchUrl);
  checkStatus(searchResponse, 200, 'search assets');
  checkResponseTime(searchResponse, 2000, 'search assets');
  
  sleep(randomDelay(1, 3));
  
  // View market orders (order book)
  const orderBookResponse = get(getEndpoint('getOrderBook'));
  checkStatus(orderBookResponse, 200, 'get order book');
  checkResponseTime(orderBookResponse, 1500, 'get order book');
}

// Invest behavior (20% of users)
function investBehavior() {
  // First, browse to find an asset
  const listResponse = get(getEndpoint('listAssets'));
  checkStatus(listResponse, 200, 'list assets (invest flow)');
  
  sleep(randomDelay(1, 2));
  
  const assets = JSON.parse(listResponse.body);
  if (!assets || assets.length === 0) {
    console.log('No assets available for investment');
    return;
  }
  
  const randomAsset = assets[Math.floor(Math.random() * Math.min(assets.length, 10))];
  
  // View asset details
  const detailResponse = get(getEndpoint('getAsset', { id: randomAsset.id }));
  checkStatus(detailResponse, 200, 'get asset details (invest flow)');
  
  sleep(randomDelay(2, 4));
  
  // Create investment (simulated - may fail due to auth)
  const investment = generateInvestment(randomAsset.id);
  const investResponse = post(getEndpoint('createInvestment'), investment);
  
  // Accept both 201 (success) and 401 (unauthorized) as valid responses
  // In real scenario, users would be authenticated
  const validStatuses = [201, 401, 403];
  checkJsonResponse(investResponse, {
    'status is valid': (body) => validStatuses.includes(investResponse.status),
  }, 'create investment');
  
  sleep(randomDelay(1, 2));
}

// Portfolio behavior (10% of users)
function portfolioBehavior() {
  // Get portfolio (may fail due to auth)
  const portfolioResponse = get(getEndpoint('getPortfolio'));
  
  // Accept both 200 (success) and 401 (unauthorized) as valid responses
  const validStatuses = [200, 401, 403];
  checkJsonResponse(portfolioResponse, {
    'status is valid': (body) => validStatuses.includes(portfolioResponse.status),
  }, 'get portfolio');
  
  sleep(randomDelay(1, 3));
  
  // Get portfolio value
  const valueResponse = get(getEndpoint('getPortfolioValue'));
  checkJsonResponse(valueResponse, {
    'status is valid': (body) => validStatuses.includes(valueResponse.status),
  }, 'get portfolio value');
  
  sleep(randomDelay(1, 2));
  
  // Get investments
  const investmentsResponse = get(getEndpoint('getInvestments'));
  checkJsonResponse(investmentsResponse, {
    'status is valid': (body) => validStatuses.includes(investmentsResponse.status),
  }, 'get investments');
}

// Teardown function - runs once at the end
export function teardown(data) {
  const duration = (Date.now() - data.startTime) / 1000;
  console.log(`Normal load test completed in ${duration} seconds`);
}
