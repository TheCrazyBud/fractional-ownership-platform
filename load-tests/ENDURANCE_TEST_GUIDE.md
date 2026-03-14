# Endurance Test Guide

## Overview

The endurance test (also known as a soak test) runs 50 concurrent users for 24 hours to detect memory leaks, connection leaks, and other long-term stability issues that only appear under sustained load.

## Purpose

Endurance testing validates that the system can:
- Maintain stable performance over extended periods
- Properly manage resources (memory, connections, file handles)
- Avoid memory leaks and resource exhaustion
- Handle continuous load without degradation
- Recover from transient issues automatically

## Test Configuration

### Load Profile
- **Duration**: 24 hours (23h50m sustained + 10m ramp)
- **Concurrent Users**: 50 (moderate, sustainable load)
- **Ramp-up**: 5 minutes
- **Ramp-down**: 5 minutes
- **User Behavior**: 70% browse, 20% invest, 10% portfolio

### Why 50 Users?
- Moderate load that's sustainable for 24 hours
- Sufficient to expose resource leaks
- Low enough to avoid overwhelming the system
- Represents typical overnight/weekend traffic

### Why 24 Hours?
- Memory leaks often take hours to manifest
- Connection pool issues accumulate over time
- Garbage collection patterns emerge
- Caching behavior stabilizes
- Background jobs run multiple cycles

## What We're Testing

### 1. Memory Leaks
**Symptoms**:
- Gradually increasing response times
- Growing memory usage over time
- Eventually: Out of memory errors

**Detection**:
- Monitor `memory_leak_indicator` metric (should stay near 1.0)
- Track server memory usage (should be stable)
- Watch for increasing response times

### 2. Database Connection Leaks
**Symptoms**:
- Connection pool exhaustion
- "Too many connections" errors
- Increasing connection wait times

**Detection**:
- Monitor `connection_pool_utilization` (should not approach 100%)
- Track database connection count (should be stable)
- Watch for connection timeout errors

### 3. Resource Exhaustion
**Symptoms**:
- File handle exhaustion
- Thread pool exhaustion
- Disk space issues

**Detection**:
- Monitor system resource metrics
- Track open file descriptors
- Watch for resource-related errors

### 4. Performance Degradation
**Symptoms**:
- Gradually increasing response times
- Decreasing throughput
- Increasing error rates

**Detection**:
- Compare response times: hour 1 vs hour 24
- Track p95/p99 response times over time
- Monitor error rate trends

## Running the Test

### Prerequisites

1. **System Resources**:
   - Sufficient memory (8GB+ recommended)
   - Adequate disk space for logs
   - Stable network connection

2. **Monitoring Setup**:
   - Application monitoring (Datadog, New Relic, etc.)
   - Server metrics (CPU, memory, disk)
   - Database metrics (connections, queries)
   - Log aggregation (ELK, Splunk, etc.)

3. **Alerting**:
   - Critical error alerts
   - Resource exhaustion alerts
   - Performance degradation alerts
   - On-call engineer available

4. **Test Environment**:
   - Production-like infrastructure
   - Realistic data volumes
   - All services running
   - Background jobs enabled

### Quick Start

**Linux/macOS**:
```bash
cd load-tests
./run-endurance-test.sh
```

**Windows (PowerShell)**:
```powershell
cd load-tests
.\run-endurance-test.ps1
```

### Manual Execution

```bash
cd load-tests
k6 run \
  --out json=results/endurance-results.json \
  --summary-export=results/endurance-summary.json \
  scenarios/endurance-test.js
```

### Environment Variables

```bash
# API base URL
export BASE_URL=http://localhost:8080

# Frontend URL
export FRONTEND_URL=http://localhost:3000
```

## Monitoring During the Test

### Hourly Checkpoints

The test logs checkpoints every hour:
```
========================================
CHECKPOINT: Hour 12 of 24
========================================
Elapsed time: 12 hours
Current response time: 450ms
Response time vs baseline: 1.05x
Estimated pool utilization: 45.2%
========================================
```

### Key Metrics to Watch

1. **Response Time Trend**:
   - Should remain stable over 24 hours
   - Small variations are normal
   - Steady increase indicates memory leak

2. **Memory Leak Indicator**:
   - Ratio of current to baseline response time
   - Should stay near 1.0
   - > 1.5 indicates potential issue
   - > 2.0 indicates serious problem

3. **Connection Pool Utilization**:
   - Should remain below 80%
   - Approaching 100% indicates leak
   - Sustained 100% causes failures

4. **Error Rate**:
   - Should remain < 1%
   - Increasing trend indicates degradation
   - Sudden spikes may indicate issues

5. **Long-Running Requests**:
   - Requests taking > 10 seconds
   - Should be minimal (< 100 total)
   - Increasing count indicates problems

### Server Metrics to Monitor

**Application Server**:
- Memory usage (RSS, heap)
- CPU usage
- Thread count
- Open file descriptors
- Network connections

**Database**:
- Active connections
- Connection pool size
- Query execution time
- Lock wait time
- Cache hit ratio

**System**:
- Available memory
- Disk I/O
- Network throughput
- Load average

## Analyzing Results

### After Test Completion

1. **Review k6 Summary**:
```bash
cat results/endurance-*/summary.json
```

2. **Generate HTML Report**:
```bash
k6 report results/endurance-*/results.json --output results/report.html
```

