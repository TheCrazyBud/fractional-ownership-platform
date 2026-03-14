# Performance Analysis and Optimization Guide

## Overview

This guide provides comprehensive instructions for analyzing load test results, identifying performance bottlenecks, and optimizing the co-ownership marketplace platform for production readiness.

## Prerequisites

- Completed load tests (normal, peak, stress, endurance)
- Access to monitoring dashboards (Datadog, CloudWatch)
- Database access for query analysis
- Backend service logs

## Performance Analysis Workflow

### 1. Collect Load Test Results

After running each load test scenario, collect the following metrics:

**Response Time Metrics:**
- p50 (median) response time
- p95 response time
- p99 response time
- Maximum response time

**Throughput Metrics:**
- Requests per second (RPS)
- Successful requests
- Failed requests
- Error rate percentage

**Resource Utilization:**
- CPU usage (average, peak)
- Memory usage (average, peak)
- Database connections (active, idle, max)
- Network I/O

**Database Metrics:**
- Query execution time
- Slow query count
- Connection pool utilization
- Lock wait time
- Transaction rollback rate

### 2. Identify Performance Bottlenecks

Use the analysis script to identify bottlenecks:

```bash
# Run performance analysis
node analyze-performance.js --results-dir ./results --output bottlenecks.json
```

**Common Bottleneck Indicators:**

**API Response Time Issues:**
- p95 > 500ms at normal load → Backend optimization needed
- p95 > 1s at peak load → Scaling or caching needed
- Increasing response time over endurance test → Memory leak

**Database Issues:**
- Connection pool utilization > 80% → Increase pool size
- Slow queries (>100ms) → Add indexes or optimize queries
- High lock wait time → Review transaction isolation levels
- Connection timeouts → Increase pool size or optimize queries

**Memory Issues:**
- Steadily increasing memory usage → Memory leak
- Sudden memory spikes → Large object allocations
- Out of memory errors → Increase instance size

**CPU Issues:**
- CPU > 80% sustained → Optimize algorithms or scale horizontally
- CPU spikes during specific operations → Profile hot paths

### 3. Database Query Optimization

#### Identify Slow Queries

**PostgreSQL Slow Query Log:**
```sql
-- Enable slow query logging (if not already enabled)
ALTER SYSTEM SET log_min_duration_statement = 100; -- Log queries > 100ms
SELECT pg_reload_conf();

-- View slow queries
SELECT 
    query,
    calls,
    total_exec_time,
    mean_exec_time,
    max_exec_time
FROM pg_stat_statements
WHERE mean_exec_time > 100
ORDER BY mean_exec_time DESC
LIMIT 20;
```

#### Common Query Optimizations

**1. Add Missing Indexes:**
```sql
-- Identify missing indexes
SELECT 
    schemaname,
    tablename,
    attname,
    n_distinct,
    correlation
FROM pg_stats
WHERE schemaname = 'public'
AND n_distinct > 100
AND correlation < 0.1;

-- Example: Add index for investment limit queries
CREATE INDEX CONCURRENTLY idx_investment_tracking_user_date 
ON investment_limit_tracking(user_id, investment_date DESC);

-- Example: Add composite index for asset searches
CREATE INDEX CONCURRENTLY idx_assets_status_created 
ON assets(status, created_at DESC) 
WHERE status = 'ACTIVE';
```

**2. Optimize N+1 Query Problems:**
```rust
// BEFORE: N+1 queries
let assets = asset_repo.get_all().await?;
for asset in assets {
    let owner = user_repo.get_by_id(asset.owner_id).await?; // N queries
}

// AFTER: Single query with JOIN
let assets_with_owners = asset_repo.get_all_with_owners().await?;
```

**3. Use Connection Pooling Efficiently:**
```rust
// Configure optimal pool size
let pool = PgPoolOptions::new()
    .max_connections(20) // Start with 20, adjust based on load
    .min_connections(5)
    .acquire_timeout(Duration::from_secs(3))
    .idle_timeout(Duration::from_secs(600))
    .max_lifetime(Duration::from_secs(1800))
    .connect(&database_url)
    .await?;
```

**4. Implement Query Result Caching:**
```rust
// Cache frequently accessed, rarely changing data
use cached::proc_macro::cached;

#[cached(time = 300, result = true)] // Cache for 5 minutes
pub async fn get_active_assets() -> Result<Vec<Asset>, AppError> {
    // Query database
}
```

### 4. Database Connection Pool Tuning

#### Calculate Optimal Pool Size

**Formula:**
```
connections = ((core_count * 2) + effective_spindle_count)
```

For typical deployment:
- 4 CPU cores
- SSD storage (effective_spindle_count = 1)
- Optimal pool size = (4 * 2) + 1 = 9 connections per instance

**Recommended Settings:**
```rust
// backend/src/config.rs
pub struct DatabaseConfig {
    pub max_connections: u32,      // 20 (allows headroom)
    pub min_connections: u32,      // 5 (maintain warm connections)
    pub acquire_timeout_secs: u64, // 3 (fail fast)
    pub idle_timeout_secs: u64,    // 600 (10 minutes)
    pub max_lifetime_secs: u64,    // 1800 (30 minutes)
}
```

