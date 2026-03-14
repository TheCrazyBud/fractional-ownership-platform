// Peak Load Test Scenario
// Simulates peak production load with 500 concurrent users for 15 minutes
// User behavior mix: 70% browse, 20% invest, 10% portfolio
// This test validates system performance during high-traffic periods

import { sleep } from 'k6';
import { config, getEndpoint, randomThinkTime } from '../config/test-config.js';
import {
  get,
  post,
  checkStatus,
  checkResponseTime,
  checkJsonResponse,
} from '../utils/http-helpers.js';
import {
  generateSearchQuery,
  generateInvestment,
  generateUserBehavior,
  randomDelay,
} from '../utils/test-data-generator.js';

// Test configuration
export const options = {
  stages: [
    { duration: config.rampUp.peak, target: config.users.peak },      // Ramp up to 500 users over 2 minutes
    { duration: config.duration.peak, target: config.users.peak },    // Stay at 500 users for 15 minutes
    { duration: config.rampDown.peak, target: 0 },                    // Ramp down to 0 users over 2 minutes
  ],
  thresholds: {
    // Relaxed thresholds for peak load
    http_req_duration: ['p(95)<3000', 'p(99)<8000'], // 95% < 3s, 99% < 8s (relaxed from normal)
    http_req_failed: ['rate<0.02'], // Less than 2% failure rate (relaxed from 1%)
    checks: ['rate>0.90'], // More than 90% of checks pass (relaxed from 95%)
    iteration_duration: ['p(95)<15000'], // 95% of iterations < 15s
  },
  tags: {
    test_type: 'peak_load',
  },
};

// Setup function - runs once per VU
export function setup() {
  console.log('Starting peak load test...');
  console.log(`Target: ${config.users.peak} concurrent users`);
  console.log(`Duration: ${config.duration.peak}`);
  console.log(`Base URL: ${config.baseUrl}`);
  console.log('This simulates peak traffic periods (5x normal load)');
  
  return {
    startTime: Date.now(),
  };
}

// Main test function - runs repeatedly for each VU
export default function () {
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
  
  // Shorter think time for peak load (users are more active)
  sleep(randomThinkTime() * 0.7); // 30% faster than normal
}

// Browse behavior (70% of users)
function browseBehavior() {
  // List assets
  const listResponse = get(getEndpoint('listAssets'));
  checkStatus(listResponse, 200, 'list assets');
  checkResponseTime(listResponse, 3000, 'list assets'); // Relaxed threshold
  
  sleep(randomDelay(1, 2)); // Shorter delays during peak
  
  // Parse asset list and get random asset
  const assets = JSON.parse(listResponse.body);
  if (assets && assets.length > 0) {
    const randomAsset = assets[Math.floor(Math.random() * Math.min(assets.length, 10))];
    
    // View asset details
    const detailResponse = get(getEndpoint('getAsset', { id: randomAsset.id }));
    checkStatus(detailResponse, 200, 'get asset details');
    checkResponseTime(detailResponse, 2500, 'get asset details'); // Relaxed threshold
    
    sleep(randomDelay(1, 3)); // Shorter delays
  }
  
  // Search assets
  const searchQuery = generateSearchQuery();
  const searchUrl = `${getEndpoint('searchAssets')}?query=${searchQuery.query}&minPrice=${searchQuery.minPrice}&maxPrice=${searchQuery.maxPrice}`;
  const searchResponse = get(searchUrl);
  checkStatus(searchResponse, 200, 'search assets');
  checkResponseTime(searchResponse, 3000, 'search assets'); // Relaxed threshold
  
  sleep(randomDelay(1, 2));
  
  // View market orders (order book)
  const orderBookResponse = get(getEndpoint('getOrderBook'));
  checkStatus(orderBookResponse, 200, 'get order book');
  checkResponseTime(orderBookResponse, 2500, 'get order book'); // Relaxed threshold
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
  
  sleep(randomDelay(1, 3));
  
  // Create investment (simulated - may fail due to auth)
  const investment = generateInvestment(randomAsset.id);
  const investResponse = post(getEndpoint('createInvestment'), investment);
  
  // Accept both 201 (success) and 401 (unauthorized) as valid responses
  // In real scenario, users would be authenticated
  const validStatuses = [201, 401, 403];
  checkJsonResponse(investResponse, {
    'status is valid': () => validStatuses.includes(investResponse.status),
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
    'status is valid': () => validStatuses.includes(portfolioResponse.status),
  }, 'get portfolio');
  
  sleep(randomDelay(1, 2));
  
  // Get portfolio value
  const valueResponse = get(getEndpoint('getPortfolioValue'));
  checkJsonResponse(valueResponse, {
    'status is valid': () => validStatuses.includes(valueResponse.status),
  }, 'get portfolio value');
  
  sleep(randomDelay(1, 2));
  
  // Get investments
  const investmentsResponse = get(getEndpoint('getInvestments'));
  checkJsonResponse(investmentsResponse, {
    'status is valid': () => validStatuses.includes(investmentsResponse.status),
  }, 'get investments');
}

// Teardown function - runs once at the end
export function teardown(data) {
  const duration = (Date.now() - data.startTime) / 1000;
  console.log(`Peak load test completed in ${duration} seconds`);
  console.log('Review metrics to ensure system handled 5x normal load');
}
