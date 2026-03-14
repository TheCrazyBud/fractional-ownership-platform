# Stress Test Guide

## Overview

The stress test gradually ramps up to 1500+ concurrent users to identify the system's breaking point and validate graceful degradation behavior. This test pushes the system beyond normal capacity to understand its limits and failure modes.

## Purpose

**Validates Requirement 7.3**: The load testing infrastructure shall simulate 1000+ concurrent users for stress testing.

The stress test helps identify:
- **Breaking Point**: The load level where the system starts to fail
- **Degradation Patterns**: How performance degrades under increasing load
- **Failure Modes**: Whether the system fails gracefully or catastrophically
- **Resource Bottlenecks**: Which resources (CPU, memory, database, network) limit scalability
- **Recovery Behavior**: How the system recovers when load decreases

## Test Stages

The stress test uses a gradual ramp-up approach to identify the exact breaking point:

| Stage | Duration | Target Users | Purpose |
|-------|----------|--------------|---------|
| 1 | 2 min | 100 | Baseline performance |
| 2 | 2 min | 100 | Stabilize at baseline |
| 3 | 3 min | 300 | First load increase |
| 4 | 3 min | 300 | Stabilize at 3x baseline |
| 5 | 3 min | 500 | Peak load level |
| 6 | 3 min | 500 | Stabilize at peak |
| 7 | 5 min | 750 | Beyond peak load |
| 8 | 5 min | 750 | Stabilize at 7.5x baseline |
| 9 | 5 min | 1000 | Target stress level |
| 10 | 10 min | 1000 | Extended stress period |
| 11 | 5 min | 1250 | Push beyond target |
| 12 | 5 min | 1250 | Stabilize at extreme load |
| 13 | 5 min | 1500 | Maximum stress |
| 14 | 5 min | 1500 | Stabilize at maximum |
| 15 | 5 min | 0 | Ramp down and recovery |

**Total Duration**: ~60 minutes

## Prerequisites

### 1. Install k6

**macOS (Homebrew)**:
```bash
brew install k6
```

**Windows (Chocolatey)**:
```powershell
choco install k6
```

**Windows (Scoop)**:
```powershell
scoop install k6
```

**Linux (Debian/Ubuntu)**:
```bash
sudo apt-key adv --keyserver hkp://keyserver.ubuntu.com:80 --recv-keys C5AD17C747E3415A3642D57D77C6C491D6AC1D69
echo "deb https://dl.k6.io/deb stable main" | sudo tee /etc/apt/sources.list.d/k6.list
sudo apt-get update
sudo apt-get install k6
```

### 2. Ensure Backend is Running

The stress test requires the backend API to be running and accessible:

```bash
# Start the backend (from project root)
cd backend
cargo run --release
```

Verify the backend is accessible:
```bash
curl http://localhost:8080/health
```

### 3. Prepare Monitoring

Before running the stress test, set up monitoring to observe system behavior:

**System Metrics**:
- CPU usage (per core and overall)
- Memory usage (RAM and swap)
- Disk I/O
- Network throughput

**Application Metrics**:
- API response times
- Error rates
- Active connections
- Request queue depth

**Database Metrics**:
- Connection pool utilization
- Query execution times
- Lock contention
- Cache hit rates

**Recommended Tools**:
- `htop` or `top` for system resources
- `netstat` or `ss` for network connections
- Database monitoring dashboard
- Application logs with timestamps

## Running the Stress Test

### Option 1: Using PowerShell (Windows/Cross-platform)

```powershell
cd load-tests
.\run-stress-test.ps1
```

**With custom parameters**:
```powershell
# Test against staging server
.\run-stress-test.ps1 -BaseUrl https://staging-api.example.com

# Custom output directory
.\run-stress-test.ps1 -OutputDir stress-results

# Show help
.\run-stress-test.ps1 -Help
```

### Option 2: Using Bash (Linux/macOS)

```bash
cd load-tests
chmod +x run-stress-test.sh
./run-stress-test.sh
```

**With custom parameters**:
```bash
# Test against staging server
./run-stress-test.sh -u https://staging-api.example.com

# Custom output directory
./run-stress-test.sh -o stress-results

# Show help
./run-stress-test.sh -h
```

### Option 3: Direct k6 Execution

```bash
cd load-tests
export BASE_URL=http://localhost:8080
k6 run --out json=results/stress-test.json scenarios/stress-test.js
```

## Monitoring During the Test

### What to Watch

1. **Error Rate**
   - Should remain below 5% during normal operation
   - May increase as load approaches breaking point
   - Watch for sudden spikes indicating catastrophic failure

