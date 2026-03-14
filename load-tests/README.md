# Load Testing Suite

Comprehensive load testing infrastructure for the Co-Ownership Marketplace platform using k6.

## Overview

This load testing suite validates the platform's performance under various load conditions:
- **Normal Load**: 100 concurrent users for 30 minutes
- **Peak Load**: 500 concurrent users for 15 minutes
- **Stress Test**: Gradually ramp up to 1000+ users to find breaking point
- **Endurance Test**: 50 concurrent users for 24 hours to detect memory leaks

## Prerequisites

### Install k6

**macOS**:
```bash
brew install k6
```

**Linux**:
```bash
sudo gpg -k
sudo gpg --no-default-keyring --keyring /usr/share/keyrings/k6-archive-keyring.gpg --keyserver hkp://keyserver.ubuntu.com:80 --recv-keys C5AD17C747E3415A3642D57D77C6C491D6AC1D69
echo "deb [signed-by=/usr/share/keyrings/k6-archive-keyring.gpg] https://dl.k6.io/deb stable main" | sudo tee /etc/apt/sources.list.d/k6.list
sudo apt-get update
sudo apt-get install k6
```

**Windows**:
```powershell
choco install k6
```

Or download from: https://k6.io/docs/getting-started/installation/

## Quick Start

### Using Quick Start Scripts (Recommended)

**Normal Load Test (100 users, 30 min)**:
```bash
# Linux/macOS
cd load-tests
./run-normal-load.sh

# Windows (PowerShell)
cd load-tests
.\run-normal-load.ps1
```

**Peak Load Test (500 users, 15 min)**:
```bash
# Linux/macOS
cd load-tests
./run-peak-load.sh

# Windows (PowerShell)
cd load-tests
.\run-peak-load.ps1
```

### Using npm Scripts

```bash
# Navigate to load-tests directory
cd load-tests

# Run normal load test
npm run test:normal

# Run peak load test
npm run test:peak

# Run stress test
npm run test:stress

# Run endurance test (24 hours)
npm run test:endurance

# Run all tests sequentially
npm run test:all
```

### Using k6 Directly

```bash
cd load-tests
k6 run scenarios/normal-load.js
```

## Test Scenarios

### 1. Normal Load Test
**File**: `scenarios/normal-load.js`

Simulates typical production load:
- 100 concurrent users
- 30-minute duration
- User behavior mix: 70% browse, 20% invest, 10% portfolio
- 5-minute ramp-up and ramp-down

**Run**:
```bash
k6 run scenarios/normal-load.js
```

### 2. Peak Load Test
**File**: `scenarios/peak-load.js`
**Guide**: `PEAK_LOAD_TEST_GUIDE.md`

Simulates peak traffic periods (5x normal load):
- **500 concurrent users** (5x normal)
- **15-minute duration** (shorter, focused test)
- **2-minute ramp-up and ramp-down** (faster)
- User behavior mix: 70% browse, 20% invest, 10% portfolio
- Relaxed thresholds: p95 < 3s, p99 < 8s, error rate < 2%

**Use Cases**:
- Product launches
- Marketing campaigns
- News coverage driving traffic spikes
- End-of-month investment rushes
- Major asset listings

**Run**:
```bash
# Quick start
./run-peak-load.sh  # or run-peak-load.ps1 on Windows

# Manual
k6 run scenarios/peak-load.js
```

### 3. Stress Test
**File**: `scenarios/stress-test.js`
**Guide**: `STRESS_TEST_GUIDE.md`

Finds the system's breaking point and validates graceful degradation:
- **Gradually ramp up to 1500+ users** (100 → 300 → 500 → 750 → 1000 → 1250 → 1500)
- **60-minute duration** (extended stress period)
- **Aggressive load**: 50% faster than normal think time
- Monitor error rates and response times at each level
- Identify breaking point and bottlenecks
- Validate graceful vs. catastrophic failure

**Use Cases**:
- Capacity planning
- Infrastructure sizing
- Identifying system limits
- Validating auto-scaling
- Disaster recovery testing

**Run**:
```bash
# Quick start (recommended)
./run-stress-test.sh  # or run-stress-test.ps1 on Windows

# Manual
k6 run scenarios/stress-test.js
```

**Expected Outcomes**:
- Identify breaking point (where error rate exceeds 5%)
- Measure response time degradation patterns
- Identify primary and secondary bottlenecks
- Validate system recovers when load decreases
- Document maximum sustainable load

### 4. Endurance Test
**File**: `scenarios/endurance-test.js`
**Guide**: `ENDURANCE_TEST_GUIDE.md`

Tests system stability over extended periods (soak test):
- **50 concurrent users** (moderate, sustainable load)
- **24-hour duration** (23h50m sustained + 10m ramp)
- **5-minute ramp-up and ramp-down**
- User behavior mix: 70% browse, 20% invest, 10% portfolio
- Monitors for memory leaks, connection leaks, and resource exhaustion

**Use Cases**:
- Detecting memory leaks that only appear over time
- Identifying database connection pool issues
- Validating long-term stability
- Testing resource management
- Verifying garbage collection effectiveness

**Run**:
```bash
# Quick start (recommended)
./run-endurance-test.sh  # or run-endurance-test.ps1 on Windows

# Manual
k6 run scenarios/endurance-test.js
```

**Expected Outcomes**:
- Response times remain stable over 24 hours (< 20% increase)
- Memory leak indicator stays below 1.5
- Connection pool utilization stays below 80%
- Error rate remains below 1%
- No timeout errors or resource exhaustion
- System maintains consistent performance

