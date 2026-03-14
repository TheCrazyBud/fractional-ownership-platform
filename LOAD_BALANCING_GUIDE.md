# Load Balancing Guide

## Overview

This guide explains how to run multiple instances of the backend service behind an Nginx load balancer for improved performance, reliability, and scalability.

## Architecture

```
                    ┌─────────────────┐
                    │  Nginx Load     │
                    │  Balancer       │
                    │  (Port 8080)    │
                    └────────┬────────┘
                             │
              ┌──────────────┼──────────────┐
              │              │              │
         ┌────▼────┐    ┌────▼────┐   ┌────▼────┐
         │Backend 1│    │Backend 2│   │Backend 3│
         │Instance │    │Instance │   │Instance │
         └────┬────┘    └────┬────┘   └────┬────┘
              │              │              │
              └──────────────┼──────────────┘
                             │
              ┌──────────────┼──────────────┐
              │              │              │
         ┌────▼────┐    ┌────▼────┐   ┌────▼────┐
         │PostgreSQL│   │  Redis  │   │RabbitMQ │
         └─────────┘    └─────────┘   └─────────┘
```

## Features

### Load Balancing
- **Algorithm**: Least Connections - Routes requests to the backend with fewest active connections
- **Health Checks**: Automatic health monitoring of backend instances
- **Failover**: Automatic failover if a backend instance fails
- **Session Persistence**: Sticky sessions for WebSocket connections

### Performance
- **Connection Pooling**: Keepalive connections between Nginx and backends
- **Gzip Compression**: Automatic compression of responses
- **Caching**: Static content caching
- **Rate Limiting**: Protection against abuse

### Monitoring
- **Access Logs**: Detailed request logging with backend information
- **Error Logs**: Comprehensive error tracking
- **Status Endpoint**: Real-time Nginx statistics
- **Health Checks**: Automated health monitoring

## Quick Start

### 1. Start the Scaled Platform

```powershell
.\start-platform-scaled.ps1
```

This will start:
- 3 backend instances
- 1 Nginx load balancer
- PostgreSQL, Redis, RabbitMQ
- Solana test validator

### 2. Verify the Setup

Check that all services are running:

```powershell
docker-compose -f docker-compose.scaled.yml ps
```

### 3. Test the Load Balancer

```powershell
# Simple health check
curl http://localhost:8080/health

# Run load test
.\test-load-balancing.ps1 -Requests 100 -Concurrent 10
```

### 4. Monitor Performance

```powershell
.\monitor-load-balancer.ps1
```

## Configuration

### Scaling Backend Instances

To add more backend instances, edit `docker-compose.scaled.yml`:

```yaml
# Add backend-4
backend-4:
  build:
    context: .
    dockerfile: Dockerfile
  container_name: co-ownership-backend-4
  environment:
    # ... same as other backends
    INSTANCE_ID: backend-4
  # ... rest of configuration
```

Then update `nginx.conf`:

```nginx
upstream backend_servers {
    least_conn;
    
    server backend-1:8080 max_fails=3 fail_timeout=30s;
    server backend-2:8080 max_fails=3 fail_timeout=30s;
    server backend-3:8080 max_fails=3 fail_timeout=30s;
    server backend-4:8080 max_fails=3 fail_timeout=30s;  # Add new instance
    
    keepalive 32;
}
```

### Load Balancing Algorithms

You can change the algorithm in `nginx.conf`:

```nginx
upstream backend_servers {
    # Options:
    # least_conn;           # Least connections (default)
    # ip_hash;              # Session persistence by IP
    # hash $request_uri;    # URL-based routing
    # random;               # Random selection
    
    server backend-1:8080;
    server backend-2:8080;
    server backend-3:8080;
}
```

### Rate Limiting

Adjust rate limits in `nginx.conf`:

```nginx
# API endpoints: 100 requests/second
limit_req_zone $binary_remote_addr zone=api_limit:10m rate=100r/s;

# Auth endpoints: 10 requests/second
limit_req_zone $binary_remote_addr zone=auth_limit:10m rate=10r/s;

# Connection limit: 50 concurrent connections
limit_conn_zone $binary_remote_addr zone=conn_limit:10m;
```

## Monitoring

### Nginx Status

Access real-time Nginx statistics:

```powershell
curl http://localhost:8080/nginx-status
```

Output:
```
Active connections: 15
server accepts handled requests
 1000 1000 5000
Reading: 0 Writing: 5 Waiting: 10
```

### Access Logs

View access logs with backend information:

```powershell
docker-compose -f docker-compose.scaled.yml logs -f nginx
```

Log format includes:
- Client IP
- Request details
- Response status
- Backend server that handled the request
- Response time
- Request time

### Backend Logs

View logs from all backend instances:

```powershell
docker-compose -f docker-compose.scaled.yml logs -f backend-1 backend-2 backend-3
```

