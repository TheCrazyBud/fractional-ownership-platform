#!/usr/bin/env node

/**
 * Performance Analysis Tool
 * 
 * Analyzes load test results to identify performance bottlenecks
 * and generate optimization recommendations.
 */

const fs = require('fs');
const path = require('path');

// Performance thresholds
const THRESHOLDS = {
  normalLoad: {
    p95ResponseTime: 500,  // ms
    errorRate: 0.1,        // %
    rps: 100,              // requests per second
  },
  peakLoad: {
    p95ResponseTime: 1000, // ms
    errorRate: 0.5,        // %
    rps: 500,              // requests per second
  },
  database: {
    connectionPoolUtilization: 80, // %
    slowQueryThreshold: 100,       // ms
    lockWaitTime: 50,              // ms
  },
  resources: {
    cpuUtilization: 80,    // %
    memoryUtilization: 85, // %
  },
};

/**
 * Parse command line arguments
 */
function parseArgs() {
  const args = process.argv.slice(2);
  const options = {
    resultsDir: './results',
    output: 'bottlenecks.json',
    verbose: false,
  };

  for (let i = 0; i < args.length; i++) {
    if (args[i] === '--results-dir' && i + 1 < args.length) {
      options.resultsDir = args[i + 1];
      i++;
    } else if (args[i] === '--output' && i + 1 < args.length) {
      options.output = args[i + 1];
      i++;
    } else if (args[i] === '--verbose' || args[i] === '-v') {
      options.verbose = true;
    } else if (args[i] === '--help' || args[i] === '-h') {
      printHelp();
      process.exit(0);
    }
  }

  return options;
}

/**
 * Print help message
 */
function printHelp() {
  console.log(`
Performance Analysis Tool

Usage: node analyze-performance.js [options]

Options:
  --results-dir <path>  Directory containing load test results (default: ./results)
  --output <file>       Output file for bottleneck analysis (default: bottlenecks.json)
  --verbose, -v         Enable verbose output
  --help, -h            Show this help message

Example:
  node analyze-performance.js --results-dir ./results --output analysis.json --verbose
  `);
}

/**
 * Load test results from directory
 */
function loadTestResults(resultsDir) {
  const results = {
    normalLoad: null,
    peakLoad: null,
    stressTest: null,
    enduranceTest: null,
  };

  try {
    // Load normal load test results
    const normalLoadPath = path.join(resultsDir, 'normal-load-results.json');
    if (fs.existsSync(normalLoadPath)) {
      results.normalLoad = JSON.parse(fs.readFileSync(normalLoadPath, 'utf8'));
    }

    // Load peak load test results
    const peakLoadPath = path.join(resultsDir, 'peak-load-results.json');
    if (fs.existsSync(peakLoadPath)) {
      results.peakLoad = JSON.parse(fs.readFileSync(peakLoadPath, 'utf8'));
    }

    // Load stress test results
    const stressTestPath = path.join(resultsDir, 'stress-test-results.json');
    if (fs.existsSync(stressTestPath)) {
      results.stressTest = JSON.parse(fs.readFileSync(stressTestPath, 'utf8'));
    }

    // Load endurance test results
    const enduranceTestPath = path.join(resultsDir, 'endurance-test-results.json');
    if (fs.existsSync(enduranceTestPath)) {
      results.enduranceTest = JSON.parse(fs.readFileSync(enduranceTestPath, 'utf8'));
    }
  } catch (error) {
    console.error('Error loading test results:', error.message);
    process.exit(1);
  }

  return results;
}

/**
 * Analyze response time metrics
 */
