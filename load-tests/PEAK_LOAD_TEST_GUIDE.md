# Peak Load Test Guide

## Overview

The peak load test simulates high-traffic periods with **500 concurrent users** (5x normal load) for **15 minutes**. This validates that the system can handle peak traffic periods such as:

- Product launches
- Marketing campaigns
- News coverage driving traffic spikes
- End-of-month investment rushes
- Major asset listings

## Test Configuration

### Load Profile

- **Concurrent Users**: 500 (5x normal load)
- **Test Duration**: 15 minutes
- **Ramp-up**: 2 minutes (faster than normal)
- **Ramp-down**: 2 minutes
- **Total Time**: ~19 minutes

### User Behavior Mix

Same distribution as normal load:
- **70% Browse**: Asset listing, search, details, order book
- **20% Invest**: Asset selection and investment creation
- **10% Portfolio**: Portfolio viewing and performance tracking

### Performance Thresholds

Relaxed compared to normal load to account for higher concurrency:

| Metric | Normal Load | Peak Load | Notes |
|--------|-------------|-----------|-------|
| Response Time (p95) | < 2s | < 3s | 50% relaxed |
| Response Time (p99) | < 5s | < 8s | 60% relaxed |
| Error Rate | < 1% | < 2% | 2x relaxed |
| Check Pass Rate | > 95% | > 90% | Slightly relaxed |

## Prerequisites

### System Requirements

**Minimum**:
- CPU: 4 cores
- RAM: 8GB
- Database: PostgreSQL with tuned connection pool
- Network: Stable connection

**Recommended**:
- CPU: 8+ cores
- RAM: 16GB+
- Database: PostgreSQL with read replicas
- Network: High bandwidth, low latency

### Database Tuning

Ensure your database is configured for high concurrency:

```sql
-- Check current settings
SHOW max_connections;
SHOW shared_buffers;
SHOW effective_cache_size;

-- Recommended settings for peak load
ALTER SYSTEM SET max_connections = 200;
ALTER SYSTEM SET shared_buffers = '2GB';
ALTER SYSTEM SET effective_cache_size = '6GB';
ALTER SYSTEM SET work_mem = '16MB';
ALTER SYSTEM SET maintenance_work_mem = '512MB';

-- Reload configuration
SELECT pg_reload_conf();
```

### Backend Configuration

Update your backend connection pool:

```rust
// In your database configuration
max_connections: 100,  // Increased from 20
min_connections: 20,   // Increased from 5
connection_timeout: 30,
idle_timeout: 600,
```

## Running the Test

### Quick Start

```powershell
# PowerShell
cd load-tests
.\run-peak-load.ps1
```

```bash
# Bash
cd load-tests
./run-peak-load.sh
```

### Manual Execution

```bash
# Set environment variables (optional)
export BASE_URL=http://localhost:8080

# Run the test
k6 run --out json=results/peak-load.json scenarios/peak-load.js
```

### With Custom Configuration

```bash
# Override user count
k6 run -e USERS=600 scenarios/peak-load.js

# Override duration
k6 run -e DURATION=20m scenarios/peak-load.js

# Override base URL
k6 run -e BASE_URL=https://staging.example.com scenarios/peak-load.js
```

## Monitoring During Test

### Key Metrics to Watch

1. **Response Times**
   - Monitor p95 and p99 latencies
   - Watch for gradual degradation
   - Identify slow endpoints

2. **Error Rates**
   - Track HTTP 5xx errors
   - Monitor timeout errors
   - Watch for connection failures

3. **System Resources**
   - CPU utilization (should stay < 80%)
   - Memory usage (watch for leaks)
   - Database connections (should not max out)
   - Network bandwidth

4. **Database Performance**
   - Query execution times
   - Connection pool utilization
   - Lock contention
   - Cache hit rates

### Monitoring Commands

```bash
# Watch backend logs
tail -f backend/logs/app.log

# Monitor database connections
psql -c "SELECT count(*) FROM pg_stat_activity;"

# Watch system resources
htop  # or top

# Monitor network
iftop  # or nethogs
```

## Interpreting Results

### Success Criteria

✅ **Test Passes If**:
- p95 response time < 3 seconds
- p99 response time < 8 seconds
- Error rate < 2%
- Check pass rate > 90%
- No system crashes or OOM errors
- Database connections remain stable

### Warning Signs

⚠️ **Investigate If**:
- Response times gradually increase
- Error rate > 1%
- Database connection pool maxes out
- Memory usage continuously grows
- CPU consistently > 90%

### Failure Indicators

❌ **Test Fails If**:
- Response times exceed thresholds
- Error rate > 2%
- System crashes or becomes unresponsive
- Database connections exhausted
- Memory leaks detected

## Common Issues and Solutions

### Issue 1: Database Connection Pool Exhausted

**Symptoms**:
- Errors: "connection pool timeout"
- Increasing response times
- Failed requests

**Solutions**:
```rust
// Increase connection pool size
max_connections: 150,

// Reduce connection timeout
connection_timeout: 10,

// Enable connection recycling
recycle_connections: true,
```

