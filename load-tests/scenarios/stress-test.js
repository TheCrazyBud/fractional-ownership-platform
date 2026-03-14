// Stress Test Scenario
// Gradually ramps up to 1000+ users to identify system breaking point
// Monitors error rates and response times to validate graceful degradation
// This test pushes the system beyond normal capacity

import { sleep } from 'k6';
import { Counter, Trend, Rate } from 'k6/metrics';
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

// Custom metrics for stress test analysis
const errorCounter = new Counter('stress_errors');
const degradationRate = new Rate('degradation_rate');
const breakingPointUsers = new Trend('breaking_point_users');

// Test configuration - gradual ramp up to identify breaking point
export const options = {
  stages: [
    { duration: '2m', target: 100 },    // Ramp to 100 users (baseline)
    { duration: '2m', target: 100 },    // Hold at 100 users
    { duration: '3m', target: 300 },    // Ramp to 300 users
    { duration: '3m', target: 300 },    // Hold at 300 users
    { duration: '3m', target: 500 },    // Ramp to 500 users
    { duration: '3m', target: 500 },    // Hold at 500 users
    { duration: '5m', target: 750 },    // Ramp to 750 users
    { duration: '5m', target: 750 },    // Hold at 750 users
    { duration: '5m', target: 1000 },   // Ramp to 1000 users
    { duration: '10m', target: 1000 },  // Hold at 1000 users
    { duration: '5m', target: 1250 },   // Push beyond 1000
    { duration: '5m', target: 1250 },   // Hold at 1250 users
    { duration: '5m', target: 1500 },   // Continue pushing
    { duration: '5m', target: 1500 },   // Hold at 1500 users
    { duration: '5m', target: 0 },      // Ramp down
  ],
  thresholds: {
    // Very relaxed thresholds - we expect degradation
    http_req_duration: ['p(95)<10000'], // 95% < 10s (very relaxed)
    http_req_failed: ['rate<0.10'],     // Less than 10% failure rate
    checks: ['rate>0.70'],              // More than 70% of checks pass
    iteration_duration: ['p(95)<30000'], // 95% of iterations < 30s
    
    // Custom stress test metrics
    stress_errors: ['count<1000'],      // Track total errors
    degradation_rate: ['rate<0.30'],    // Track degradation rate
  },
  tags: {
    test_type: 'stress_test',
  },
};

// Setup function - runs once per VU
export function setup() {
  console.log('Starting stress test...');
  console.log('Gradually ramping up to 1500+ users to identify breaking point');
  console.log(`Base URL: ${config.baseUrl}`);
  console.log('Monitoring for:');
  console.log('  - Response time degradation');
  console.log('  - Error rate increases');
  console.log('  - System breaking point');
  console.log('  - Graceful degradation behavior');
  
  return {
    startTime: Date.now(),
    errorThreshold: 0.05, // 5% error rate threshold
    responseTimeThreshold: 5000, // 5s response time threshold
  };
}

// Main test function - runs repeatedly for each VU
export default function (data) {
  const startTime = Date.now();
  
  // Determine user behavior for this iteration
  const behavior = generateUserBehavior();
  
  let success = true;
  let responseTime = 0;
  
  try {
    switch (behavior) {
      case 'browse':
        responseTime = browseBehavior();
        break;
      case 'invest':
        responseTime = investBehavior();
        break;
      case 'portfolio':
        responseTime = portfolioBehavior();
        break;
    }
  } catch (error) {
    success = false;
    errorCounter.add(1);
    console.error(`Error in ${behavior} behavior: ${error.message}`);
  }
  
  // Track degradation
  if (!success || responseTime > data.responseTimeThreshold) {
    degradationRate.add(1);
  } else {
    degradationRate.add(0);
  }
  
  // Shorter think time for stress test (aggressive load)
  sleep(randomThinkTime() * 0.5); // 50% faster than normal
}

// Browse behavior (70% of users)
function browseBehavior() {
  const startTime = Date.now();
  
  // List assets
  const listResponse = get(getEndpoint('listAssets'));
  
  // Track errors but don't fail the test
  if (listResponse.status !== 200) {
    errorCounter.add(1);
    console.log(`List assets failed with status ${listResponse.status}`);
  }
  
  sleep(randomDelay(0.5, 1.5)); // Shorter delays for stress
  
  // Parse asset list and get random asset
  try {
    const assets = JSON.parse(listResponse.body);
    if (assets && assets.length > 0) {
      const randomAsset = assets[Math.floor(Math.random() * Math.min(assets.length, 10))];
      
      // View asset details
      const detailResponse = get(getEndpoint('getAsset', { id: randomAsset.id }));
      
      if (detailResponse.status !== 200) {
        errorCounter.add(1);
        console.log(`Get asset details failed with status ${detailResponse.status}`);
      }
      
      sleep(randomDelay(0.5, 2));
    }
  } catch (error) {
    errorCounter.add(1);
    console.log(`Error parsing assets: ${error.message}`);
  }
  
  // Search assets
  const searchQuery = generateSearchQuery();
  const searchUrl = `${getEndpoint('searchAssets')}?query=${searchQuery.query}&minPrice=${searchQuery.minPrice}&maxPrice=${searchQuery.maxPrice}`;
  const searchResponse = get(searchUrl);
  
  if (searchResponse.status !== 200) {
    errorCounter.add(1);
    console.log(`Search assets failed with status ${searchResponse.status}`);
  }
  
  sleep(randomDelay(0.5, 1.5));
  
  // View market orders (order book)
  const orderBookResponse = get(getEndpoint('getOrderBook'));
  
  if (orderBookResponse.status !== 200) {
    errorCounter.add(1);
    console.log(`Get order book failed with status ${orderBookResponse.status}`);
  }
  
  return Date.now() - startTime;
}