#### Monitor Connection Pool Health

```sql
-- Check current connections
SELECT 
    count(*) as total_connections,
    count(*) FILTER (WHERE state = 'active') as active,
    count(*) FILTER (WHERE state = 'idle') as idle,
    count(*) FILTER (WHERE state = 'idle in transaction') as idle_in_transaction
FROM pg_stat_activity
WHERE datname = 'marketplace';

-- Check for connection leaks
SELECT 
    pid,
    usename,
    application_name,
    state,
    state_change,
    now() - state_change as duration
FROM pg_stat_activity
WHERE state = 'idle in transaction'
AND now() - state_change > interval '5 minutes';
```

### 5. Backend Service Optimization

#### Implement Caching Strategy

**1. Application-Level Caching:**
```rust
// Use Redis for distributed caching
use redis::AsyncCommands;

pub async fn get_asset_with_cache(
    asset_id: Uuid,
    redis: &mut redis::aio::Connection,
    db: &PgPool,
) -> Result<Asset, AppError> {
    let cache_key = format!("asset:{}", asset_id);
    
    // Try cache first
    if let Ok(cached) = redis.get::<_, String>(&cache_key).await {
        if let Ok(asset) = serde_json::from_str(&cached) {
            return Ok(asset);
        }
    }
    
    // Cache miss - query database
    let asset = asset_repo.get_by_id(asset_id, db).await?;
    
    // Store in cache (5 minute TTL)
    let serialized = serde_json::to_string(&asset)?;
    redis.set_ex(&cache_key, serialized, 300).await?;
    
    Ok(asset)
}
```

**2. HTTP Response Caching:**
```rust
// Add cache headers for static content
use actix_web::http::header::{CacheControl, CacheDirective};

pub async fn get_asset_list() -> HttpResponse {
    let assets = fetch_assets().await?;
    
    HttpResponse::Ok()
        .insert_header(CacheControl(vec![
            CacheDirective::Public,
            CacheDirective::MaxAge(300), // 5 minutes
        ]))
        .json(assets)
}
```

#### Optimize Async Operations

**1. Parallel Processing:**
```rust
// BEFORE: Sequential processing
for user_id in user_ids {
    send_notification(user_id).await?;
}

// AFTER: Parallel processing
use futures::future::join_all;

let futures = user_ids.iter().map(|id| send_notification(*id));
join_all(futures).await;
```

**2. Batch Database Operations:**
```rust
// BEFORE: Individual inserts
for record in records {
    db.execute("INSERT INTO ...", &[record]).await?;
}

// AFTER: Batch insert
let query = "INSERT INTO ... VALUES " + 
    records.iter().map(|_| "(?, ?, ?)").collect::<Vec<_>>().join(", ");
db.execute(&query, &params).await?;
```

### 6. Auto-Scaling Configuration

#### AWS ECS Auto-Scaling

**Target Tracking Scaling Policy:**
```yaml
# ecs-autoscaling.yaml
ScalingPolicy:
  Type: AWS::ApplicationAutoScaling::ScalingPolicy
  Properties:
    PolicyName: backend-cpu-scaling
    PolicyType: TargetTrackingScaling
    ScalingTargetId: !Ref ScalableTarget
    TargetTrackingScalingPolicyConfiguration:
      TargetValue: 70.0  # Target 70% CPU utilization
      PredefinedMetricSpecification:
        PredefinedMetricType: ECSServiceAverageCPUUtilization
      ScaleInCooldown: 300   # 5 minutes
      ScaleOutCooldown: 60   # 1 minute
```

**Step Scaling Policy (for rapid scaling):**
```yaml
StepScalingPolicy:
  Type: AWS::ApplicationAutoScaling::ScalingPolicy
  Properties:
    PolicyName: backend-request-scaling
    PolicyType: StepScaling
    ScalingTargetId: !Ref ScalableTarget
    StepScalingPolicyConfiguration:
      AdjustmentType: PercentChangeInCapacity
      Cooldown: 60
      MetricAggregationType: Average
      StepAdjustments:
        - MetricIntervalLowerBound: 0
          MetricIntervalUpperBound: 10
          ScalingAdjustment: 10  # Add 10% capacity
        - MetricIntervalLowerBound: 10
          MetricIntervalUpperBound: 20
          ScalingAdjustment: 20  # Add 20% capacity
        - MetricIntervalLowerBound: 20
          ScalingAdjustment: 30  # Add 30% capacity
```

#### Database Auto-Scaling (RDS)

**Enable RDS Auto-Scaling:**
```bash
aws rds modify-db-instance \
    --db-instance-identifier marketplace-prod \
    --max-allocated-storage 1000 \
    --apply-immediately
```

**Read Replica Auto-Scaling:**
```yaml
# Add read replicas for read-heavy workloads
ReadReplica1:
  Type: AWS::RDS::DBInstance
  Properties:
    SourceDBInstanceIdentifier: !Ref PrimaryDB
    DBInstanceClass: db.t3.large
    PubliclyAccessible: false
```

