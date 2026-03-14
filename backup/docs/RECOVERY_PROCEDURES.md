# Disaster Recovery Procedures

## Overview

This document outlines step-by-step procedures for recovering from various disaster scenarios in the Co-Ownership Marketplace platform.

## Table of Contents

1. [Database Failure Recovery](#database-failure-recovery)
2. [Application Server Failure](#application-server-failure)
3. [IPFS Node Failure](#ipfs-node-failure)
4. [Complete Region Failure](#complete-region-failure)
5. [Data Corruption Recovery](#data-corruption-recovery)
6. [Security Breach Response](#security-breach-response)

---

## Database Failure Recovery

### Scenario: Primary Database Failure

**RTO**: 15 minutes  
**RPO**: 5 minutes

#### Detection
- CloudWatch alarm: `RDS-InstanceDown`
- Datadog alert: `database.connection.failed`
- Application logs: Database connection errors

#### Recovery Steps

1. **Assess the Situation**
   ```bash
   # Check RDS instance status
   aws rds describe-db-instances \
     --db-instance-identifier co-ownership-db \
     --query 'DBInstances[0].DBInstanceStatus'
   
   # Check recent CloudWatch metrics
   aws cloudwatch get-metric-statistics \
     --namespace AWS/RDS \
     --metric-name DatabaseConnections \
     --dimensions Name=DBInstanceIdentifier,Value=co-ownership-db \
     --start-time $(date -u -d '1 hour ago' +%Y-%m-%dT%H:%M:%S) \
     --end-time $(date -u +%Y-%m-%dT%H:%M:%S) \
     --period 300 \
     --statistics Average
   ```

2. **Attempt Automatic Recovery**
   ```bash
   # Reboot RDS instance
   aws rds reboot-db-instance \
     --db-instance-identifier co-ownership-db
   
   # Wait for instance to be available
   aws rds wait db-instance-available \
     --db-instance-identifier co-ownership-db
   ```

3. **If Automatic Recovery Fails - Promote Read Replica**
   ```bash
   # Promote read replica to standalone instance
   aws rds promote-read-replica \
     --db-instance-identifier co-ownership-db-replica-1
   
   # Wait for promotion to complete
   aws rds wait db-instance-available \
     --db-instance-identifier co-ownership-db-replica-1
   
   # Update application configuration
   # Update DATABASE_URL in AWS Secrets Manager
   aws secretsmanager update-secret \
     --secret-id co-ownership/database \
     --secret-string "{
       \"username\": \"postgres\",
       \"password\": \"<PASSWORD>\",
       \"host\": \"<NEW_ENDPOINT>\",
       \"port\": \"5432\",
       \"database\": \"co_ownership_marketplace\"
     }"
   
   # Restart application services
   aws ecs update-service \
     --cluster co-ownership-cluster \
     --service co-ownership-backend \
     --force-new-deployment
   ```

4. **If Complete Restore Required**
   ```bash
   # Restore from latest backup
   cd backup/database
   ./restore.sh --list
   ./restore.sh --backup backup_YYYYMMDD_HHMMSS
   ```

5. **Verify Recovery**
   ```bash
   # Test database connectivity
   psql $DATABASE_URL -c "SELECT COUNT(*) FROM users;"
   
   # Check application health
   curl https://api.co-ownership-marketplace.com/health
   
   # Verify critical data
   psql $DATABASE_URL -c "
     SELECT 
       (SELECT COUNT(*) FROM users) as users,
       (SELECT COUNT(*) FROM assets) as assets,
       (SELECT COUNT(*) FROM payments) as payments;
   "
   ```

6. **Post-Recovery Actions**
   - Create new read replica
   - Update monitoring dashboards
   - Document incident in post-mortem
   - Review and update runbooks

---

## Application Server Failure

### Scenario: Backend Service Failure

**RTO**: 5 minutes  
**RPO**: 0 (stateless application)

#### Detection
- ALB health checks failing
- CloudWatch alarm: `UnhealthyHostCount`
- Datadog alert: `service.health_check.failed`

#### Recovery Steps

1. **Check Service Status**
   ```bash
   # Check ECS service status
   aws ecs describe-services \
     --cluster co-ownership-cluster \
     --services co-ownership-backend
   
   # Check task status
   aws ecs list-tasks \
     --cluster co-ownership-cluster \
     --service-name co-ownership-backend
   ```

2. **View Task Logs**
   ```bash
   # Get recent logs
   aws logs tail /ecs/co-ownership-backend --follow --since 1h
   ```

3. **Automatic Recovery (ECS handles this)**
   - ECS automatically replaces failed tasks
   - ALB routes traffic to healthy instances
   - Auto-scaling launches new instances if needed

4. **Manual Intervention (if needed)**
   ```bash
   # Force new deployment
   aws ecs update-service \
     --cluster co-ownership-cluster \
     --service co-ownership-backend \
     --force-new-deployment
   
   # Scale up temporarily
   aws ecs update-service \
     --cluster co-ownership-cluster \
     --service co-ownership-backend \
     --desired-count 5
   ```

5. **Rollback (if new deployment caused issue)**
   ```bash
   # List task definitions
   aws ecs list-task-definitions \
     --family-prefix co-ownership-backend \
     --sort DESC
   
   # Update service to previous task definition
   aws ecs update-service \
     --cluster co-ownership-cluster \
     --service co-ownership-backend \
     --task-definition co-ownership-backend:PREVIOUS_VERSION
   ```

6. **Verify Recovery**
   ```bash
   # Check service health
   curl https://api.co-ownership-marketplace.com/health
   
   # Check all endpoints
   curl https://api.co-ownership-marketplace.com/api/assets
   curl https://api.co-ownership-marketplace.com/api/users/me
   ```

---

## IPFS Node Failure

### Scenario: IPFS Pinning Service Unavailable

**RTO**: Immediate (redundant services)  
**RPO**: 0 (multi-service pinning)

#### Detection
- Pin verification failures
- Gateway timeout errors
- Datadog alert: `ipfs.pin.verification.failed`

#### Recovery Steps

1. **Check Service Status**
   ```bash
   # Check Pinata status
   curl -s https://api.pinata.cloud/data/testAuthentication \
     -H "pinata_api_key: $PINATA_API_KEY" \
     -H "pinata_secret_api_key: $PINATA_API_SECRET"
   
   # Check Filebase status
   curl -s https://api.filebase.io/v1/health \
     -H "Authorization: Bearer $FILEBASE_API_KEY"
   ```

2. **Verify Content Availability**
   ```bash
   # Run pin verification
   cd backup/ipfs
   ./verify_pins.sh
   ```

3. **Re-pin Failed Content**
   ```bash
   # Re-pin all documents
   cd backup/ipfs
   ./pin_documents.sh
   ```

4. **Use Alternative Gateway**
   ```bash
   # Update application to use different gateway
   # In application configuration:
   IPFS_GATEWAY_URL=https://cloudflare-ipfs.com
   # or
   IPFS_GATEWAY_URL=https://ipfs.io
   ```

5. **Restore from Backup (if needed)**
   ```bash
   # Download content from S3 backup
   aws s3 sync \
     s3://co-ownership-backups/ipfs/content/ \
     /tmp/ipfs-restore/
   
   # Re-upload to IPFS
   for file in /tmp/ipfs-restore/*; do
     ipfs add "$file"
   done
   ```

6. **Verify Recovery**
   ```bash
   # Test document access
   curl -I https://gateway.pinata.cloud/ipfs/<CID>
   
   # Check pin status
   cd backup/ipfs
   ./verify_pins.sh
   ```

---

## Complete Region Failure

### Scenario: AWS Region Outage

**RTO**: 1 hour  
**RPO**: 15 minutes

#### Detection
- Multiple service failures
- AWS Health Dashboard alerts
- All CloudWatch alarms firing

#### Recovery Steps

1. **Activate Disaster Recovery Plan**
   ```bash
   # Notify team
   echo "Region failure detected. Activating DR plan." | \
     mail -s "CRITICAL: Region Failure" ops-team@example.com
   
   # Update status page
   curl -X POST https://status.co-ownership-marketplace.com/api/incidents \
     -H "Authorization: Bearer $STATUS_PAGE_TOKEN" \
     -d '{
       "name": "Service Disruption - Region Failure",
       "status": "investigating",
       "message": "We are experiencing a service disruption due to infrastructure issues."
     }'
   ```

2. **Restore Database in Secondary Region**
   ```bash
   # Restore from cross-region backup
   aws s3 cp \
     s3://co-ownership-backups-archive/database/postgresql/latest.sql.gz \
     /tmp/restore.sql.gz \
     --region us-west-2
   
   # Create new RDS instance in secondary region
   aws rds restore-db-instance-from-s3 \
     --db-instance-identifier co-ownership-db-dr \
     --db-instance-class db.t3.medium \
     --engine postgres \
     --source-engine postgres \
     --source-engine-version 15.4 \
     --s3-bucket-name co-ownership-backups-archive \
     --s3-prefix database/postgresql \
     --s3-ingestion-role-arn arn:aws:iam::ACCOUNT:role/RDSImportRole \
     --region us-west-2
   ```

3. **Deploy Application in Secondary Region**
   ```bash
   # Deploy ECS service in us-west-2
   aws ecs create-service \
     --cluster co-ownership-cluster-dr \
     --service-name co-ownership-backend \
     --task-definition co-ownership-backend:latest \
     --desired-count 3 \
     --region us-west-2 \
     # ... (full configuration)
   ```

4. **Update DNS**
   ```bash
   # Update Route 53 to point to secondary region
   aws route53 change-resource-record-sets \
     --hosted-zone-id $ZONE_ID \
     --change-batch '{
       "Changes": [{
         "Action": "UPSERT",
         "ResourceRecordSet": {
           "Name": "api.co-ownership-marketplace.com",
           "Type": "A",
           "AliasTarget": {
             "HostedZoneId": "<DR_ALB_HOSTED_ZONE_ID>",
             "DNSName": "<DR_ALB_DNS_NAME>",
             "EvaluateTargetHealth": true
           }
         }
       }]
     }'
   ```

5. **Verify Recovery**
   ```bash
   # Test all critical endpoints
   curl https://api.co-ownership-marketplace.com/health
   curl https://api.co-ownership-marketplace.com/api/assets
   
   # Verify database
   psql $DR_DATABASE_URL -c "SELECT COUNT(*) FROM users;"
   
   # Test end-to-end flow
   # - User login
   # - Asset browsing
   # - Payment processing
   ```

6. **Post-Recovery**
   - Monitor system closely for 24 hours
   - Update status page
   - Conduct post-mortem
   - Plan return to primary region

---

## Data Corruption Recovery

### Scenario: Database Data Corruption

**RTO**: 30 minutes  
**RPO**: Point-in-time recovery available

#### Detection
- Data integrity check failures
- Application errors
- User reports of incorrect data

#### Recovery Steps

1. **Identify Corruption Scope**
   ```bash
   # Check database integrity
   psql $DATABASE_URL -c "
     SELECT 
       schemaname,
       tablename,
       pg_size_pretty(pg_total_relation_size(schemaname||'.'||tablename)) AS size
     FROM pg_tables
     WHERE schemaname = 'public'
     ORDER BY pg_total_relation_size(schemaname||'.'||tablename) DESC;
   "
   
   # Check for constraint violations
   psql $DATABASE_URL -c "
     SELECT conname, conrelid::regclass, contype
     FROM pg_constraint
     WHERE contype = 'f';
   "
   ```

2. **Stop Write Operations**
   ```bash
   # Put application in read-only mode
   aws ecs update-service \
     --cluster co-ownership-cluster \
     --service co-ownership-backend \
     --desired-count 0
   
   # Or update environment variable
   aws ecs update-service \
     --cluster co-ownership-cluster \
     --service co-ownership-backend \
     --task-definition co-ownership-backend-readonly:1
   ```

3. **Determine Recovery Point**
   ```bash
   # List available backups
   cd backup/database
   ./restore.sh --list
   
   # Check WAL archives for PITR
   aws s3 ls s3://co-ownership-backups/database/wal/ \
     --region us-east-1
   ```

4. **Perform Point-in-Time Recovery**
   ```bash
   # Restore to specific time before corruption
   cd backup/database
   ./restore.sh \
     --backup backup_20240101_030000 \
     --time "2024-01-01 12:00:00" \
     --database co_ownership_marketplace_recovery
   ```

5. **Verify Recovered Data**
   ```bash
   # Compare record counts
   psql $DATABASE_URL -c "
     SELECT 'production' as env, COUNT(*) FROM users
     UNION ALL
     SELECT 'recovery' as env, COUNT(*) FROM users;
   "
   
   # Check data integrity
   psql $RECOVERY_DATABASE_URL -c "
     SELECT * FROM users WHERE created_at > '2024-01-01 12:00:00';
   "
   ```

6. **Merge or Replace Data**
   ```bash
   # Option A: Replace entire database
   # (if corruption is widespread)
   dropdb co_ownership_marketplace
   createdb co_ownership_marketplace
   pg_dump co_ownership_marketplace_recovery | \
     psql co_ownership_marketplace
   
   # Option B: Merge specific tables
   # (if corruption is isolated)
   psql $DATABASE_URL <<EOF
     BEGIN;
     DELETE FROM corrupted_table WHERE id IN (
       SELECT id FROM recovery.corrupted_table
     );
     INSERT INTO corrupted_table
     SELECT * FROM recovery.corrupted_table;
     COMMIT;
   EOF
   ```

7. **Resume Operations**
   ```bash
   # Restart application
   aws ecs update-service \
     --cluster co-ownership-cluster \
     --service co-ownership-backend \
     --desired-count 3
   ```

---

## Security Breach Response

### Scenario: Unauthorized Access Detected

**RTO**: Immediate containment  
**RPO**: N/A

#### Detection
- Unusual database queries
- Failed authentication attempts
- AWS GuardDuty alerts
- Datadog security alerts

#### Response Steps

1. **Immediate Containment**
   ```bash
   # Revoke all API keys
   aws secretsmanager update-secret \
     --secret-id co-ownership/api-keys \
     --secret-string '{"status": "revoked"}'
   
   # Rotate database credentials
   aws rds modify-db-instance \
     --db-instance-identifier co-ownership-db \
     --master-user-password $(openssl rand -base64 32)
   
   # Block suspicious IPs
   aws ec2 authorize-security-group-ingress \
     --group-id $SECURITY_GROUP_ID \
     --ip-permissions IpProtocol=tcp,FromPort=443,ToPort=443,IpRanges='[{CidrIp=SUSPICIOUS_IP/32,Description=Blocked}]'
   ```

2. **Assess Impact**
   ```bash
   # Check access logs
   aws logs filter-log-events \
     --log-group-name /ecs/co-ownership-backend \
     --start-time $(date -d '24 hours ago' +%s)000 \
     --filter-pattern '[ip, user, timestamp, request, status_code=4*, ...]'
   
   # Check database audit logs
   psql $DATABASE_URL -c "
     SELECT * FROM audit_log
     WHERE timestamp > NOW() - INTERVAL '24 hours'
     ORDER BY timestamp DESC;
   "
   ```

3. **Preserve Evidence**
   ```bash
   # Export logs
   aws logs create-export-task \
     --log-group-name /ecs/co-ownership-backend \
     --from $(date -d '7 days ago' +%s)000 \
     --to $(date +%s)000 \
     --destination co-ownership-security-logs \
     --destination-prefix incident-$(date +%Y%m%d)
   
   # Snapshot database
   aws rds create-db-snapshot \
     --db-instance-identifier co-ownership-db \
     --db-snapshot-identifier security-incident-$(date +%Y%m%d)
   ```

4. **Notify Stakeholders**
   ```bash
   # Send notifications
   aws sns publish \
     --topic-arn arn:aws:sns:us-east-1:ACCOUNT:security-incidents \
     --subject "Security Incident Detected" \
     --message "Unauthorized access detected. Containment measures activated."
   ```

5. **Remediation**
   - Patch vulnerabilities
   - Update security groups
   - Rotate all credentials
   - Review and update access policies
   - Conduct security audit

6. **Recovery**
   ```bash
   # Restore from clean backup if needed
   cd backup/database
   ./restore.sh --backup backup_BEFORE_INCIDENT
   
   # Verify integrity
   # Run security scans
   # Resume operations
   ```

---

## Recovery Testing

### Monthly Recovery Drill

```bash
# Run automated recovery test
cd backup
./scripts/test_recovery.sh --scenario database_failure

# Verify results
cat /var/log/recovery-tests/latest-test-report.txt
```

### Quarterly Full DR Test

1. Schedule maintenance window
2. Simulate complete region failure
3. Execute full recovery to secondary region
4. Verify all services operational
5. Document lessons learned
6. Update procedures

---

## Emergency Contacts

| Role | Name | Phone | Email |
|------|------|-------|-------|
| Infrastructure Lead | TBD | +1-XXX-XXX-XXXX | infra@example.com |
| Database Admin | TBD | +1-XXX-XXX-XXXX | dba@example.com |
| Security Lead | TBD | +1-XXX-XXX-XXXX | security@example.com |
| On-Call Engineer | PagerDuty | - | oncall@example.com |

---

## Post-Incident Checklist

- [ ] Incident timeline documented
- [ ] Root cause identified
- [ ] Recovery steps documented
- [ ] Post-mortem conducted
- [ ] Action items created
- [ ] Runbooks updated
- [ ] Team debriefed
- [ ] Stakeholders notified
- [ ] Monitoring improved
- [ ] Prevention measures implemented

---

**Last Updated**: 2024-01-28  
**Next Review**: 2024-04-28  
**Owner**: Infrastructure Team