**WARNING**: This test runs for 24 hours! Ensure you have:
- Sufficient system resources
- Monitoring in place (Datadog, Grafana, etc.)
- Alerting configured for critical issues
- Someone on-call to respond to problems

## Configuration

### Environment Variables

```bash
# Base API URL
export BASE_URL=http://localhost:8080

# Frontend URL
export FRONTEND_URL=http://localhost:3000

# Test duration override
export TEST_DURATION=30m

# Virtual users override
export VUS=100
```

### Custom Configuration

Edit `config/test-config.js` to customize:
- Base URLs
- Test durations
- User counts
- Thresholds
- Endpoints

## Test Data

### Data Generators

Located in `utils/test-data-generator.js`:
- User data generation
- Asset search queries
- Investment data
- Market orders
- Governance votes
- Portfolio filters

### Test Data Setup

Before running tests, ensure test data is seeded:

```bash
# Seed test database
cd ../scripts
./seed_test_data.sh

# Or use the demo data seeder
npm run seed:demo
```

## Metrics and Thresholds

### Default Thresholds

```javascript
{
  http_req_duration: ['p(95)<2000', 'p(99)<5000'], // 95% < 2s, 99% < 5s
  http_req_failed: ['rate<0.01'],                  // < 1% failure rate
  checks: ['rate>0.95'],                           // > 95% checks pass
  iteration_duration: ['p(95)<10000'],             // 95% iterations < 10s
}
```

### Custom Metrics

- `errors`: Error rate across all requests
- `api_duration`: API response time trend

## Results and Reporting

### Console Output

k6 provides real-time console output during test execution:
- Current VUs
- Request rate
- Response times (min, avg, max, p95, p99)
- Error rate
- Checks pass rate

### HTML Report

Generate HTML report:

```bash
k6 run --out json=results.json scenarios/normal-load.js
k6 report results.json --output report.html
```

### Cloud Results

Upload results to k6 Cloud:

```bash
k6 run --out cloud scenarios/normal-load.js
```

### InfluxDB + Grafana

For advanced monitoring:

```bash
# Start InfluxDB and Grafana
docker-compose -f docker-compose.monitoring.yml up -d

# Run test with InfluxDB output
k6 run --out influxdb=http://localhost:8086/k6 scenarios/normal-load.js

# View results in Grafana at http://localhost:3000
```

## Test Scenarios Breakdown

### User Behaviors

Tests simulate realistic user behaviors:

1. **Browse (70%)**:
   - List assets
   - Search assets
   - View asset details
   - Filter and sort

2. **Invest (20%)**:
   - Create investment
   - Process payment
   - Confirm transaction

3. **Portfolio (10%)**:
   - View portfolio
   - Check performance
   - View transaction history

### API Endpoints Tested

- Authentication: `/api/auth/*`
- Assets: `/api/assets/*`
- Investments: `/api/investments/*`
- Portfolio: `/api/portfolio/*`
- Market: `/api/market/*`
- Governance: `/api/governance/*`

## Performance Targets

### Response Times
- p95 < 2 seconds
- p99 < 5 seconds
- Average < 1 second

### Throughput
- Normal load: 100 req/s
- Peak load: 500 req/s

### Error Rate
- < 1% for all scenarios
- 0% for critical paths (payments, investments)

### Availability
- 99.9% uptime during tests
- No service crashes
- Graceful degradation under stress

## Troubleshooting

### High Error Rates

1. Check backend logs
2. Verify database connections
3. Check rate limiting settings
4. Verify test data exists

### Slow Response Times

1. Check database query performance
2. Verify caching is enabled
3. Check network latency
4. Review application logs

### Test Failures

1. Verify services are running
2. Check test data is seeded
3. Verify environment variables
4. Review k6 logs

## Best Practices

1. **Warm-up**: Always include ramp-up period
2. **Cool-down**: Include ramp-down period
3. **Think Time**: Add realistic delays between requests
4. **Data Cleanup**: Clean up test data after runs
5. **Monitoring**: Monitor system resources during tests
6. **Baseline**: Establish baseline before optimization
7. **Incremental**: Increase load gradually
8. **Realistic**: Use realistic user behaviors

## CI/CD Integration

### GitHub Actions

```yaml
name: Load Tests

on:
  schedule:
    - cron: '0 2 * * 0'  # Weekly on Sunday at 2 AM
  workflow_dispatch:

jobs:
  load-test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - name: Install k6
        run: |
          sudo gpg -k
          sudo gpg --no-default-keyring --keyring /usr/share/keyrings/k6-archive-keyring.gpg --keyserver hkp://keyserver.ubuntu.com:80 --recv-keys C5AD17C747E3415A3642D57D77C6C491D6AC1D69
          echo "deb [signed-by=/usr/share/keyrings/k6-archive-keyring.gpg] https://dl.k6.io/deb stable main" | sudo tee /etc/apt/sources.list.d/k6.list
          sudo apt-get update
          sudo apt-get install k6
      - name: Run load tests
        run: |
          cd load-tests
          k6 run scenarios/normal-load.js
```

## Resources

- [k6 Documentation](https://k6.io/docs/)
- [k6 Examples](https://k6.io/docs/examples/)
- [k6 Best Practices](https://k6.io/docs/testing-guides/test-types/)
- [Performance Testing Guide](https://k6.io/docs/testing-guides/)

## Support

For issues or questions:
1. Check k6 documentation
2. Review test logs
3. Check system resources
4. Contact the team in #performance channel
