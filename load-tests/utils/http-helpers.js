// HTTP Helper Functions
// Common HTTP utilities for load testing

import http from 'k6/http';
import { check, sleep } from 'k6';
import { Rate, Trend } from 'k6/metrics';

// Custom metrics
export const errorRate = new Rate('errors');
export const apiDuration = new Trend('api_duration');

// Default headers
export const defaultHeaders = {
  'Content-Type': 'application/json',
  'Accept': 'application/json',
};

// Create authenticated headers
export function authHeaders(token) {
  return {
    ...defaultHeaders,
    'Authorization': `Bearer ${token}`,
  };
}

// Make GET request with error handling
export function get(url, params = {}) {
  const response = http.get(url, params);
  
  // Track metrics
  errorRate.add(response.status >= 400);
  apiDuration.add(response.timings.duration);
  
  return response;
}

// Make POST request with error handling
export function post(url, body, params = {}) {
  const response = http.post(url, JSON.stringify(body), {
    ...params,
    headers: {
      ...defaultHeaders,
      ...params.headers,
    },
  });
  
  // Track metrics
  errorRate.add(response.status >= 400);
  apiDuration.add(response.timings.duration);
  
  return response;
}

// Make PUT request with error handling
export function put(url, body, params = {}) {
  const response = http.put(url, JSON.stringify(body), {
    ...params,
    headers: {
      ...defaultHeaders,
      ...params.headers,
    },
  });
  
  // Track metrics
  errorRate.add(response.status >= 400);
  apiDuration.add(response.timings.duration);
  
  return response;
}

// Make DELETE request with error handling
export function del(url, params = {}) {
  const response = http.del(url, null, params);
  
  // Track metrics
  errorRate.add(response.status >= 400);
  apiDuration.add(response.timings.duration);
  
  return response;
}

// Check response status
export function checkStatus(response, expectedStatus = 200, name = 'request') {
  return check(response, {
    [`${name}: status is ${expectedStatus}`]: (r) => r.status === expectedStatus,
  });
}

// Check response time
export function checkResponseTime(response, maxTime = 2000, name = 'request') {
  return check(response, {
    [`${name}: response time < ${maxTime}ms`]: (r) => r.timings.duration < maxTime,
  });
}

// Check response body contains
export function checkBodyContains(response, text, name = 'request') {
  return check(response, {
    [`${name}: body contains "${text}"`]: (r) => r.body.includes(text),
  });
}

// Check JSON response
export function checkJsonResponse(response, checks, name = 'request') {
  try {
    const body = JSON.parse(response.body);
    const results = {};
    
    Object.keys(checks).forEach(key => {
      results[`${name}: ${key}`] = checks[key](body);
    });
    
    return check(response, results);
  } catch (e) {
    return check(response, {
      [`${name}: valid JSON`]: false,
    });
  }
}

// Batch requests
export function batch(requests) {
  const responses = http.batch(requests);
  
  // Track metrics for all requests
  responses.forEach(response => {
    errorRate.add(response.status >= 400);
    apiDuration.add(response.timings.duration);
  });
  
  return responses;
}

// Retry logic
export function retryRequest(requestFn, maxRetries = 3, delayMs = 1000) {
  let lastError;
  
  for (let i = 0; i < maxRetries; i++) {
    try {
      const response = requestFn();
      
      if (response.status < 500) {
        return response;
      }
      
      lastError = response;
    } catch (e) {
      lastError = e;
    }
    
    if (i < maxRetries - 1) {
      sleep(delayMs / 1000);
    }
  }
  
  return lastError;
}

// Parse JSON safely
export function parseJson(response) {
  try {
    return JSON.parse(response.body);
  } catch (e) {
    console.error('Failed to parse JSON:', e);
    return null;
  }
}

// Log request details
export function logRequest(response, name = 'request') {
  console.log(`[${name}] Status: ${response.status}, Duration: ${response.timings.duration}ms`);
}

// Check multiple conditions
export function checkAll(response, conditions) {
  const results = {};
  
  conditions.forEach((condition, index) => {
    results[condition.name || `check_${index}`] = condition.fn(response);
  });
  
  return check(response, results);
}

// Common check patterns
export const commonChecks = {
  success: (response) => ({
    'status is 200': (r) => r.status === 200,
    'response time < 2s': (r) => r.timings.duration < 2000,
    'has body': (r) => r.body && r.body.length > 0,
  }),
  
  created: (response) => ({
    'status is 201': (r) => r.status === 201,
    'response time < 2s': (r) => r.timings.duration < 2000,
    'has id': (r) => {
      try {
        const body = JSON.parse(r.body);
        return body.id !== undefined;
      } catch {
        return false;
      }
    },
  }),
  
  unauthorized: (response) => ({
    'status is 401': (r) => r.status === 401,
  }),
  
  notFound: (response) => ({
    'status is 404': (r) => r.status === 404,
  }),
};

// Apply common checks
export function applyCommonChecks(response, type = 'success') {
  return check(response, commonChecks[type](response));
}

export default {
  get,
  post,
  put,
  del,
  checkStatus,
  checkResponseTime,
  checkBodyContains,
  checkJsonResponse,
  batch,
  retryRequest,
  parseJson,
  logRequest,
  checkAll,
  applyCommonChecks,
  authHeaders,
  defaultHeaders,
  errorRate,
  apiDuration,
};