2. **Response Times**
   - p95 should stay below 10s
   - p99 should stay below 20s
   - Watch for gradual degradation vs. sudden jumps

3. **System Resources**
   - CPU usage approaching 100% indicates CPU bottleneck
   - Memory usage growing indicates memory leak or insufficient capacity
   - High disk I/O indicates database bottleneck
   - Network saturation indicates bandwidth limits

4. **Database Connections**
   - Connection pool exhaustion indicates need for more connections
   - Long-running queries indicate query optimization needed
   - Lock contention indicates transaction design issues

5. **Application Logs**
   - Look for error patterns
   - Identify failing components
   - Note when errors start occurring

### Expected Behavior

**Healthy System**:
- Error rate stays below 5% up to 1000 users
- Response times degrade gradually
- System recovers when load decreases
- No crashes or restarts required

**System Under Stress**:
- Error rate increases above 5% at some load level (breaking point)
- Response times increase significantly
- Some requests timeout
- System remains stable (no crashes)

**System Failure**:
- Error rate exceeds 50%
- Most requests timeout
- System becomes unresponsive
- Requires restart to recover

## Analyzing Results

### 1. Review k6 Output

The test generates three output files:

**JSON Results** (`stress-test-TIMESTAMP.json`):
- Raw metrics data
- All HTTP requests and responses
- Custom metrics (errors, degradation rate)

**HTML Report** (`stress-test-TIMESTAMP.html`):
- Visual charts and graphs
- Response time percentiles
- Error rate over time
- Throughput metrics

**Summary** (`stress-test-TIMESTAMP-summary.txt`):
- High-level statistics
- Pass/fail status
- Key metrics summary

### 2. Identify Breaking Point

The breaking point is where the system starts to fail consistently:

**Indicators**:
- Error rate exceeds 5%
- p95 response time exceeds 10s
- Throughput stops increasing despite more users
- System resources maxed out

**Example Analysis**:
```
Stage 1-8 (100-750 users): Error rate < 2%, p95 < 3s ✓ Healthy
Stage 9-10 (1000 users): Error rate 4%, p95 5s ✓ Acceptable
Stage 11-12 (1250 users): Error rate 8%, p95 12s ✗ Breaking point
Stage 13-14 (1500 users): Error rate 15%, p95 25s ✗ System overload
```

**Breaking Point**: ~1100 users (between 1000 and 1250)

### 3. Analyze Degradation Patterns

**Graceful Degradation** (Good):
- Response times increase gradually
- Error rate increases slowly
- System remains responsive
- Recovers when load decreases

**Catastrophic Failure** (Bad):
- Sudden spike in errors
- Complete loss of responsiveness
- System crashes or hangs
- Requires restart to recover

### 4. Identify Bottlenecks

Review system metrics to identify limiting resources:

**CPU Bottleneck**:
- CPU usage at 100%
- Response times increase linearly with load
- **Solution**: Optimize algorithms, add more CPU cores

**Memory Bottleneck**:
- Memory usage at maximum
- Swap usage increasing
- Out of memory errors
- **Solution**: Increase RAM, fix memory leaks

**Database Bottleneck**:
- Database CPU or I/O maxed out
- Connection pool exhausted
- Slow query logs show long-running queries
- **Solution**: Optimize queries, add indexes, scale database

**Network Bottleneck**:
- Network bandwidth saturated
- High packet loss
- Connection timeouts
- **Solution**: Increase bandwidth, optimize payload sizes

### 5. Document Findings

Create a stress test results document with:

**Executive Summary**:
- Breaking point (number of users)
- Degradation behavior (graceful vs. catastrophic)
- Key bottlenecks identified
- Recommendations

**Detailed Metrics**:
- Response time percentiles at each load level
- Error rates at each load level
- Resource utilization graphs
- Throughput measurements

**Bottleneck Analysis**:
- Which resources limited scalability
- Evidence from monitoring data
- Root cause analysis

**Recommendations**:
- Infrastructure improvements needed
- Code optimizations required
- Configuration tuning suggestions
- Scaling strategy

## Example Results Template