function analyzeResponseTimes(results, bottlenecks) {
  console.log('\n=== Response Time Analysis ===');

  // Analyze normal load
  if (results.normalLoad) {
    const p95 = results.normalLoad.metrics.http_req_duration?.p95 || 0;
    console.log(`Normal Load p95: ${p95.toFixed(2)}ms`);

    if (p95 > THRESHOLDS.normalLoad.p95ResponseTime) {
      bottlenecks.push({
        severity: 'HIGH',
        category: 'Response Time',
        issue: 'Normal load p95 response time exceeds threshold',
        current: `${p95.toFixed(2)}ms`,
        threshold: `${THRESHOLDS.normalLoad.p95ResponseTime}ms`,
        recommendations: [
          'Add database indexes for frequently queried fields',
          'Implement caching for read-heavy endpoints',
          'Optimize N+1 queries with eager loading',
          'Review slow query log for queries >100ms',
        ],
      });
    }
  }

  // Analyze peak load
  if (results.peakLoad) {
    const p95 = results.peakLoad.metrics.http_req_duration?.p95 || 0;
    console.log(`Peak Load p95: ${p95.toFixed(2)}ms`);

    if (p95 > THRESHOLDS.peakLoad.p95ResponseTime) {
      bottlenecks.push({
        severity: 'MEDIUM',
        category: 'Response Time',
        issue: 'Peak load p95 response time exceeds threshold',
        current: `${p95.toFixed(2)}ms`,
        threshold: `${THRESHOLDS.peakLoad.p95ResponseTime}ms`,
        recommendations: [
          'Implement horizontal auto-scaling',
          'Add read replicas for database',
          'Implement Redis caching layer',
          'Optimize database connection pooling',
        ],
      });
    }
  }

  // Analyze endurance test for memory leaks
  if (results.enduranceTest) {
    const metrics = results.enduranceTest.metrics.http_req_duration || {};
    const p95Values = metrics.p95_over_time || [];

    if (p95Values.length > 2) {
      const firstHour = p95Values.slice(0, 12).reduce((a, b) => a + b, 0) / 12;
      const lastHour = p95Values.slice(-12).reduce((a, b) => a + b, 0) / 12;
      const degradation = ((lastHour - firstHour) / firstHour) * 100;

      console.log(`Endurance Test Degradation: ${degradation.toFixed(2)}%`);

      if (degradation > 20) {
        bottlenecks.push({
          severity: 'HIGH',
          category: 'Memory Leak',
          issue: 'Response time degradation over 24h endurance test',
          current: `${degradation.toFixed(2)}% degradation`,
          threshold: '20% degradation',
          recommendations: [
            'Profile application for memory leaks',
            'Review connection pool cleanup',
            'Check for circular references in code',
            'Implement proper resource cleanup in async operations',
          ],
        });
      }
    }
  }
}

/**
 * Analyze error rates
 */
function analyzeErrorRates(results, bottlenecks) {
  console.log('\n=== Error Rate Analysis ===');

  // Analyze normal load
  if (results.normalLoad) {
    const errorRate = (results.normalLoad.metrics.http_req_failed?.rate || 0) * 100;
    console.log(`Normal Load Error Rate: ${errorRate.toFixed(2)}%`);

    if (errorRate > THRESHOLDS.normalLoad.errorRate) {
      bottlenecks.push({
        severity: 'CRITICAL',
        category: 'Error Rate',
        issue: 'Normal load error rate exceeds threshold',
        current: `${errorRate.toFixed(2)}%`,
        threshold: `${THRESHOLDS.normalLoad.errorRate}%`,
        recommendations: [
          'Review application logs for error patterns',
          'Check database connection pool exhaustion',
          'Verify external service availability',
          'Implement circuit breakers for failing services',
        ],
      });
    }
  }

  // Analyze peak load
  if (results.peakLoad) {
    const errorRate = (results.peakLoad.metrics.http_req_failed?.rate || 0) * 100;
    console.log(`Peak Load Error Rate: ${errorRate.toFixed(2)}%`);

    if (errorRate > THRESHOLDS.peakLoad.errorRate) {
      bottlenecks.push({
        severity: 'HIGH',
        category: 'Error Rate',
        issue: 'Peak load error rate exceeds threshold',
        current: `${errorRate.toFixed(2)}%`,
        threshold: `${THRESHOLDS.peakLoad.errorRate}%`,
        recommendations: [
          'Increase backend instance count',
          'Implement request queuing',
          'Add rate limiting to prevent overload',
          'Scale database resources',
        ],
      });
    }
  }
}

