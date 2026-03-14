# Design Document: Horizontal Scaling and Load Balancing

## Overview

This design document specifies the horizontal scaling implementation for the co-ownership marketplace platform. It enables running multiple backend instances simultaneously behind an Nginx load balancer to handle increased traffic, improve reliability, and provide high availability.

The implementation uses Docker Compose for orchestration, Nginx for load balancing, and maintains shared infrastructure (PostgreSQL, Redis, RabbitMQ) across all instances.

### Design Goals

1. **Scalability**: Support 3-10 backend instances with linear performance improvement
2. **High Availability**: Automatic failover when instances fail
3. **Performance**: Efficient load distribution and connection pooling
4. **Simplicity**: Easy deployment and monitoring with PowerShell scripts
5. **Observability**: Comprehensive monitoring and logging

### Architecture Principles

- **Stateless Backends**: All backend instances are stateless and interchangeable
- **Shared Infrastructure**: Single database, cache, and message queue shared by all instances
- **Health-Based Routing**: Only healthy instances receive traffic
- **Graceful Degradation**: Platform remains operational if instances fail
- **Easy Scaling**: Add or remove instances without downtime

## Architecture

### System Context

```
┌─────────────────────────────────────────────────────────────┐
│                        Client Layer                          │
│  (Web Browsers, Mobile Apps, API Clients)                   │
└────────────────────────┬────────────────────────────────────┘
                         │
                         │ HTTP/HTTPS
                         │
┌────────────────────────▼────────────────────────────────────┐
│                   Nginx Load Balancer                        │
│  - Least Connections Algorithm                               │
│  - Health Checks (10s interval)                              │
│  - Rate Limiting (100 req/s API, 10 req/s auth)             │
│  - Gzip Compression                                          │
│  - Connection Pooling                                        │
└────────┬──────────────┬──────────────┬──────────────────────┘
         │              │              │
         │              │              │
┌────────▼────┐  ┌──────▼──────┐  ┌───▼──────────┐
│  Backend 1  │  │  Backend 2  │  │  Backend 3   │
│  Instance   │  │  Instance   │  │  Instance    │
│  (Port 8080)│  │  (Port 8080)│  │  (Port 8080) │
└────────┬────┘  └──────┬──────┘  └───┬──────────┘
         │              │              │
         └──────────────┼──────────────┘
                        │
         ┌──────────────┼──────────────┐
         │              │              │
┌────────▼────┐  ┌──────▼──────┐  ┌───▼──────────┐
│ PostgreSQL  │  │   Redis     │  │  RabbitMQ    │
│  Database   │  │   Cache     │  │  Queue       │
└─────────────┘  └─────────────┘  └──────────────┘
```

### Component Architecture

The horizontal scaling implementation consists of:

1. **Nginx Load Balancer**: Routes traffic to healthy backend instances
2. **Backend Instances**: Multiple stateless backend services (3 by default)
3. **Shared Infrastructure**: PostgreSQL, Redis, RabbitMQ shared by all instances
4. **Monitoring Tools**: Scripts for real-time monitoring and testing
5. **Deployment Scripts**: PowerShell scripts for easy platform management

## Components and Interfaces

### 1. Nginx Load Balancer

**Purpose**: Distribute incoming traffic across multiple backend instances with automatic failover and health checking.

**Configuration** (`nginx.conf`):

```nginx
upstream backend_servers {
    least_conn;  # Load balancing algorithm
    
    server backend-1:8080 max_fails=3 fail_timeout=30s;
    server backend-2:8080 max_fails=3 fail_timeout=30s;
    server backend-3:8080 max_fails=3 fail_timeout=30s;
    
    keepalive 32;  # Connection pooling
}
```

**Key Features**:
- **Load Balancing Algorithm**: Least connections - routes to instance with fewest active connections
- **Health Checks**: Automatic health monitoring every 10 seconds
- **Failover**: Removes unhealthy instances from rotation (max 3 failures, 30s timeout)
- **Connection Pooling**: Maintains 32 keepalive connections to backends
- **Rate Limiting**: 
  - API endpoints: 100 requests/second per client
  - Auth endpoints: 10 requests/second per client
  - Connection limit: 50 concurrent connections per client
- **Compression**: Gzip compression for responses
- **Logging**: Detailed access logs with backend instance information

**Endpoints**:
- `/health` - Health check endpoint (no rate limiting)
- `/nginx-status` - Nginx statistics (internal only)
- `/api/*` - API endpoints (standard rate limiting)
- `/api/auth/*` - Authentication endpoints (strict rate limiting)
- `/ws/*` - WebSocket connections (session persistence)

