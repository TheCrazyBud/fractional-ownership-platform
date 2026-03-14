# Infrastructure Documentation

## Overview

The Co-Ownership Marketplace platform uses a microservices architecture with the following components:

- **Backend Service**: Rust-based API server (Actix-web)
- **Solana Programs**: On-chain smart contracts (Anchor framework)
- **PostgreSQL**: Primary data store
- **Redis**: Caching and session management
- **RabbitMQ**: Message queue for async processing
- **Datadog**: Monitoring and observability
- **Sentry**: Error tracking

## Architecture Diagram

```
┌─────────────────────────────────────────────────────────────┐
│                         Frontend                             │
│                    (React/Next.js)                          │
└────────────────────────┬────────────────────────────────────┘
                         │
                         │ HTTPS
                         │
┌────────────────────────▼────────────────────────────────────┐
│                    API Gateway                               │
│              (Load Balancer + Auth)                         │
└────────────────────────┬────────────────────────────────────┘
                         │
         ┌───────────────┼───────────────┐
         │               │               │
         ▼               ▼               ▼
┌─────────────┐  ┌─────────────┐  ┌─────────────┐
│   User      │  │   Asset     │  │  Payment    │
│  Service    │  │  Service    │  │  Service    │
└──────┬──────┘  └──────┬──────┘  └──────┬──────┘
       │                │                │
       └────────────────┼────────────────┘
                        │
         ┌──────────────┼──────────────┐
         │              │              │
         ▼              ▼              ▼
┌─────────────┐  ┌─────────────┐  ┌─────────────┐
│ PostgreSQL  │  │    Redis    │  │  RabbitMQ   │
└─────────────┘  └─────────────┘  └─────────────┘
                        │
                        ▼
              ┌─────────────────┐
              │ Solana Programs │
              │  - Ownership    │
              │  - Escrow       │
              │  - Governance   │
              │  - MultiSig     │
              └─────────────────┘
```

## Components

### Backend Service

**Technology**: Rust with Actix-web framework

**Responsibilities**:
- HTTP API endpoints
- Business logic
- Database operations
- Blockchain interactions
- External service integrations

**Configuration**:
- Port: 8080
- Environment: `.env` file
- Logging: JSON format to stdout

**Scaling**: Horizontal scaling via load balancer

### PostgreSQL Database

**Version**: 16

**Configuration**:
- Port: 5432
- Database: `co_ownership_marketplace`
- Max connections: 100
- Backup: Daily automated backups

**Schema**:
- Users and authentication
- Assets and ownership records
- Payments and transactions
- Governance proposals and votes
- Compliance records

**Migrations**: Managed by `sqlx-cli`

### Redis Cache

**Version**: 7

**Configuration**:
- Port: 6379
- Persistence: AOF (Append-Only File)
- Max memory: 2GB
- Eviction policy: allkeys-lru

**Use Cases**:
- Session storage
- API response caching
- Rate limiting
- Oracle price caching

### RabbitMQ

**Version**: 3

**Configuration**:
- AMQP Port: 5672
- Management UI: 15672
- Virtual host: `/`

**Queues**:
- `payment_processing`: Payment verification tasks
- `notifications`: Email and push notifications
- `compliance`: KYC/AML processing
- `blockchain_events`: On-chain event processing

### Solana Programs

**Framework**: Anchor 0.29

**Programs**:
1. **Ownership Token**: SPL token with transfer restrictions
2. **Escrow**: Secondary market trading
3. **Governance**: DAO proposals and voting
4. **MultiSig**: Administrative operations

**Deployment**:
- Devnet: For testing
- Mainnet: Production

## Monitoring

### Datadog

**Metrics Collected**:
- API request rates and latency
- Database query performance
- Cache hit rates
- Queue depths
- Blockchain transaction status

**Dashboards**:
- System overview
- API performance
- Database performance
- Blockchain operations

**Alerts**:
- High error rates
- Slow response times
- Database connection issues
- Queue backlog

### Sentry

**Error Tracking**:
- Application errors
- Unhandled exceptions
- Performance issues

**Configuration**:
- Environment tagging
- Release tracking
- User context

## Security

### Network Security

- All external traffic over HTTPS
- Internal services on private network
- Firewall rules limiting access
- DDoS protection via CDN