```markdown
# Stress Test Results

**Test Date**: 2026-02-15
**Test Duration**: 60 minutes
**Maximum Load**: 1500 concurrent users

## Executive Summary

- **Breaking Point**: ~1100 concurrent users
- **Degradation**: Graceful (error rate increased gradually)
- **Primary Bottleneck**: Database connection pool
- **Status**: ✓ System handles 1000+ users as required

## Metrics by Load Level

| Users | Error Rate | p95 Response Time | Throughput | Status |
|-------|------------|-------------------|------------|--------|
| 100 | 0.5% | 800ms | 150 req/s | ✓ Healthy |
| 300 | 1.2% | 1.5s | 400 req/s | ✓ Healthy |
| 500 | 2.1% | 2.8s | 650 req/s | ✓ Healthy |
| 750 | 3.5% | 4.2s | 900 req/s | ✓ Acceptable |
| 1000 | 4.8% | 6.5s | 1100 req/s | ✓ Acceptable |
| 1250 | 8.2% | 12.3s | 1150 req/s | ✗ Degraded |
| 1500 | 15.7% | 24.8s | 1100 req/s | ✗ Overloaded |

## Bottleneck Analysis

### Database Connection Pool
- **Evidence**: Connection pool exhaustion at 1100 users
- **Impact**: Requests waiting for available connections
- **Recommendation**: Increase pool size from 20 to 50 connections

### Query Performance
- **Evidence**: Slow query logs show asset search taking 2-5s
- **Impact**: Blocks connections, reduces throughput
- **Recommendation**: Add index on assets(name, price, status)

### API Response Caching
- **Evidence**: Same queries repeated frequently
- **Impact**: Unnecessary database load
- **Recommendation**: Implement Redis caching for asset listings

## Recommendations

### Immediate (Required for Production)
1. Increase database connection pool to 50
2. Add missing database indexes
3. Implement caching for frequently accessed data

### Short-term (Performance Optimization)
1. Optimize asset search query
2. Add database read replicas
3. Implement connection pooling at application level

### Long-term (Scalability)
1. Implement horizontal scaling (multiple backend instances)
2. Add load balancer
3. Consider database sharding for large datasets

## Conclusion

The system successfully handles 1000+ concurrent users as required by Requirement 7.3. The breaking point is approximately 1100 users, with graceful degradation observed. Primary bottleneck is database connection pool, which can be addressed with configuration changes and query optimization.

**Status**: ✓ PASSED - System meets stress test requirements
```

## Troubleshooting

### Test Fails to Start

**Problem**: k6 not found
```
Solution: Install k6 (see Prerequisites section)
```

**Problem**: Cannot connect to server
```
Solution: Ensure backend is running on the specified URL
Check: curl http://localhost:8080/health
```

### High Error Rates from Start

**Problem**: Error rate > 10% even at low load
```
Possible Causes:
- Backend not fully started
- Database not accessible
- Configuration errors

Solution: Check backend logs for errors
```

### System Crashes During Test

**Problem**: Backend crashes or becomes unresponsive
```
Possible Causes:
- Out of memory
- Unhandled panic
- Database connection failure

Solution: 
1. Check system resources
2. Review backend logs
3. Restart backend and try with lower max load
```

### Inconsistent Results

**Problem**: Results vary significantly between runs
```
Possible Causes:
- Background processes consuming resources
- Database not in consistent state
- Network issues

Solution:
1. Run on dedicated test environment
2. Reset database between runs
3. Ensure no other load on system
```

## Best Practices

1. **Run on Dedicated Environment**
   - Use staging or test environment
   - Don't run on production
   - Ensure no other load on system

2. **Prepare for Failure**
   - Have recovery procedures ready
   - Monitor system closely
   - Be ready to stop test if needed

3. **Document Everything**
   - Record system configuration
   - Save all metrics and logs
   - Document any issues encountered

4. **Iterate and Improve**
   - Run test multiple times
   - Make improvements between runs
   - Track progress over time

5. **Share Results**
   - Share findings with team
   - Discuss bottlenecks and solutions
   - Plan improvements together

## Next Steps

After completing the stress test:

1. ✓ Document results in STRESS_TEST_RESULTS.md
2. ✓ Identify and prioritize bottlenecks
3. ✓ Create tickets for performance improvements
4. ✓ Implement recommended optimizations
5. ✓ Re-run test to validate improvements
6. ✓ Update capacity planning based on findings

## Related Tests

- **Normal Load Test** (`run-normal-load.sh`): 100 users, 30 minutes
- **Peak Load Test** (`run-peak-load.sh`): 500 users, 15 minutes
- **Endurance Test** (Task 9.5): 50 users, 24 hours

## References

- [k6 Documentation](https://k6.io/docs/)
- [Load Testing Best Practices](https://k6.io/docs/testing-guides/load-testing-best-practices/)
- [Stress Testing Guide](https://k6.io/docs/test-types/stress-testing/)
- Requirement 7.3: Load Testing Infrastructure