/**
 * Analyze throughput
 */
function analyzeThroughput(results, bottlenecks) {
  console.log('\n=== Throughput Analysis ===');

  // Analyze normal load
  if (results.normalLoad) {
    const rps = results.normalLoad.metrics.http_reqs?.rate || 0;
    console.log(`Normal Load RPS: ${rps.toFixed(2)}`);

    if (rps < THRESHOLDS.normalLoad.rps) {
      bottlenecks.push({
        severity: 'MEDIUM',
        category: 'Throughput',
        issue: 'Normal load throughput below expected',
        current: `${rps.toFixed(2)} RPS`,
        threshold: `${THRESHOLDS.normalLoad.rps} RPS`,
        recommendations: [
          'Profile CPU-intensive code paths',
          'Optimize serialization/deserialization',
          'Implement async processing for heavy operations',
          'Review middleware overhead',
        ],
      });
    }
  }

  // Analyze peak load
  if (results.peakLoad) {
    const rps = results.peakLoad.metrics.http_reqs?.rate || 0;
    console.log(`Peak Load RPS: ${rps.toFixed(2)}`);

    if (rps < THRESHOLDS.peakLoad.rps) {
      bottlenecks.push({
        severity: 'MEDIUM',
        category: 'Throughput',
        issue: 'Peak load throughput below expected',
        current: `${rps.toFixed(2)} RPS`,
        threshold: `${THRESHOLDS.peakLoad.rps} RPS`,
        recommendations: [
          'Scale horizontally with more instances',
          'Implement load balancing',
          'Optimize database queries',
          'Add caching layer',
        ],
      });
    }
  }
}

/**
 * Analyze database performance
 */
function analyzeDatabasePerformance(results, bottlenecks) {
  console.log('\n=== Database Performance Analysis ===');

  // Check for database-related issues in all tests
  const tests = [results.normalLoad, results.peakLoad, results.stressTest];

  tests.forEach((test, index) => {
    if (!test || !test.metrics.database) return;

    const testName = ['Normal Load', 'Peak Load', 'Stress Test'][index];
    const db = test.metrics.database;

    // Connection pool utilization
    if (db.connectionPoolUtilization > THRESHOLDS.database.connectionPoolUtilization) {
      console.log(`${testName} - Connection Pool: ${db.connectionPoolUtilization}%`);

      bottlenecks.push({
        severity: 'HIGH',
        category: 'Database',
        issue: `${testName}: Connection pool utilization too high`,
        current: `${db.connectionPoolUtilization}%`,
        threshold: `${THRESHOLDS.database.connectionPoolUtilization}%`,
        recommendations: [
          'Increase database connection pool size',
          'Optimize long-running queries',
          'Implement connection retry logic',
          'Review and fix connection leaks',
        ],
      });
    }

    // Slow queries
    if (db.slowQueryCount > 0) {
      console.log(`${testName} - Slow Queries: ${db.slowQueryCount}`);

      bottlenecks.push({
        severity: 'MEDIUM',
        category: 'Database',
        issue: `${testName}: Slow queries detected`,
        current: `${db.slowQueryCount} queries > ${THRESHOLDS.database.slowQueryThreshold}ms`,
        threshold: '0 slow queries',
        recommendations: [
          'Add indexes for frequently queried fields',
          'Optimize query execution plans',
          'Implement query result caching',
          'Review and optimize JOIN operations',
        ],
      });
    }
  });
}

/**
 * Analyze resource utilization
 */
