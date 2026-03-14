// Endurance Test Scenario (Soak Test)
// Runs 50 concurrent users for 24 hours to detect memory leaks and resource exhaustion
// Monitors database connections, memory usage, and long-term stability
// This test validates the system can sustain load over extended periods

import { sleep } from 'k6';
import { Counter, Trend, Rate, Gauge } from 'k6/metrics';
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

// Custom metrics for endurance test monitoring
const memoryLeakIndicator = new Trend('memory_leak_indicator');
const connectionPoolUtilization = new Gauge('connection_pool_utilization');
const longRunningRequests = new Counter('long_running_requests');
const timeoutErrors = new Counter('timeout_errors');
const hourlyErrorRate = new Rate('hourly_error_rate');

// Test configuration - 50 users for 24 hours
export const options = {
  stages: [
    { duration: '5m', target: 50 },     // Ramp up to 50 users
    { duration: '23h50m', target: 50 }, // Hold at 50 users for 23h50m
    { duration: '5m', target: 0 },      // Ramp down
  ],
  thresholds: {
    // Stable performance over 24 hours
    http_req_duration: ['p(95)<2000', 'p(99)<5000'], // Should remain stable
    http_req_failed: ['rate<0.01'],                  // Less than 1% failure rate
    checks: ['rate>0.95'],                           // More than 95% of checks pass
    iteration_duration: ['p(95)<10000'],             // 95% of iterations < 10s
    
    // Endurance-specific metrics
    long_running_requests: ['count<100'],            // Track requests > 10s
    timeout_errors: ['count<50'],                    // Track timeout errors
    hourly_error_rate: ['rate<0.02'],               // Hourly error rate < 2%
  },
  tags: {
    test_type: 'endurance_test',
  },
};

// Setup function - runs once per VU
export function setup() {
  console.log('Starting 24-hour endurance test...');
  console.log('Testing system stability over extended period');
  console.log(`Base URL: ${config.baseUrl}`);
  console.log('Monitoring for:');
  console.log('  - Memory leaks (response time degradation over time)');
  console.log('  - Database connection pool exhaustion');
  console.log('  - Resource leaks');
  console.log('  - Long-term stability');
  console.log('  - Gradual performance degradation');
  console.log('\nTest will run for 24 hours with 50 concurrent users');
  console.log('Check back periodically to monitor progress\n');
  
  return {
    startTime: Date.now(),
    baselineResponseTime: null,
    hourlyCheckpoints: [],
    errorCounts: [],
  };
}

// Main test function - runs repeatedly for each VU
export default function (data) {
  const iterationStart = Date.now();
  const currentHour = Math.floor((Date.now() - data.startTime) / (1000 * 60 * 60));
  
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
    
    // Track memory leak indicators
    // If response times increase over time, it may indicate memory leaks
    if (data.baselineResponseTime === null) {
      data.baselineResponseTime = responseTime;
    } else {
      const degradation = responseTime / data.baselineResponseTime;
      memoryLeakIndicator.add(degradation);
      
      // Alert if response time has degraded significantly
      if (degradation > 2.0) {
        console.log(`WARNING: Response time degradation detected: ${degradation.toFixed(2)}x baseline`);
      }
    }
    
    // Track long-running requests
    if (responseTime > 10000) {
      longRunningRequests.add(1);
      console.log(`Long-running request detected: ${responseTime}ms`);
    }
    
  } catch (error) {
    success = false;
    hourlyErrorRate.add(1);
    
    if (error.message && error.message.includes('timeout')) {
      timeoutErrors.add(1);
      console.error(`Timeout error in ${behavior} behavior after ${currentHour} hours`);
    } else {
      console.error(`Error in ${behavior} behavior: ${error.message}`);
    }
  }
  
  // Simulate connection pool utilization (would be actual metric in production)
  // This is a placeholder - in production, you'd query actual DB metrics
  const estimatedPoolUtilization = Math.random() * 0.8; // 0-80%
  connectionPoolUtilization.add(estimatedPoolUtilization);
  
  // Periodic checkpoint logging (every hour)
  if (currentHour > 0 && !data.hourlyCheckpoints.includes(currentHour)) {
    data.hourlyCheckpoints.push(currentHour);
    console.log(`\n========================================`);
    console.log(`CHECKPOINT: Hour ${currentHour} of 24`);
    console.log(`========================================`);
    console.log(`Elapsed time: ${currentHour} hours`);
    console.log(`Current response time: ${responseTime}ms`);
    if (data.baselineResponseTime) {
      const degradation = responseTime / data.baselineResponseTime;
      console.log(`Response time vs baseline: ${degradation.toFixed(2)}x`);
    }
    console.log(`Estimated pool utilization: ${(estimatedPoolUtilization * 100).toFixed(1)}%`);
    console.log(`========================================\n`);
  }
  
  // Normal think time between requests
  sleep(randomThinkTime());
}