// Invest behavior (20% of users)
function investBehavior() {
  const startTime = Date.now();
  
  // First, browse to find an asset
  const listResponse = get(getEndpoint('listAssets'));
  
  if (listResponse.status !== 200) {
    errorCounter.add(1);
    console.log(`List assets (invest flow) failed with status ${listResponse.status}`);
    return Date.now() - startTime;
  }
  
  sleep(randomDelay(0.5, 1));
  
  try {
    const assets = JSON.parse(listResponse.body);
    if (!assets || assets.length === 0) {
      return Date.now() - startTime;
    }
    
    const randomAsset = assets[Math.floor(Math.random() * Math.min(assets.length, 10))];
    
    // View asset details
    const detailResponse = get(getEndpoint('getAsset', { id: randomAsset.id }));
    
    if (detailResponse.status !== 200) {
      errorCounter.add(1);
      console.log(`Get asset details (invest flow) failed with status ${detailResponse.status}`);
    }
    
    sleep(randomDelay(0.5, 2));
    
    // Create investment (simulated - may fail due to auth)
    const investment = generateInvestment(randomAsset.id);
    const investResponse = post(getEndpoint('createInvestment'), investment);
    
    // Accept 201, 401, 403 as valid; anything else is an error
    const validStatuses = [201, 401, 403];
    if (!validStatuses.includes(investResponse.status)) {
      errorCounter.add(1);
      console.log(`Create investment failed with unexpected status ${investResponse.status}`);
    }
    
    sleep(randomDelay(0.5, 1));
  } catch (error) {
    errorCounter.add(1);
    console.log(`Error in invest behavior: ${error.message}`);
  }
  
  return Date.now() - startTime;
}

// Portfolio behavior (10% of users)
function portfolioBehavior() {
  const startTime = Date.now();
  
  // Get portfolio (may fail due to auth)
  const portfolioResponse = get(getEndpoint('getPortfolio'));
  
  // Accept 200, 401, 403 as valid; anything else is an error
  const validStatuses = [200, 401, 403];
  if (!validStatuses.includes(portfolioResponse.status)) {
    errorCounter.add(1);
    console.log(`Get portfolio failed with unexpected status ${portfolioResponse.status}`);
  }
  
  sleep(randomDelay(0.5, 1.5));
  
  // Get portfolio value
  const valueResponse = get(getEndpoint('getPortfolioValue'));
  
  if (!validStatuses.includes(valueResponse.status)) {
    errorCounter.add(1);
    console.log(`Get portfolio value failed with unexpected status ${valueResponse.status}`);
  }
  
  sleep(randomDelay(0.5, 1));
  
  // Get investments
  const investmentsResponse = get(getEndpoint('getInvestments'));
  
  if (!validStatuses.includes(investmentsResponse.status)) {
    errorCounter.add(1);
    console.log(`Get investments failed with unexpected status ${investmentsResponse.status}`);
  }
  
  return Date.now() - startTime;
}

// Teardown function - runs once at the end
export function teardown(data) {
  const duration = (Date.now() - data.startTime) / 1000;
  console.log('\n========================================');
  console.log('STRESS TEST COMPLETED');
  console.log('========================================');
  console.log(`Total duration: ${duration} seconds`);
  console.log('\nTest Summary:');
  console.log('  - Ramped from 0 to 1500+ concurrent users');
  console.log('  - Identified system behavior under extreme load');
  console.log('  - Monitored error rates and response times');
  console.log('\nNext Steps:');
  console.log('  1. Review k6 HTML report for detailed metrics');
  console.log('  2. Identify the breaking point (where error rate exceeded 5%)');
  console.log('  3. Analyze response time degradation patterns');
  console.log('  4. Check for graceful degradation vs. catastrophic failure');
  console.log('  5. Review server logs for errors and bottlenecks');
  console.log('  6. Document findings in stress test results');
  console.log('========================================\n');
}