### Application Security

- JWT-based authentication
- Rate limiting per IP/user
- Input validation and sanitization
- SQL injection prevention (parameterized queries)
- XSS protection

### Data Security

- Encryption at rest (database)
- Encryption in transit (TLS)
- Sensitive data encrypted (AES-256)
- Regular security audits

### Blockchain Security

- Multi-signature wallets for admin operations
- Timelock for upgrades (48 hours)
- Circuit breakers for emergencies
- Formal verification of critical functions

## Deployment

### Development Environment

```bash
# Start all services
docker-compose up -d

# Run migrations
make migrate

# Start backend
make run
```

### Staging Environment

- Automated deployment on merge to `develop` branch
- Uses devnet for Solana programs
- Separate database instance
- Full monitoring enabled

### Production Environment

- Manual deployment with approval
- Uses mainnet for Solana programs
- High-availability database cluster
- Auto-scaling enabled
- Full monitoring and alerting

## Disaster Recovery

### Backup Strategy

**Database**:
- Automated daily backups
- Point-in-time recovery enabled
- Backups retained for 30 days
- Cross-region replication

**Configuration**:
- Infrastructure as Code (IaC)
- Version controlled
- Automated provisioning

**Blockchain**:
- Program source code in version control
- Deployment scripts automated
- Program upgrade authority secured

### Recovery Procedures

**Database Failure**:
1. Promote read replica to primary
2. Update application configuration
3. Verify data integrity
4. Resume operations

**Application Failure**:
1. Auto-scaling launches new instances
2. Load balancer routes traffic
3. Failed instances terminated
4. Logs analyzed for root cause

**Blockchain Issues**:
1. Circuit breaker activated
2. Operations paused
3. Issue investigated
4. Fix deployed via upgrade mechanism

## Performance Optimization

### Caching Strategy

- API responses cached in Redis
- Cache invalidation on data updates
- Oracle prices cached for 60 seconds
- User sessions cached

### Database Optimization

- Indexes on frequently queried columns
- Connection pooling
- Query optimization
- Read replicas for analytics

### API Optimization

- Response compression
- Pagination for large datasets
- Async processing for heavy operations
- Rate limiting to prevent abuse

## Maintenance

### Regular Tasks

**Daily**:
- Monitor error rates
- Check system health
- Review security logs

**Weekly**:
- Review performance metrics
- Update dependencies
- Security scans

**Monthly**:
- Database maintenance
- Capacity planning
- Security audits

### Upgrade Procedures

**Backend Service**:
1. Deploy to staging
2. Run integration tests
3. Deploy to production (blue-green)
4. Monitor for issues
5. Rollback if needed

**Solana Programs**:
1. Deploy to devnet
2. Run comprehensive tests
3. Security audit
4. Submit upgrade proposal
5. Wait for timelock (48 hours)
6. Execute upgrade
7. Verify functionality

## Troubleshooting

### Common Issues

**High API Latency**:
- Check database query performance
- Review cache hit rates
- Check external service response times
- Scale horizontally if needed

**Database Connection Errors**:
- Check connection pool settings
- Verify database is running
- Check network connectivity
- Review connection limits

**Payment Processing Delays**:
- Check blockchain RPC status
- Verify oracle availability
- Review queue depths
- Check finality requirements

**Solana Program Errors**:
- Review program logs
- Check account states
- Verify transaction signatures
- Review error codes

### Support Contacts

- **Infrastructure**: infrastructure@example.com
- **Security**: security@example.com
- **On-call**: Use PagerDuty

## Cost Optimization

### Current Costs (Estimated)

- **Compute**: $500/month
- **Database**: $300/month
- **Cache/Queue**: $100/month
- **Monitoring**: $200/month
- **Blockchain**: Variable (gas fees)

### Optimization Strategies

- Right-size instances based on usage
- Use spot instances for non-critical workloads
- Optimize database queries
- Implement aggressive caching
- Batch blockchain transactions

## Future Improvements

- [ ] Implement CDN for static assets
- [ ] Add read replicas for database
- [ ] Implement GraphQL API
- [ ] Add WebSocket support for real-time updates
- [ ] Implement service mesh (Istio)
- [ ] Add chaos engineering tests
- [ ] Implement automated scaling policies
- [ ] Add multi-region deployment