### Container Stats

Monitor resource usage:

```powershell
docker stats co-ownership-backend-1 co-ownership-backend-2 co-ownership-backend-3
```

## Load Testing

### Basic Load Test

```powershell
# 100 requests, 10 concurrent
.\test-load-balancing.ps1 -Requests 100 -Concurrent 10
```

### Stress Test

```powershell
# 1000 requests, 50 concurrent
.\test-load-balancing.ps1 -Requests 1000 -Concurrent 50
```

### Using k6 (Advanced)

```bash
# Install k6
choco install k6

# Run load test
k6 run load-tests/scenarios/normal-load.js
```

## Troubleshooting

### Backend Instance Not Responding

Check the instance status:

```powershell
docker-compose -f docker-compose.scaled.yml ps backend-1
docker-compose -f docker-compose.scaled.yml logs backend-1
```

Restart the instance:

```powershell
docker-compose -f docker-compose.scaled.yml restart backend-1
```

### Nginx 502 Bad Gateway

This usually means all backend instances are down or unhealthy.

Check backend health:

```powershell
curl http://localhost:8080/health
```

Check Nginx logs:

```powershell
docker-compose -f docker-compose.scaled.yml logs nginx
```

### High Response Times

Monitor backend resource usage:

```powershell
.\monitor-load-balancer.ps1
```

Consider:
- Scaling up (more resources per instance)
- Scaling out (more instances)
- Database connection pool tuning
- Caching optimization

### Uneven Load Distribution

Check the load balancing algorithm in `nginx.conf`. The `least_conn` algorithm should distribute load evenly based on active connections.

View distribution:

```powershell
.\test-load-balancing.ps1 -Requests 100 -Concurrent 10
```

## Performance Tuning

### Database Connection Pool

Each backend instance maintains its own connection pool. Adjust in backend configuration:

```rust
// backend/src/config.rs
pub struct DatabaseConfig {
    pub max_connections: u32,  // Default: 10 per instance
    pub min_connections: u32,  // Default: 2 per instance
}
```

With 3 instances:
- Total max connections: 30
- Total min connections: 6

### Nginx Worker Processes

Adjust in `nginx.conf`:

```nginx
worker_processes auto;  # One per CPU core
worker_connections 4096;  # Connections per worker
```

### Backend Instance Resources

Limit resources in `docker-compose.scaled.yml`:

```yaml
backend-1:
  # ... other config
  deploy:
    resources:
      limits:
        cpus: '1.0'
        memory: 1G
      reservations:
        cpus: '0.5'
        memory: 512M
```

## Best Practices

1. **Health Checks**: Always implement proper health check endpoints
2. **Graceful Shutdown**: Handle SIGTERM signals properly
3. **Connection Pooling**: Reuse database connections
4. **Caching**: Use Redis for frequently accessed data
5. **Monitoring**: Set up proper monitoring and alerting
6. **Logging**: Use structured logging with request IDs
7. **Rate Limiting**: Protect against abuse
8. **Security**: Use HTTPS in production

## Production Deployment

For production, consider:

1. **SSL/TLS**: Add HTTPS support
2. **Auto-scaling**: Use Kubernetes or Docker Swarm
3. **External Load Balancer**: AWS ALB, GCP Load Balancer, etc.
4. **Database**: Use managed database service
5. **Monitoring**: Datadog, New Relic, Prometheus
6. **Logging**: ELK Stack, Splunk, CloudWatch
7. **CDN**: CloudFlare, AWS CloudFront
8. **Backup**: Automated backups and disaster recovery

## Commands Reference

### Start Platform
```powershell
.\start-platform-scaled.ps1
```

### Stop Platform
```powershell
docker-compose -f docker-compose.scaled.yml down
```

### View Logs
```powershell
# All services
docker-compose -f docker-compose.scaled.yml logs -f

# Specific service
docker-compose -f docker-compose.scaled.yml logs -f backend-1

# Nginx only
docker-compose -f docker-compose.scaled.yml logs -f nginx
```

### Restart Service
```powershell
docker-compose -f docker-compose.scaled.yml restart backend-1
```

### Scale Instances
```powershell
# Note: Requires updating nginx.conf
docker-compose -f docker-compose.scaled.yml up -d --scale backend-1=5
```

### Monitor
```powershell
.\monitor-load-balancer.ps1
```

### Test
```powershell
.\test-load-balancing.ps1 -Requests 100 -Concurrent 10
```

## Support

For issues or questions:
1. Check the logs
2. Review the troubleshooting section
3. Consult the Nginx documentation
4. Check Docker documentation

## Next Steps

1. Run load tests to establish baseline performance
2. Monitor resource usage under load
3. Tune configuration based on results
4. Plan for production deployment
5. Set up monitoring and alerting