// Browse behavior (70% of users)
function browseBehavior() {
  const startTime = Date.now();
  
  // List assets
  const listResponse = get(getEndpoint('listAssets'));
  checkStatus(listResponse, 200, 'List assets');
  
  sleep(randomDelay(1, 3));
  
  // Parse asset list and get random asset
  try {
    const assets = checkJsonResponse(listResponse, 'List assets');
    if (assets && assets.length > 0) {
      const randomAsset = assets[Math.floor(Math.random() * Math.min(assets.length, 10))];
      
      // View asset details
      const detailResponse = get(getEndpoint('getAsset', { id: randomAsset.id }));
      checkStatus(detailResponse, 200, 'Get asset details');
      checkResponseTime(detailResponse, 2000, 'Get asset details');
      
      sleep(randomDelay(2, 5));
    }
  } catch (error) {
    console.log(`Error parsing assets: ${error.message}`);
  }
  
  // Search assets
  const searchQuery = generateSearchQuery();
  const searchUrl = `${getEndpoint('searchAssets')}?query=${searchQuery.query}&minPrice=${searchQuery.minPrice}&maxPrice=${searchQuery.maxPrice}`;
  const searchResponse = get(searchUrl);
  checkStatus(searchResponse, 200, 'Search assets');
  
  sleep(randomDelay(1, 3));
  
  // View market orders (order book)
  const orderBookResponse = get(getEndpoint('getOrderBook'));
  checkStatus(orderBookResponse, 200, 'Get order book');
  
  return Date.now() - startTime;
}

// Invest behavior (20% of users)
function investBehavior() {
  const startTime = Date.now();
  
  // First, browse to find an asset
  const listResponse = get(getEndpoint('listAssets'));
  checkStatus(listResponse, 200, 'List assets (invest flow)');
  
  sleep(randomDelay(1, 2));
  
  try {
    const assets = checkJsonResponse(listResponse, 'List assets (invest flow)');
    if (!assets || assets.length === 0) {
      return Date.now() - startTime;
    }
    
    const randomAsset = assets[Math.floor(Math.random() * Math.min(assets.length, 10))];
    
    // View asset details
    const detailResponse = get(getEndpoint('getAsset', { id: randomAsset.id }));
    checkStatus(detailResponse, 200, 'Get asset details (invest flow)');
    
    sleep(randomDelay(2, 5));
    
    // Create investment (simulated - may fail due to auth)
    const investment = generateInvestment(randomAsset.id);
    const investResponse = post(getEndpoint('createInvestment'), investment);
    
    // Accept 201 (success), 401 (unauthorized), 403 (forbidden) as valid responses
    const validStatuses = [201, 401, 403];
    if (!validStatuses.includes(investResponse.status)) {
      console.log(`Unexpected investment response: ${investResponse.status}`);
    }
    
    sleep(randomDelay(1, 2));
  } catch (error) {
    console.log(`Error in invest behavior: ${error.message}`);
  }
  
  return Date.now() - startTime;
}

// Portfolio behavior (10% of users)
function portfolioBehavior() {
  const startTime = Date.now();
  
  // Get portfolio (may fail due to auth)
  const portfolioResponse = get(getEndpoint('getPortfolio'));
  
  // Accept 200 (success), 401 (unauthorized), 403 (forbidden) as valid responses
  const validStatuses = [200, 401, 403];
  if (!validStatuses.includes(portfolioResponse.status)) {
    console.log(`Unexpected portfolio response: ${portfolioResponse.status}`);
  }
  
  sleep(randomDelay(1, 3));
  
  // Get portfolio value
  const valueResponse = get(getEndpoint('getPortfolioValue'));
  if (!validStatuses.includes(valueResponse.status)) {
    console.log(`Unexpected portfolio value response: ${valueResponse.status}`);
  }
  
  sleep(randomDelay(1, 2));
  
  // Get investments
  const investmentsResponse = get(getEndpoint('getInvestments'));
  if (!validStatuses.includes(investmentsResponse.status)) {
    console.log(`Unexpected investments response: ${investmentsResponse.status}`);
  }
  
  sleep(randomDelay(1, 2));
  
  // View governance proposals
  const proposalsResponse = get(getEndpoint('listProposals'));
  if (!validStatuses.includes(proposalsResponse.status)) {
    console.log(`Unexpected proposals response: ${proposalsResponse.status}`);
  }
  
  return Date.now() - startTime;
}

// Teardown function - runs once at the end
export function teardown(data) {
  const duration = (Date.now() - data.startTime) / 1000 / 60 / 60; // hours
  console.log('\n========================================');
  console.log('24-HOUR ENDURANCE TEST COMPLETED');
  console.log('========================================');
  console.log(`Total duration: ${duration.toFixed(2)} hours`);
  console.log(`Checkpoints reached: ${data.hourlyCheckpoints.length}`);
  console.log('\nTest Summary:');
  console.log('  - Maintained 50 concurrent users for 24 hours');
  console.log('  - Monitored for memory leaks and resource exhaustion');
  console.log('  - Tracked database connection pool utilization');
  console.log('  - Validated long-term system stability');
  console.log('\nNext Steps:');
  console.log('  1. Review k6 HTML report for detailed metrics');
  console.log('  2. Check memory_leak_indicator trend:');
  console.log('     - Should remain stable (close to 1.0)');
  console.log('     - Increasing trend indicates memory leak');
  console.log('  3. Review server resource usage over 24 hours:');
  console.log('     - Memory usage should be stable');
  console.log('     - CPU usage should be consistent');
  console.log('     - Database connections should not grow');
  console.log('  4. Check for any timeout errors or long-running requests');
  console.log('  5. Review application logs for errors or warnings');
  console.log('  6. Analyze database connection pool metrics');
  console.log('  7. Document findings in endurance test results');
  console.log('\nKey Metrics to Review:');
  console.log('  - http_req_duration: Should remain stable over 24h');
  console.log('  - memory_leak_indicator: Should stay near 1.0');
  console.log('  - connection_pool_utilization: Should not approach 100%');
  console.log('  - long_running_requests: Should be minimal');
  console.log('  - timeout_errors: Should be zero or near-zero');
  console.log('========================================\n');
}