**Error Handling**:
- Automatic retry on error (max 2 attempts)
- Graceful error responses (502/503/504)
- Next upstream on: error, timeout, invalid_header, http_500, http_502, http_503

### 2. Backend Instances

**Purpose**: Stateless backend services that handle business logic and API requests.

**Configuration** (`docker-compose.scaled.yml`):

```yaml
backend-1:
  build:
    context: .
    dockerfile: Dockerfile
  environment:
    DATABASE_URL: postgres://postgres:postgres@postgres:5432/co_ownership_marketplace
    REDIS_URL: redis://redis:6379
    RABBITMQ_URL: amqp://rabbitmq:rabbitmq@rabbitmq:5672
    SOLANA_RPC_URL: http://solana-test-validator:8899
    SERVER_HOST: 0.0.0.0
    SERVER_PORT: 8080
    INSTANCE_ID: backend-1  # Unique identifier
  expose:
    - "8080"
  healthcheck:
    test: ["CMD", "curl", "-f", "http://localhost:8080/health"]
    interval: 10s
    timeout: 5s
    retries: 3
```

**Key Features**:
- **Stateless Design**: No local state, all state in shared infrastructure
- **Unique Identifiers**: Each instance has INSTANCE_ID for tracking
- **Health Checks**: Docker health checks every 10 seconds
- **Shared Resources**: All instances connect to same database, cache, queue
- **Auto-restart**: Automatically restart on failure

**Scaling**:
- Default: 3 instances
- Supported: 3-10 instances
- Add instances by duplicating configuration with new INSTANCE_ID

### 3. Shared Infrastructure

**Purpose**: Provide shared state and coordination across all backend instances.

**Components**:

1. **PostgreSQL Database**:
   - Single database instance
   - Connection pooling per backend instance (10 connections default)
   - Total connections: instances × pool_size (e.g., 3 × 10 = 30)
   - Health checks every 10 seconds

2. **Redis Cache**:
   - Shared cache for session data and frequently accessed data
   - Reduces database load
   - Health checks every 10 seconds

3. **RabbitMQ Message Queue**:
   - Shared message queue for background jobs
   - Ensures jobs processed once across all instances
   - Health checks every 10 seconds

**Configuration**:
```yaml
postgres:
  image: postgres:16-alpine
  ports:
    - "5432:5432"
  healthcheck:
    test: ["CMD-SHELL", "pg_isready -U postgres"]
    interval: 10s
    timeout: 5s
    retries: 5

redis:
  image: redis:7-alpine
  ports:
    - "6379:6379"
  healthcheck:
    test: ["CMD", "redis-cli", "ping"]
    interval: 10s
    timeout: 5s
    retries: 5

rabbitmq:
  image: rabbitmq:3-management-alpine
  ports:
    - "5672:5672"   # AMQP
    - "15672:15672" # Management UI
  healthcheck:
    test: ["CMD", "rabbitmq-diagnostics", "ping"]
    interval: 10s
    timeout: 5s
    retries: 5
```

### 4. Deployment Scripts

**Purpose**: Simplify platform deployment and management.

**Scripts**:

1. **start-platform-scaled.ps1**:
   - Starts all services in correct order
   - Waits for health checks to pass
   - Displays service status
   - Validates platform is ready

2. **monitor-load-balancer.ps1**:
   - Real-time monitoring of all instances
   - Shows CPU, memory, network usage
   - Displays active connections
   - Refreshes every 5 seconds

3. **test-load-balancing.ps1**:
   - Sends concurrent requests to platform
   - Measures response times
   - Shows distribution across instances
   - Reports success rate and performance metrics

**Usage**:
```powershell
# Start platform
.\start-platform-scaled.ps1

# Monitor performance
.\monitor-load-balancer.ps1

# Test load balancing
.\test-load-balancing.ps1 -Requests 100 -Concurrent 10
```

### 5. Monitoring and Logging

**Purpose**: Provide visibility into platform performance and health.

**Access Logs**:
```
$remote_addr - $remote_user [$time_local] "$request" 
$status $body_bytes_sent "$http_referer" 
"$http_user_agent" "$http_x_forwarded_for" 
upstream: $upstream_addr 
response_time: $upstream_response_time 
request_time: $request_time
```

**Metrics Available**:
- Active connections per instance
- Request distribution across instances
- Response times per instance
- Error rates per instance
- CPU and memory usage per instance
- Network I/O per instance

