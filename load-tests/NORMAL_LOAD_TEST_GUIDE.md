# Normal Load Test Guide

## Overview

The normal load test simulates typical production traffic with 100 concurrent users over a 30-minute period. This test validates that the platform can handle expected daily traffic with acceptable performance.

## Test Configuration

### Load Profile
- **Concurrent Users**: 100
- **Test Duration**: 30 minutes
- **Ramp-up Time**: 5 minutes
- **Ramp-down Time**: 5 minutes
- **Total Test Time**: 40 minutes

### User Behavior Mix
The test simulates realistic user behavior patterns:
- **70% Browse**: Users browsing assets, searching, viewing details
- **20% Invest**: Users attempting to make investments
- **10% Portfolio**: Users checking their portfolio and performance

### Performance Targets
- **Response Time (p95)**: < 2 seconds
- **Response Time (p99)**: < 5 seconds
- **Error Rate**: < 1%
- **Check Pass Rate**: > 95%

## Prerequisites

### 1. Install k6

**macOS**:
```bash
brew install k6
```

**Windows**:
```powershell
choco install k6
```

**Linux**:
```bash
sudo gpg -k
sudo gpg --no-default-keyring --keyring /usr/share/keyrings/k6-archive-keyring.gpg --keyserver hkp://keyserver.ubuntu.com:80 --recv-keys C5AD17C747E3415A3642D57D77C6C491D6AC1D69
echo "deb [signed-by=/usr/share/keyrings/k6-archive-keyring.gpg] https://dl.k6.io/deb stable main" | sudo tee /etc/apt/sources.list.d/k6.list
sudo apt-get update
sudo apt-get install k6
```

### 2. Ensure Services are Running

Before running the load test, ensure all services are operational:

```bash
# Check backend service
curl http://localhost:8080/health

# Check database connection
psql -h localhost -U postgres -d marketplace -c "SELECT 1"

# Check frontend (optional)
curl http://localhost:3000
```

### 3. Seed Test Data (Optional)

For more realistic results, seed the database with test data:

```bash
cd ../scripts
./seed_test_data.sh
```

## Running the Test

### Basic Execution

```bash
# Navigate to load-tests directory
cd load-tests

# Run the normal load test
k6 run scenarios/normal-load.js
```

### With Custom Configuration

```bash
# Override base URL
BASE_URL=http://staging.example.com:8080 k6 run scenarios/normal-load.js

# Override user count
VUS=50 k6 run scenarios/normal-load.js

# Override duration
TEST_DURATION=15m k6 run scenarios/normal-load.js
```

### Using npm Scripts

```bash
# Run normal load test
npm run test:normal

# Run with JSON output for reporting
npm run test:normal:json

# Run with k6 Cloud output
npm run test:normal:cloud
```

## Understanding the Results

### Console Output

During the test, k6 displays real-time metrics:

```
     ✓ list assets: status is 200
     ✓ list assets: response time < 2000ms
     ✓ get asset details: status is 200
     ✓ search assets: status is 200

     checks.........................: 95.23% ✓ 12456    ✗ 623
     data_received..................: 45 MB  1.1 MB/s
     data_sent......................: 12 MB  294 kB/s
     http_req_blocked...............: avg=1.2ms    min=0s      med=1ms     max=45ms    p(95)=3ms
     http_req_connecting............: avg=0.8ms    min=0s      med=0.7ms   max=32ms    p(95)=2ms
     http_req_duration..............: avg=456ms    min=12ms    med=234ms   max=4.5s    p(95)=1.2s
     http_req_failed................: 0.87%  ✓ 112      ✗ 12767
     http_req_receiving.............: avg=0.5ms    min=0s      med=0.3ms   max=45ms    p(95)=1.2ms
     http_req_sending...............: avg=0.2ms    min=0s      med=0.1ms   max=12ms    p(95)=0.5ms
     http_req_waiting...............: avg=455ms    min=11ms    med=233ms   max=4.5s    p(95)=1.2s
     http_reqs......................: 12879  321/s
     iteration_duration.............: avg=5.2s     min=2.1s    med=4.8s    max=15s     p(95)=8.5s
     iterations.....................: 2456   61/s
     vus............................: 100    min=0      max=100
     vus_max........................: 100    min=100    max=100
```

### Key Metrics to Monitor

1. **http_req_duration (p95)**: Should be < 2000ms
   - This is the 95th percentile response time
   - 95% of requests should complete within 2 seconds

2. **http_req_failed**: Should be < 1%
   - Percentage of failed HTTP requests
   - Includes 4xx and 5xx status codes

3. **checks**: Should be > 95%
   - Percentage of successful assertions
   - Validates response correctness

4. **http_reqs**: Total requests per second
   - Indicates throughput
   - Should be stable throughout the test

### Success Criteria

