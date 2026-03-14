# Database Connection Pool Tuning Guide

## Overview

This guide provides detailed instructions for tuning the database connection pool in the co-ownership marketplace backend to optimize performance and prevent connection exhaustion.

## Connection Pool Architecture

The backend uses `sqlx` with PostgreSQL connection pooling. The pool manages a set of reusable database connections to minimize connection overhead and maximize throughput.

## Optimal Pool Size Calculation

### Formula

```
optimal_connections = ((core_count * 2) + effective_spindle_count)
```

### Example Calculation

For a typical production deployment:
- **CPU Cores**: 4
- **Storage**: SSD (effective_spindle_count = 1)
- **Calculation**: (4 * 2) + 1 = 9 connections per instance

**Recommended Settings:**
- **Min Connections**: 5 (maintain warm connections)
- **Max Connections**: 20 (allows headroom for spikes)
- **Acquire Timeout**: 3 seconds (fail fast)
- **Idle Timeout**: 10 minutes (reclaim idle connections)
- **Max Lifetime**: 30 minutes (prevent stale connections)

## Configuration Implementation

### Update `backend/src/config.rs`

```rust
use serde::Deserialize;
use std::time::Duration;

#[derive(Debug, Clone, Deserialize)]
pub struct DatabaseConfig {
    pub url: String,
    pub max_connections: u32,
    pub min_connections: u32,
    pub acquire_timeout_secs: u64,
    pub idle_timeout_secs: u64,
    pub max_lifetime_secs: u64,
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self {
            url: std::env::var("DATABASE_URL")
                .expect("DATABASE_URL must be set"),
            max_connections: 20,
            min_connections: 5,
            acquire_timeout_secs: 3,
            idle_timeout_secs: 600,  // 10 minutes
            max_lifetime_secs: 1800, // 30 minutes
        }
    }
}
```

### Update Database Pool Initialization

```rust
use sqlx::postgres::{PgPool, PgPoolOptions};
use std::time::Duration;

pub async fn create_pool(config: &DatabaseConfig) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(config.max_connections)
        .min_connections(config.min_connections)
        .acquire_timeout(Duration::from_secs(config.acquire_timeout_secs))
        .idle_timeout(Some(Duration::from_secs(config.idle_timeout_secs)))
        .max_lifetime(Some(Duration::from_secs(config.max_lifetime_secs)))
        .test_before_acquire(true) // Verify connection health
        .connect(&config.url)
        .await
}
```

### Environment Variables

Add to `.env` file:

```bash
# Database Configuration
DATABASE_URL=postgresql://user:password@localhost:5432/marketplace
DB_MAX_CONNECTIONS=20
DB_MIN_CONNECTIONS=5
DB_ACQUIRE_TIMEOUT_SECS=3
DB_IDLE_TIMEOUT_SECS=600
DB_MAX_LIFETIME_SECS=1800
```

## PostgreSQL Server Configuration

### Update `postgresql.conf`

```conf
# Connection Settings
max_connections = 200  # Total connections across all clients
superuser_reserved_connections = 3

# Memory Settings (for 8GB RAM server)
shared_buffers = 2GB              # 25% of RAM
effective_cache_size = 6GB        # 75% of RAM
work_mem = 16MB                   # Per-operation memory
maintenance_work_mem = 256MB      # For VACUUM, CREATE INDEX

# Query Planning
random_page_cost = 1.1            # For SSD storage
effective_io_concurrency = 200    # For SSD storage

# Write-Ahead Log
wal_buffers = 16MB
checkpoint_completion_target = 0.9
max_wal_size = 2GB
min_wal_size = 1GB

# Query Performance
shared_preload_libraries = 'pg_stat_statements'
pg_stat_statements.track = all
```

Apply changes:
```bash
sudo systemctl reload postgresql
```

## Connection Pool Monitoring

### Create Monitoring Queries