**Monitoring Endpoints**:
- `/health` - Backend health status
- `/nginx-status` - Nginx statistics (internal)
- Docker stats - Container resource usage

## Load Balancing Strategy

### Algorithm Selection

**Least Connections** (default):
- Routes to instance with fewest active connections
- Best for long-running requests
- Ensures even distribution under varying load

**Alternative Algorithms**:
- `ip_hash` - Session persistence by client IP
- `hash $request_uri` - URL-based routing
- `random` - Random selection
- Round-robin (default if no algorithm specified)

### Health Checking

**Health Check Flow**:
1. Nginx sends GET request to `/health` every 10 seconds
2. Backend responds with 200 OK if healthy
3. If 3 consecutive failures, mark instance unhealthy
4. Remove unhealthy instance from rotation for 30 seconds
5. Retry after timeout, add back if healthy

**Health Check Criteria**:
- HTTP 200 response
- Response within 5 seconds
- Valid JSON response body

### Failover Behavior

**Automatic Failover**:
1. Request sent to backend instance
2. If error/timeout, try next instance (max 2 attempts)
3. If all instances fail, return 502/503 error
4. Failed instance marked unhealthy
5. Traffic routed to remaining healthy instances

**Recovery**:
1. Unhealthy instance continues health checks
2. After 30 seconds, retry health check
3. If healthy, add back to rotation
4. Gradual traffic increase to recovered instance

## Performance Characteristics

### Expected Performance

**Single Instance Baseline**:
- Throughput: ~300 requests/second
- Response time: ~50ms (p95)
- CPU usage: ~40% under normal load

**3 Instances (Scaled)**:
- Throughput: ~900 requests/second (3x)
- Response time: ~50ms (p95) - same
- CPU usage: ~40% per instance

**Scaling Efficiency**:
- Linear scaling up to 5 instances
- Diminishing returns after 5 instances (database becomes bottleneck)
- Optimal: 3-5 instances for most workloads

### Resource Requirements

**Per Backend Instance**:
- CPU: 0.5-1.0 cores
- Memory: 512MB-1GB
- Network: 10-50 Mbps

**Shared Infrastructure**:
- PostgreSQL: 2 cores, 4GB RAM
- Redis: 1 core, 1GB RAM
- RabbitMQ: 1 core, 1GB RAM

**Total (3 instances)**:
- CPU: 6-8 cores
- Memory: 8-12GB
- Network: 50-200 Mbps

### Bottlenecks

**Potential Bottlenecks**:
1. **Database**: Connection pool exhaustion, slow queries
2. **Network**: Bandwidth saturation
3. **Memory**: Cache size, connection buffers
4. **Disk I/O**: Database writes, log writes

**Mitigation**:
1. Database connection pool tuning
2. Query optimization and indexing
3. Redis caching for frequently accessed data
4. Async I/O for non-critical operations

## Security Considerations

### Rate Limiting

**Protection Against**:
- DDoS attacks
- Brute force attacks
- API abuse

**Limits**:
- API endpoints: 100 req/s per client (burst 200)
- Auth endpoints: 10 req/s per client (burst 20)
- Connections: 50 concurrent per client

### Security Headers

**Headers Added**:
```nginx
X-Frame-Options: SAMEORIGIN
X-Content-Type-Options: nosniff
X-XSS-Protection: 1; mode=block
Referrer-Policy: no-referrer-when-downgrade
```

### Request Validation

**Nginx Level**:
- Client body size limit: 20MB
- Request timeout: 60 seconds
- Connection timeout: 60 seconds

**Backend Level**:
- Input validation
- Authentication/authorization
- SQL injection prevention
- XSS prevention

## Deployment Strategy

### Development Environment

**Setup**:
```powershell
.\start-platform-scaled.ps1
```

**Configuration**:
- 3 backend instances
- Local PostgreSQL, Redis, RabbitMQ
- Solana test validator
- Nginx on port 8080

### Production Environment

**Recommended Setup**:
- 5 backend instances
- Managed PostgreSQL (AWS RDS, GCP Cloud SQL)
- Managed Redis (AWS ElastiCache, GCP Memorystore)
- Managed RabbitMQ (AWS MQ, CloudAMQP)
- External load balancer (AWS ALB, GCP Load Balancer)
- SSL/TLS termination
- Auto-scaling based on metrics

**Production Considerations**:
1. Use managed services for infrastructure
2. Enable SSL/TLS
3. Configure auto-scaling
4. Set up monitoring and alerting
5. Implement backup and disaster recovery
6. Use CDN for static content
7. Enable DDoS protection