3. **Check Key Metrics**:
```bash
# Extract memory leak indicator
jq '.metrics.memory_leak_indicator' results/endurance-*/summary.json

# Extract connection pool utilization
jq '.metrics.connection_pool_utilization' results/endurance-*/summary.json

# Extract error counts
jq '.metrics.http_req_failed' results/endurance-*/summary.json
```

### Success Criteria

✅ **PASS** if:
- Response times remain stable (< 20% increase)
- Memory leak indicator stays < 1.5
- Connection pool utilization stays < 80%
- Error rate remains < 1%
- No timeout errors
- Long-running requests < 100

❌ **FAIL** if:
- Response times increase > 50%
- Memory leak indicator > 2.0
- Connection pool exhaustion
- Error rate > 5%
- Frequent timeout errors
- System crashes or restarts

### Common Issues and Solutions

#### Issue: Increasing Response Times

**Symptoms**:
- Response times grow steadily over 24 hours
- Memory leak indicator > 1.5

**Possible Causes**:
- Memory leak in application code
- Unbounded cache growth
- Connection leak
- Resource leak (file handles, threads)

**Investigation**:
1. Check application memory usage trend
2. Review heap dumps at different times
3. Check for unclosed resources
4. Review caching configuration
5. Profile memory allocation

**Solutions**:
- Fix memory leaks in code
- Implement cache eviction policies
- Ensure proper resource cleanup
- Add connection pooling limits
- Tune garbage collection

#### Issue: Connection Pool Exhaustion

**Symptoms**:
- Connection pool utilization approaches 100%
- "Too many connections" errors
- Increasing connection wait times

**Possible Causes**:
- Connections not being returned to pool
- Pool size too small
- Long-running transactions
- Connection leaks

**Investigation**:
1. Check database connection count
2. Review connection pool configuration
3. Check for long-running queries
4. Look for unclosed connections in code

**Solutions**:
- Fix connection leaks
- Increase pool size
- Add connection timeouts
- Optimize long-running queries
- Implement connection retry logic

#### Issue: Gradual Performance Degradation

**Symptoms**:
- Response times increase gradually
- Throughput decreases over time
- No obvious memory or connection issues

**Possible Causes**:
- Database query performance degradation
- Index fragmentation
- Log file growth
- Cache pollution
- Background job interference

**Investigation**:
1. Check database query performance
2. Review slow query logs
3. Check disk space and I/O
4. Review background job schedules
5. Analyze cache hit rates

**Solutions**:
- Optimize slow queries
- Rebuild indexes
- Implement log rotation
- Tune cache eviction
- Adjust background job timing

## Best Practices

### Before the Test

1. **Establish Baseline**:
   - Run shorter tests first
   - Document normal performance
   - Set realistic thresholds

2. **Prepare Monitoring**:
   - Set up dashboards
   - Configure alerts
   - Test alert delivery

3. **Plan for Issues**:
   - Have rollback plan
   - Document escalation procedures
   - Ensure on-call coverage

### During the Test

1. **Monitor Regularly**:
   - Check hourly checkpoints
   - Review dashboards every few hours
   - Respond to alerts promptly

2. **Don't Interfere**:
   - Avoid deployments during test
   - Don't restart services
   - Let the test run uninterrupted

3. **Document Observations**:
   - Note any anomalies
   - Record metric trends
   - Capture screenshots

### After the Test

1. **Analyze Thoroughly**:
   - Review all metrics
   - Compare to baseline
   - Identify trends

2. **Document Findings**:
   - Create test report
   - Document issues found
   - Recommend improvements

3. **Take Action**:
   - Fix identified issues
   - Optimize performance
   - Re-test after fixes

## Reporting Template

```markdown
# Endurance Test Results

## Test Information
- **Date**: YYYY-MM-DD
- **Duration**: 24 hours
- **Concurrent Users**: 50
- **Environment**: Production-like staging

## Summary
- **Status**: PASS/FAIL
- **Overall Health**: Excellent/Good/Fair/Poor

## Key Metrics

### Response Times
- Hour 1 p95: XXXms
- Hour 24 p95: XXXms
- Change: +X%

### Memory Leak Indicator
- Average: X.XX
- Maximum: X.XX
- Trend: Stable/Increasing/Decreasing

### Connection Pool
- Average Utilization: XX%
- Maximum Utilization: XX%
- Exhaustion Events: X

### Error Rate
- Overall: X.XX%
- Timeout Errors: X
- Long-Running Requests: X

## Issues Found

### Issue 1: [Title]
- **Severity**: Critical/High/Medium/Low
- **Description**: ...
- **Impact**: ...
- **Recommendation**: ...

## Recommendations

1. ...
2. ...
3. ...

## Conclusion

[Summary of test results and readiness assessment]
```

## Next Steps

After completing the endurance test:

1. **Document Results**: Create test report using template above
2. **Fix Issues**: Address any problems found
3. **Optimize**: Implement performance improvements
4. **Re-test**: Run endurance test again after fixes
5. **Production Readiness**: Assess if system is ready for production

## Resources

- [k6 Endurance Testing Guide](https://k6.io/docs/test-types/soak-testing/)
- [Memory Leak Detection](https://k6.io/docs/using-k6/metrics/)
- [Performance Monitoring Best Practices](https://k6.io/docs/testing-guides/automated-performance-testing/)

## Support

For questions or issues:
1. Review k6 documentation
2. Check application logs
3. Review monitoring dashboards
4. Contact the performance engineering team