```sql
-- Current connection status
SELECT 
    count(*) as total,
    count(*) FILTER (WHERE state = 'active') as active,
    count(*) FILTER (WHERE state = 'idle') as idle,
    count(*) FILTER (WHERE state = 'idle in transaction') as idle_in_transaction,
    max(now() - state_change) FILTER (WHERE state = 'idle in transaction') as max_idle_duration
FROM pg_stat_activity
WHERE datname = 'marketplace';

-- Connection pool utilization over time
SELECT 
    date_trunc('minute', now()) as time,
    count(*) as connections,
    count(*) FILTER (WHERE state = 'active') as active
FROM pg_stat_activity
WHERE datname = 'marketplace'
GROUP BY time
ORDER BY time DESC
LIMIT 60;

-- Identify connection leaks
SELECT 
    pid,
    usename,
    application_name,
    client_addr,
    state,
    state_change,
    now() - state_change as duration,
    query
FROM pg_stat_activity
WHERE datname = 'marketplace'
AND state = 'idle in transaction'
AND now() - state_change > interval '5 minutes'
ORDER BY duration DESC;
```

### Application-Level Monitoring

Add metrics to track pool health:

```rust
use sqlx::PgPool;

pub struct PoolMetrics {
    pub size: u32,
    pub idle: u32,
    pub active: u32,
}

impl PoolMetrics {
    pub fn from_pool(pool: &PgPool) -> Self {
        Self {
            size: pool.size(),
            idle: pool.num_idle(),
            active: pool.size() - pool.num_idle(),
        }
    }

    pub fn utilization_percent(&self) -> f64 {
        if self.size == 0 {
            0.0
        } else {
            (self.active as f64 / self.size as f64) * 100.0
        }
    }
}

// Expose metrics endpoint
pub async fn pool_metrics(pool: web::Data<PgPool>) -> HttpResponse {
    let metrics = PoolMetrics::from_pool(&pool);
    HttpResponse::Ok().json(json!({
        "size": metrics.size,
        "idle": metrics.idle,
        "active": metrics.active,
        "utilization_percent": metrics.utilization_percent(),
    }))
}
```

## Connection Leak Prevention

### Best Practices

**1. Always Use Connection Guards:**
```rust
// GOOD: Connection automatically returned to pool
pub async fn get_user(pool: &PgPool, user_id: Uuid) -> Result<User, AppError> {
    let user = sqlx::query_as!(
        User,
        "SELECT * FROM users WHERE id = $1",
        user_id
    )
    .fetch_one(pool)
    .await?;
    
    Ok(user)
}

// BAD: Manual connection management (avoid)
pub async fn get_user_manual(pool: &PgPool, user_id: Uuid) -> Result<User, AppError> {
    let mut conn = pool.acquire().await?;
    // If error occurs before release, connection is leaked!
    let user = sqlx::query_as!(User, "SELECT * FROM users WHERE id = $1", user_id)
        .fetch_one(&mut conn)
        .await?;
    drop(conn); // Manual release
    Ok(user)
}
```

**2. Use Transactions Properly:**
```rust
// GOOD: Transaction automatically rolled back on error
pub async fn transfer_ownership(
    pool: &PgPool,
    from_user: Uuid,
    to_user: Uuid,
    asset_id: Uuid,
) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    
    // Update ownership
    sqlx::query!("UPDATE ownerships SET user_id = $1 WHERE ...", to_user)
        .execute(&mut *tx)
        .await?;
    
    // Record transaction
    sqlx::query!("INSERT INTO ownership_transfers ...")
        .execute(&mut *tx)
        .await?;
    
    tx.commit().await?;
    Ok(())
}
```

**3. Set Timeouts:**
```rust
use tokio::time::timeout;
use std::time::Duration;

pub async fn query_with_timeout<T>(
    pool: &PgPool,
    query_fn: impl Future<Output = Result<T, sqlx::Error>>,
) -> Result<T, AppError> {
    timeout(Duration::from_secs(5), query_fn)
        .await
        .map_err(|_| AppError::Timeout)?
        .map_err(AppError::from)
}
```

## Scaling Strategies

### Horizontal Scaling

When running multiple backend instances:

**Per-Instance Pool Size:**
```
instance_pool_size = total_db_connections / number_of_instances
```

Example:
- PostgreSQL max_connections: 200
- Reserved for admin: 10
- Available: 190
- Backend instances: 10
- Per-instance pool: 190 / 10 = 19 connections

**Configuration:**
```rust
let max_connections = std::env::var("DB_MAX_CONNECTIONS")
    .unwrap_or_else(|_| "19".to_string())
    .parse()
    .unwrap_or(19);
```