The test passes if:
- ✅ http_req_duration p95 < 2000ms
- ✅ http_req_duration p99 < 5000ms
- ✅ http_req_failed < 1%
- ✅ checks > 95%
- ✅ No service crashes or restarts

## Test Scenarios

### Browse Behavior (70% of users)

Simulates users browsing the marketplace:

1. **List Assets**: GET /api/assets
   - Expected: 200 OK
   - Response time: < 2s

2. **View Asset Details**: GET /api/assets/:id
   - Expected: 200 OK
   - Response time: < 1.5s

3. **Search Assets**: GET /api/assets/search
   - Expected: 200 OK
   - Response time: < 2s

4. **View Order Book**: GET /api/market/orders/book
   - Expected: 200 OK
   - Response time: < 1.5s

### Invest Behavior (20% of users)

Simulates users making investments:

1. **List Assets**: GET /api/assets
2. **View Asset Details**: GET /api/assets/:id
3. **Create Investment**: POST /api/investments
   - Expected: 201 Created or 401 Unauthorized
   - Note: May fail due to authentication in load test

### Portfolio Behavior (10% of users)

Simulates users checking their portfolio:

1. **Get Portfolio**: GET /api/portfolio
   - Expected: 200 OK or 401 Unauthorized

2. **Get Portfolio Value**: GET /api/portfolio/value
   - Expected: 200 OK or 401 Unauthorized

3. **Get Investments**: GET /api/investments
   - Expected: 200 OK or 401 Unauthorized

## Troubleshooting

### High Error Rates

If error rate exceeds 1%:

1. **Check Backend Logs**:
   ```bash
   docker logs backend-service
   ```

2. **Check Database Connections**:
   ```bash
   psql -h localhost -U postgres -d marketplace -c "SELECT count(*) FROM pg_stat_activity"
   ```

3. **Check System Resources**:
   ```bash
   # CPU and memory
   top
   
   # Disk I/O
   iostat -x 1
   ```

### Slow Response Times

If p95 exceeds 2 seconds:

1. **Check Database Query Performance**:
   ```sql
   SELECT query, mean_exec_time, calls
   FROM pg_stat_statements
   ORDER BY mean_exec_time DESC
   LIMIT 10;
   ```

2. **Check Connection Pool**:
   - Verify pool size is adequate
   - Check for connection leaks

3. **Check Network Latency**:
   ```bash
   ping localhost
   ```

### Test Failures

If the test fails to start:

1. **Verify k6 Installation**:
   ```bash
   k6 version
   ```

2. **Check Service Availability**:
   ```bash
   curl http://localhost:8080/health
   ```

3. **Verify Test Configuration**:
   ```bash
   cat config/test-config.js
   ```

## Monitoring During Test

### System Metrics

Monitor these system metrics during the test:

1. **CPU Usage**: Should stay below 80%
2. **Memory Usage**: Should be stable (no leaks)
3. **Disk I/O**: Should not be saturated
4. **Network**: Should have adequate bandwidth

### Application Metrics

Monitor these application metrics:

1. **Request Rate**: Should be ~300-400 req/s
2. **Error Rate**: Should be < 1%
3. **Response Time**: Should be stable
4. **Database Connections**: Should not exceed pool size

### Database Metrics

Monitor these database metrics:

1. **Active Connections**: Should be stable
2. **Query Performance**: Should not degrade
3. **Lock Contention**: Should be minimal
4. **Cache Hit Rate**: Should be > 90%

## Post-Test Analysis

### Generate HTML Report

```bash
# Run test with JSON output
k6 run --out json=results/normal-load-results.json scenarios/normal-load.js

# Generate HTML report (requires k6 report tool)
k6 report results/normal-load-results.json --output results/normal-load-report.html
```

### Analyze Results

1. **Review Response Times**:
   - Check p50, p95, p99 percentiles
   - Identify slow endpoints
   - Look for performance degradation over time

2. **Review Error Rates**:
   - Identify which endpoints are failing
   - Check error messages in logs
   - Determine if errors are transient or persistent

3. **Review Throughput**:
   - Check requests per second
   - Verify it meets expectations
   - Look for throughput degradation

4. **Review Resource Usage**:
   - Check CPU, memory, disk, network
   - Identify resource bottlenecks
   - Plan capacity accordingly

## Next Steps

After completing the normal load test:

1. **Review Results**: Analyze metrics and identify issues
2. **Optimize**: Fix performance bottlenecks
3. **Re-test**: Run the test again to verify improvements
4. **Peak Load Test**: Move to task 9.3 (500 concurrent users)
5. **Stress Test**: Move to task 9.4 (1000+ concurrent users)
6. **Endurance Test**: Move to task 9.5 (24-hour test)

## References

- [k6 Documentation](https://k6.io/docs/)
- [Load Testing Best Practices](https://k6.io/docs/testing-guides/test-types/)
- [Performance Testing Guide](https://k6.io/docs/testing-guides/)
- Requirements 7.1, 7.5 in production-readiness spec