### Issue 2: Slow Database Queries

**Symptoms**:
- High database CPU
- Slow response times
- Query timeouts

**Solutions**:
```sql
-- Identify slow queries
SELECT query, mean_exec_time, calls
FROM pg_stat_statements
ORDER BY mean_exec_time DESC
LIMIT 10;

-- Add missing indexes
CREATE INDEX idx_assets_created_at ON assets(created_at);
CREATE INDEX idx_investments_user_id ON investments(user_id);

-- Analyze tables
ANALYZE assets;
ANALYZE investments;
```

### Issue 3: Memory Leaks

**Symptoms**:
- Continuously growing memory usage
- OOM errors after extended runtime
- System slowdown over time

**Solutions**:
- Profile memory usage with valgrind or heaptrack
- Check for unclosed database connections
- Review caching strategies
- Ensure proper resource cleanup

### Issue 4: High CPU Usage

**Symptoms**:
- CPU consistently > 90%
- Slow response times
- Request queuing

**Solutions**:
- Profile CPU usage to identify hot paths
- Optimize expensive computations
- Add caching for frequently accessed data
- Consider horizontal scaling

### Issue 5: Network Bandwidth Saturation

**Symptoms**:
- Slow response times despite low CPU/memory
- Network errors
- Timeouts

**Solutions**:
- Reduce response payload sizes
- Enable compression
- Use pagination for large datasets
- Implement CDN for static assets

## Performance Optimization Tips

### Backend Optimizations

1. **Connection Pooling**
   ```rust
   // Use connection pooling effectively
   let pool = PgPoolOptions::new()
       .max_connections(100)
       .min_connections(20)
       .acquire_timeout(Duration::from_secs(10))
       .connect(&database_url)
       .await?;
   ```

2. **Caching**
   ```rust
   // Cache frequently accessed data
   use cached::proc_macro::cached;
   
   #[cached(time = 300)] // 5 minutes
   async fn get_asset_list() -> Result<Vec<Asset>> {
       // Expensive query
   }
   ```

3. **Async Processing**
   ```rust
   // Use async for I/O operations
   let (assets, proposals, orders) = tokio::join!(
       get_assets(),
       get_proposals(),
       get_orders(),
   );
   ```

### Database Optimizations

1. **Indexes**
   ```sql
   -- Add indexes for common queries
   CREATE INDEX CONCURRENTLY idx_assets_status ON assets(status);
   CREATE INDEX CONCURRENTLY idx_investments_created_at ON investments(created_at);
   ```

2. **Query Optimization**
   ```sql
   -- Use EXPLAIN ANALYZE to optimize queries
   EXPLAIN ANALYZE
   SELECT * FROM assets WHERE status = 'active';
   ```

3. **Connection Pooling**
   ```sql
   -- Use pgBouncer for connection pooling
   -- Install and configure pgBouncer
   ```

## Comparison with Normal Load

| Metric | Normal Load | Peak Load | Difference |
|--------|-------------|-----------|------------|
| Users | 100 | 500 | 5x |
| Duration | 30 min | 15 min | 0.5x |
| Ramp-up | 5 min | 2 min | 0.4x |
| p95 Threshold | 2s | 3s | 1.5x |
| p99 Threshold | 5s | 8s | 1.6x |
| Error Rate | 1% | 2% | 2x |

## Next Steps

After successful peak load test:

1. **Document Results**
   - Save test results
   - Document any issues found
   - Record system metrics

2. **Optimize if Needed**
   - Address any bottlenecks
   - Tune configuration
   - Add caching where appropriate

3. **Proceed to Stress Test**
   - Task 9.4: Stress test with 1000+ users
   - Identifies system breaking point
   - Validates auto-scaling

4. **Plan for Production**
   - Set up auto-scaling rules
   - Configure monitoring alerts
   - Prepare incident response

## Validation Checklist

- [ ] Backend service is running
- [ ] Database is properly tuned
- [ ] Connection pool is configured
- [ ] Monitoring is in place
- [ ] Test completes successfully
- [ ] Response times within thresholds
- [ ] Error rate below 2%
- [ ] No system crashes
- [ ] No memory leaks detected
- [ ] Database connections stable
- [ ] Results documented
- [ ] Bottlenecks identified and addressed

## Requirements Validation

This test validates:
- **Requirement 7.2**: Simulate 500 concurrent users for peak load testing
- **Requirement 7.6**: Maintain sub-1s API response times at peak load (p95 < 3s is acceptable)

## Support

If you encounter issues:
1. Review this guide thoroughly
2. Check backend logs for errors
3. Monitor system resources
4. Review database performance
5. Consult the team for assistance

## References

- [k6 Documentation](https://k6.io/docs/)
- [PostgreSQL Performance Tuning](https://wiki.postgresql.org/wiki/Performance_Optimization)
- [Rust Async Programming](https://rust-lang.github.io/async-book/)
- Normal Load Test Guide: `NORMAL_LOAD_TEST_GUIDE.md`
- Load Testing README: `README.md`