## Testing Strategy

### Load Testing

**Test Scenarios**:
1. **Normal Load**: 100 concurrent users, 30 minutes
2. **Peak Load**: 500 concurrent users, 15 minutes
3. **Stress Test**: Ramp to 1000+ users, find breaking point
4. **Endurance Test**: 50 concurrent users, 24 hours

**Metrics to Measure**:
- Throughput (requests/second)
- Response time (p50, p95, p99)
- Error rate
- CPU usage per instance
- Memory usage per instance
- Database connection pool usage
- Load distribution across instances

### Monitoring

**Real-time Monitoring**:
```powershell
.\monitor-load-balancer.ps1
```

**Metrics Tracked**:
- Active connections per instance
- CPU usage per instance
- Memory usage per instance
- Network I/O per instance
- Request count per instance
- Error count per instance

### Validation

**Health Checks**:
```powershell
# Check platform health
curl http://localhost:8080/health

# Check Nginx status
curl http://localhost:8080/nginx-status

# Check backend instances
docker-compose -f docker-compose.scaled.yml ps
```

**Load Distribution**:
```powershell
# Test load balancing
.\test-load-balancing.ps1 -Requests 100 -Concurrent 10

# Expected output:
# - Even distribution across instances (±10%)
# - Low error rate (<1%)
# - Consistent response times
```

## Operational Procedures

### Adding Instances

1. Edit `docker-compose.scaled.yml`:
```yaml
backend-4:
  # Copy backend-1 configuration
  environment:
    INSTANCE_ID: backend-4
```

2. Edit `nginx.conf`:
```nginx
upstream backend_servers {
    least_conn;
    server backend-1:8080 max_fails=3 fail_timeout=30s;
    server backend-2:8080 max_fails=3 fail_timeout=30s;
    server backend-3:8080 max_fails=3 fail_timeout=30s;
    server backend-4:8080 max_fails=3 fail_timeout=30s;
}
```

3. Restart platform:
```powershell
docker-compose -f docker-compose.scaled.yml up -d
```

### Removing Instances

1. Remove from `nginx.conf`
2. Remove from `docker-compose.scaled.yml`
3. Restart platform

### Troubleshooting

**Instance Not Responding**:
```powershell
# Check instance status
docker-compose -f docker-compose.scaled.yml ps backend-1

# View logs
docker-compose -f docker-compose.scaled.yml logs backend-1

# Restart instance
docker-compose -f docker-compose.scaled.yml restart backend-1
```

**High Response Times**:
1. Check resource usage: `.\monitor-load-balancer.ps1`
2. Check database connection pool
3. Check slow queries
4. Consider scaling up or out

**Uneven Load Distribution**:
1. Verify health checks passing
2. Check instance resource usage
3. Verify load balancing algorithm
4. Check for long-running requests

## Future Enhancements

### Auto-scaling

**Metrics-based Scaling**:
- Scale up when CPU > 70%
- Scale down when CPU < 30%
- Min instances: 3
- Max instances: 10

**Implementation**:
- Kubernetes Horizontal Pod Autoscaler
- AWS ECS Auto Scaling
- Docker Swarm mode

### Advanced Load Balancing

**Features**:
- Geographic routing
- A/B testing support
- Canary deployments
- Blue-green deployments

### Enhanced Monitoring

**Features**:
- Distributed tracing (Jaeger, Zipkin)
- APM (Datadog, New Relic)
- Custom metrics and dashboards
- Alerting and notifications

## Documentation

### User Documentation

- `LOAD_BALANCING_GUIDE.md` - Comprehensive guide for users
- `start-platform-scaled.ps1` - Deployment script with comments
- `monitor-load-balancer.ps1` - Monitoring script with comments
- `test-load-balancing.ps1` - Testing script with comments

### Technical Documentation

- `nginx.conf` - Nginx configuration with inline comments
- `docker-compose.scaled.yml` - Docker Compose configuration with comments
- This design document

## Success Criteria

The horizontal scaling implementation is successful when:

1. ✅ Platform runs 3 backend instances simultaneously
2. ✅ Load distributed evenly across instances (±10%)
3. ✅ Automatic failover when instance fails
4. ✅ Platform remains operational with 1 instance down
5. ✅ Response times consistent across instances
6. ✅ Easy deployment with single command
7. ✅ Real-time monitoring available
8. ✅ Load testing validates performance
9. ✅ Documentation complete and clear
10. ✅ Production-ready configuration provided