### 7. Performance Testing Validation

After implementing optimizations, re-run load tests to validate improvements:

```bash
# Run normal load test
./run-normal-load.sh

# Run peak load test
./run-peak-load.sh

# Compare results
node compare-results.js --before ./results/before --after ./results/after
```

**Success Criteria:**
- Normal load p95 < 500ms ✓
- Peak load p95 < 1s ✓
- Error rate < 0.1% ✓
- Database connection pool < 80% ✓
- Memory stable over 24h endurance test ✓
- Auto-scaling triggers within 2 minutes ✓

## Performance Optimization Checklist

### Database Optimization
- [ ] Identify and add missing indexes
- [ ] Optimize slow queries (>100ms)
- [ ] Implement query result caching
- [ ] Configure optimal connection pool size
- [ ] Enable connection pooling in application
- [ ] Review and optimize transaction isolation levels
- [ ] Implement read replicas for read-heavy queries
- [ ] Enable query plan caching

### Application Optimization
- [ ] Implement Redis caching for frequently accessed data
- [ ] Add HTTP response caching headers
- [ ] Optimize N+1 query problems
- [ ] Implement batch processing for bulk operations
- [ ] Use parallel processing for independent operations
- [ ] Optimize serialization/deserialization
- [ ] Implement request rate limiting
- [ ] Add circuit breakers for external services

### Infrastructure Optimization
- [ ] Configure ECS auto-scaling policies
- [ ] Enable RDS auto-scaling
- [ ] Configure CloudFront CDN for static assets
- [ ] Implement load balancer health checks
- [ ] Configure appropriate instance sizes
- [ ] Enable CloudWatch detailed monitoring
- [ ] Set up auto-scaling alarms
- [ ] Configure connection draining

### Monitoring and Alerting
- [ ] Set up performance dashboards
- [ ] Configure slow query alerts
- [ ] Set up connection pool utilization alerts
- [ ] Configure memory usage alerts
- [ ] Set up error rate alerts
- [ ] Configure auto-scaling event notifications
- [ ] Enable distributed tracing (X-Ray)
- [ ] Set up synthetic monitoring

## Common Performance Issues and Solutions

### Issue: High API Response Times

**Symptoms:**
- p95 response time > 1s
- Increasing response times under load

**Solutions:**
1. Add database indexes for frequently queried fields
2. Implement caching for read-heavy endpoints
3. Optimize N+1 queries with eager loading
4. Add read replicas for read-heavy workloads
5. Implement pagination for large result sets

### Issue: Database Connection Pool Exhaustion

**Symptoms:**
- "Connection pool timeout" errors
- Connection pool utilization > 90%
- Increasing connection wait times

**Solutions:**
1. Increase max_connections in pool configuration
2. Reduce connection acquisition timeout
3. Implement connection retry logic
4. Review and fix connection leaks
5. Optimize long-running queries
6. Implement connection pooling at application level

### Issue: Memory Leaks

**Symptoms:**
- Steadily increasing memory usage
- Out of memory errors after extended runtime
- Degrading performance over time

**Solutions:**
1. Profile application with memory profiler
2. Review and fix circular references
3. Implement proper resource cleanup
4. Use weak references where appropriate
5. Limit cache sizes with TTL and max entries
6. Review third-party library usage

### Issue: CPU Bottlenecks

**Symptoms:**
- CPU utilization > 80% sustained
- Slow response times during high load
- Auto-scaling not keeping up

**Solutions:**
1. Profile CPU-intensive code paths
2. Optimize algorithms and data structures
3. Implement caching to reduce computation
4. Use more efficient serialization formats
5. Offload heavy processing to background jobs
6. Scale horizontally with more instances

## Performance Monitoring Tools

### Application Performance Monitoring (APM)
- **Datadog APM**: Distributed tracing, service maps
- **New Relic**: Application performance insights
- **Sentry**: Error tracking and performance monitoring

### Database Monitoring
- **pganalyze**: PostgreSQL performance insights
- **CloudWatch RDS Metrics**: Database metrics and alarms
- **pg_stat_statements**: Query performance analysis

### Load Testing
- **k6**: Modern load testing tool
- **Gatling**: High-performance load testing
- **Artillery**: Simple, powerful load testing

### Profiling
- **perf**: Linux performance profiler
- **flamegraph**: Visualize profiling data
- **valgrind**: Memory profiling and leak detection

## Next Steps

1. Run all load tests and collect baseline metrics
2. Use analysis tools to identify bottlenecks
3. Implement optimizations based on findings
4. Re-run load tests to validate improvements
5. Configure auto-scaling policies
6. Set up monitoring and alerting
7. Document performance characteristics
8. Create performance regression tests

## References

- [PostgreSQL Performance Tuning](https://wiki.postgresql.org/wiki/Performance_Optimization)
- [Rust Performance Book](https://nnethercote.github.io/perf-book/)
- [AWS Auto Scaling Best Practices](https://docs.aws.amazon.com/autoscaling/ec2/userguide/as-scaling-simple-step.html)
- [Database Connection Pooling](https://www.postgresql.org/docs/current/runtime-config-connection.html)