### Read Replicas

For read-heavy workloads, use read replicas:

```rust
pub struct DatabasePools {
    pub write_pool: PgPool,
    pub read_pool: PgPool,
}

impl DatabasePools {
    pub async fn new(config: &DatabaseConfig) -> Result<Self, sqlx::Error> {
        let write_pool = create_pool(&config.write_url, 20).await?;
        let read_pool = create_pool(&config.read_url, 30).await?;
        
        Ok(Self {
            write_pool,
            read_pool,
        })
    }
}

// Use read pool for queries
pub async fn get_assets(pools: &DatabasePools) -> Result<Vec<Asset>, AppError> {
    sqlx::query_as!(Asset, "SELECT * FROM assets WHERE status = 'ACTIVE'")
        .fetch_all(&pools.read_pool)
        .await
        .map_err(AppError::from)
}

// Use write pool for mutations
pub async fn create_asset(pools: &DatabasePools, asset: NewAsset) -> Result<Asset, AppError> {
    sqlx::query_as!(Asset, "INSERT INTO assets ...")
        .fetch_one(&pools.write_pool)
        .await
        .map_err(AppError::from)
}
```

## Troubleshooting

### Issue: Connection Pool Exhaustion

**Symptoms:**
- "Connection pool timeout" errors
- Requests hanging
- High connection wait times

**Solutions:**
1. Increase `max_connections` in pool config
2. Reduce `acquire_timeout` to fail fast
3. Check for connection leaks (see monitoring queries)
4. Optimize slow queries
5. Scale horizontally with more instances

### Issue: Too Many Idle Connections

**Symptoms:**
- High idle connection count
- Wasted database resources

**Solutions:**
1. Reduce `max_connections` in pool config
2. Decrease `idle_timeout` to reclaim connections faster
3. Increase `min_connections` if connections are frequently needed

### Issue: Connection Timeouts

**Symptoms:**
- Intermittent connection failures
- "Connection refused" errors

**Solutions:**
1. Increase PostgreSQL `max_connections`
2. Check network connectivity
3. Verify firewall rules
4. Check PostgreSQL logs for errors

## Performance Testing

### Load Test Connection Pool

```bash
# Run load test with connection pool monitoring
./run-normal-load.sh

# Monitor connection pool during test
watch -n 1 'psql -c "SELECT count(*), state FROM pg_stat_activity WHERE datname = '\''marketplace'\'' GROUP BY state;"'
```

### Validate Configuration

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_connection_pool_config() {
        let config = DatabaseConfig::default();
        let pool = create_pool(&config).await.unwrap();
        
        // Verify pool size
        assert_eq!(pool.size(), config.min_connections);
        
        // Test connection acquisition
        let conn = pool.acquire().await.unwrap();
        drop(conn);
        
        // Verify connection returned to pool
        assert_eq!(pool.num_idle(), config.min_connections);
    }

    #[tokio::test]
    async fn test_connection_timeout() {
        let config = DatabaseConfig {
            acquire_timeout_secs: 1,
            ..Default::default()
        };
        let pool = create_pool(&config).await.unwrap();
        
        // Exhaust pool
        let _conns: Vec<_> = (0..config.max_connections)
            .map(|_| pool.acquire())
            .collect();
        
        // Next acquisition should timeout
        let result = pool.acquire().await;
        assert!(result.is_err());
    }
}
```

## Recommended Configuration by Environment

### Development
```rust
max_connections: 5
min_connections: 2
acquire_timeout_secs: 3
```

### Staging
```rust
max_connections: 10
min_connections: 3
acquire_timeout_secs: 3
```

### Production
```rust
max_connections: 20
min_connections: 5
acquire_timeout_secs: 3
idle_timeout_secs: 600
max_lifetime_secs: 1800
```

## Summary

Proper connection pool tuning is critical for production performance:

1. **Calculate optimal pool size** based on CPU cores and storage
2. **Configure timeouts** to prevent resource exhaustion
3. **Monitor pool health** with metrics and alerts
4. **Prevent connection leaks** with proper resource management
5. **Scale appropriately** with read replicas and horizontal scaling
6. **Test under load** to validate configuration

Following these guidelines will ensure optimal database performance and prevent connection-related issues in production.