function analyzeResourceUtilization(results, bottlenecks) {
  console.log('\n=== Resource Utilization Analysis ===');

  const tests = [results.normalLoad, results.peakLoad, results.stressTest];

  tests.forEach((test, index) => {
    if (!test || !test.metrics.resources) return;

    const testName = ['Normal Load', 'Peak Load', 'Stress Test'][index];
    const resources = test.metrics.resources;

    // CPU utilization
    if (resources.cpuUtilization > THRESHOLDS.resources.cpuUtilization) {
      console.log(`${testName} - CPU: ${resources.cpuUtilization}%`);

      bottlenecks.push({
        severity: 'HIGH',
        category: 'CPU',
        issue: `${testName}: CPU utilization too high`,
        current: `${resources.cpuUtilization}%`,
        threshold: `${THRESHOLDS.resources.cpuUtilization}%`,
        recommendations: [
          'Profile CPU-intensive code paths',
          'Optimize algorithms and data structures',
          'Implement caching to reduce computation',
          'Scale horizontally with more instances',
        ],
      });
    }

    // Memory utilization
    if (resources.memoryUtilization > THRESHOLDS.resources.memoryUtilization) {
      console.log(`${testName} - Memory: ${resources.memoryUtilization}%`);

      bottlenecks.push({
        severity: 'MEDIUM',
        category: 'Memory',
        issue: `${testName}: Memory utilization too high`,
        current: `${resources.memoryUtilization}%`,
        threshold: `${THRESHOLDS.resources.memoryUtilization}%`,
        recommendations: [
          'Profile memory usage patterns',
          'Implement cache size limits',
          'Review large object allocations',
          'Increase instance memory or scale horizontally',
        ],
      });
    }
  });
}

/**
 * Generate optimization priority
 */
function prioritizeOptimizations(bottlenecks) {
  const priority = {
    CRITICAL: [],
    HIGH: [],
    MEDIUM: [],
    LOW: [],
  };

  bottlenecks.forEach((bottleneck) => {
    priority[bottleneck.severity].push(bottleneck);
  });

  return priority;
}

/**
 * Generate summary report
 */
function generateSummary(bottlenecks, prioritized) {
  console.log('\n=== Performance Analysis Summary ===');
  console.log(`Total Issues Found: ${bottlenecks.length}`);
  console.log(`  CRITICAL: ${prioritized.CRITICAL.length}`);
  console.log(`  HIGH: ${prioritized.HIGH.length}`);
  console.log(`  MEDIUM: ${prioritized.MEDIUM.length}`);
  console.log(`  LOW: ${prioritized.LOW.length}`);

  if (bottlenecks.length === 0) {
    console.log('\n✓ No performance bottlenecks detected!');
    console.log('All metrics are within acceptable thresholds.');
  } else {
    console.log('\n⚠ Performance optimization required');
    console.log('Review the bottlenecks.json file for detailed recommendations.');
  }
}

/**
 * Main analysis function
 */
function main() {
  const options = parseArgs();

  console.log('Performance Analysis Tool');
  console.log('========================\n');
  console.log(`Results Directory: ${options.resultsDir}`);
  console.log(`Output File: ${options.output}`);

  // Load test results
  const results = loadTestResults(options.resultsDir);

  // Initialize bottlenecks array
  const bottlenecks = [];

  // Run analyses
  analyzeResponseTimes(results, bottlenecks);
  analyzeErrorRates(results, bottlenecks);
  analyzeThroughput(results, bottlenecks);
  analyzeDatabasePerformance(results, bottlenecks);
  analyzeResourceUtilization(results, bottlenecks);

  // Prioritize optimizations
  const prioritized = prioritizeOptimizations(bottlenecks);

  // Generate summary
  generateSummary(bottlenecks, prioritized);

  // Write output
  const output = {
    timestamp: new Date().toISOString(),
    summary: {
      totalIssues: bottlenecks.length,
      critical: prioritized.CRITICAL.length,
      high: prioritized.HIGH.length,
      medium: prioritized.MEDIUM.length,
      low: prioritized.LOW.length,
    },
    bottlenecks: prioritized,
    thresholds: THRESHOLDS,
  };

  fs.writeFileSync(options.output, JSON.stringify(output, null, 2));
  console.log(`\nAnalysis complete. Results written to ${options.output}`);
}

// Run the analysis
if (require.main === module) {
  main();
}

module.exports = { analyzeResponseTimes, analyzeErrorRates, analyzeThroughput };
