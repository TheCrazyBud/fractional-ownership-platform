# Backup Schedule and Policies

## Overview

This document defines the backup schedule, retention policies, and operational procedures for the Co-Ownership Marketplace platform.

## Backup Schedule

### Automated Backups

| Component | Frequency | Time (UTC) | Retention | Storage |
|-----------|-----------|------------|-----------|---------|
| **PostgreSQL Full Backup** | Daily | 03:00 | 30 days | S3 Standard → Glacier (30d) |
| **PostgreSQL WAL Archives** | Continuous | Real-time | 7 days | S3 Standard |
| **Redis Snapshots** | Every 6 hours | 00:00, 06:00, 12:00, 18:00 | 7 days | S3 Standard |
| **IPFS Pin Verification** | Every 6 hours | 00:00, 06:00, 12:00, 18:00 | N/A | Multiple services |
| **IPFS Pin List** | Daily | 04:00 | 90 days | S3 Standard |
| **IPFS Content Backup** | Weekly | Sunday 05:00 | 90 days | S3 Standard |
| **Configuration Files** | Daily + on change | 02:00 | 90 days | S3 Standard (encrypted) |
| **Solana Program Source** | On commit | Real-time | Permanent | Git + S3 |
| **Application Logs** | Continuous | Real-time | 30 days | CloudWatch Logs |

### Manual Backups

| Trigger | Procedure | Retention |
|---------|-----------|-----------|
| **Before Major Deployment** | Full database + config backup | 90 days |
| **Before Schema Migration** | Full database backup | 90 days |
| **Before Program Upgrade** | Program source + state snapshot | Permanent |
| **Security Incident** | Full system snapshot | Permanent |

## Retention Policies

### Standard Retention

- **Daily Backups**: 30 days in S3 Standard
- **Weekly Backups**: First backup of each week retained for 90 days
- **Monthly Backups**: First backup of each month retained for 12 months
- **Yearly Backups**: First backup of each year retained for 5 years

### Long-Term Archival

After standard retention period:
- Move to S3 Glacier for cost optimization
- Maintain for compliance requirements (7-10 years)
- Encrypted at rest with AWS KMS

### Compliance-Driven Retention

| Data Type | Retention Period | Reason |
|-----------|------------------|--------|
| KYC Documents | 7 years | Regulatory requirement |
| AML Records | 7 years | Regulatory requirement |
| Transaction Records | 10 years | Audit requirement |
| Compliance Logs | 10 years | Audit requirement |
| Legal Documents | Permanent | Legal requirement |

## Backup Procedures

### Daily Backup Workflow

```
03:00 UTC - PostgreSQL Full Backup
  ├─ Run pg_dump with compression
  ├─ Calculate SHA256 checksum
  ├─ Upload to S3 (us-east-1)
  ├─ Replicate to S3 (us-west-2)
  ├─ Verify backup integrity
  ├─ Update backup metadata
  └─ Send success/failure notification

04:00 UTC - IPFS Pin List Backup
  ├─ Export pin list from database
  ├─ Generate JSON backup
  ├─ Upload to S3
  └─ Verify upload

05:00 UTC - Weekly IPFS Content Backup (Sundays only)
  ├─ Download critical documents from IPFS
  ├─ Create encrypted archive
  ├─ Upload to S3
  └─ Verify integrity
```

### Continuous Backups

**WAL Archiving**:
```
PostgreSQL → WAL Archive → S3 (every 5 minutes or 16MB)
  ├─ Enables point-in-time recovery
  ├─ Automatic cleanup after 7 days
  └─ Monitored for gaps
```

**IPFS Pinning**:
```
Document Upload → Pin to 3 Services
  ├─ Pinata (Primary)
  ├─ Filebase (Secondary)
  ├─ Web3.Storage (Tertiary)
  └─ Verify every 6 hours
```

## Monitoring and Alerting

### Backup Success Monitoring

**CloudWatch Metrics**:
- `CoOwnership/Backups/backup_success` (0 or 1)
- `CoOwnership/Backups/backup_duration` (seconds)
- `CoOwnership/Backups/backup_size` (MB)

**Datadog Metrics**:
- `coownership.backup.duration`
- `coownership.backup.size_mb`
- `coownership.backup.success`

### Alert Conditions

| Alert | Condition | Severity | Action |
|-------|-----------|----------|--------|
| Backup Failed | `backup_success == 0` | Critical | Page on-call engineer |
| Backup Duration High | `backup_duration > 3600s` | Warning | Investigate performance |
| Backup Size Anomaly | `size > 2σ from mean` | Warning | Check for data issues |
| WAL Archive Gap | Gap > 15 minutes | Critical | Check archiving process |
| IPFS Pin Failed | `failed_pins > 0` | Critical | Re-pin documents |
| Low Pin Redundancy | `pin_count < 2` | Warning | Add redundancy |

### Notification Channels

- **Critical Alerts**: PagerDuty → On-call engineer
- **Warning Alerts**: Slack #infrastructure channel
- **Daily Reports**: Email to ops-team@example.com
- **Weekly Summary**: Email to engineering-leads@example.com

## Backup Verification

### Automated Verification

**Daily**:
- Checksum verification of all new backups
- Test restore to temporary database
- Verify table counts and schema integrity

**Weekly**:
- Full restore to staging environment
- Run smoke tests on restored data
- Verify IPFS pin status for all documents

**Monthly**:
- Complete disaster recovery drill
- Cross-region failover test
- Document recovery time and issues

### Manual Verification

**Quarterly**:
- Full DR test with stakeholder participation
- Verify all recovery procedures
- Update documentation based on findings
- Test recovery from oldest retained backup

## Backup Security

### Encryption

**At Rest**:
- All S3 backups encrypted with AES-256
- Encryption keys managed by AWS KMS
- Separate keys for different data types

**In Transit**:
- TLS 1.3 for all data transfers
- Signed URLs for S3 access
- VPN for cross-region replication

### Access Control

**IAM Policies**:
```json
{
  "Version": "2012-10-17",
  "Statement": [
    {
      "Effect": "Allow",
      "Action": [
        "s3:PutObject",
        "s3:GetObject"
      ],
      "Resource": "arn:aws:s3:::co-ownership-backups/*",
      "Condition": {
        "StringEquals": {
          "s3:x-amz-server-side-encryption": "AES256"
        }
      }
    }
  ]
}
```

**Audit Logging**:
- All backup access logged to CloudTrail
- S3 access logs enabled
- Regular audit log reviews

## Cost Optimization

### Storage Tiering

```
Day 0-30:   S3 Standard (frequent access)
Day 31-90:  S3 Standard-IA (infrequent access)
Day 91+:    S3 Glacier (archival)
```

### Lifecycle Policies

```yaml
lifecycle_rules:
  - id: transition-to-glacier
    prefix: database/postgresql/
    transitions:
      - days: 30
        storage_class: GLACIER
    expiration:
      days: 1825  # 5 years
  
  - id: cleanup-logs
    prefix: logs/
    expiration:
      days: 90
```

### Cost Estimates

| Component | Monthly Cost |
|-----------|--------------|
| S3 Standard (30 days) | ~$50 |
| S3 Glacier (5 years) | ~$20 |
| Data Transfer | ~$10 |
| IPFS Pinning | ~$100 |
| **Total** | **~$180/month** |

## Disaster Recovery Objectives

### Recovery Time Objectives (RTO)

| Scenario | RTO | Notes |
|----------|-----|-------|
| Database failure | 15 minutes | Promote read replica |
| Application failure | 5 minutes | Auto-scaling + ALB |
| IPFS node failure | Immediate | Multi-service redundancy |
| Complete region failure | 1 hour | Cross-region restore |
| Data corruption | 30 minutes | Point-in-time recovery |

### Recovery Point Objectives (RPO)

| Data Type | RPO | Notes |
|-----------|-----|-------|
| Database | 5 minutes | WAL archiving |
| Application state | 0 | Stateless design |
| IPFS documents | 0 | Multi-service pinning |
| Configuration | 24 hours | Daily backups |

## Compliance and Audit

### Regulatory Requirements

**SOC 2 Type II**:
- Daily backups with verification
- Encrypted storage
- Access logging
- Regular DR testing

**GDPR**:
- Data retention policies
- Right to erasure procedures
- Data portability support
- Breach notification procedures

**Financial Regulations**:
- 7-year transaction record retention
- Immutable audit logs
- Disaster recovery capabilities

### Audit Trail

All backup operations logged with:
- Timestamp
- User/service account
- Operation type
- Success/failure status
- Data volume
- Duration

## Operational Procedures

### Adding New Backup Jobs

1. Define backup requirements
2. Create backup script
3. Add to cron schedule
4. Configure monitoring
5. Test backup and restore
6. Document procedure
7. Update this document

### Modifying Retention Policies

1. Review compliance requirements
2. Calculate cost impact
3. Update lifecycle policies
4. Test with sample data
5. Deploy changes
6. Monitor for issues
7. Update documentation

### Decommissioning Backups

1. Verify no longer needed
2. Check compliance requirements
3. Export if needed for archival
4. Delete from all locations
5. Verify deletion
6. Document action

## Troubleshooting

### Common Issues

**Backup Fails**:
1. Check disk space
2. Verify credentials
3. Check network connectivity
4. Review error logs
5. Test manually

**Slow Backups**:
1. Check database load
2. Verify network bandwidth
3. Review compression settings
4. Consider parallel jobs

**Restore Fails**:
1. Verify backup integrity
2. Check target database
3. Review error messages
4. Test with smaller dataset

## Contacts

| Role | Contact | Escalation |
|------|---------|------------|
| Backup Administrator | backup-admin@example.com | Infrastructure Lead |
| Database Administrator | dba@example.com | CTO |
| Security Team | security@example.com | CISO |
| On-Call Engineer | PagerDuty | Engineering Manager |

## Review Schedule

- **Monthly**: Review backup success rates
- **Quarterly**: Review retention policies
- **Annually**: Full procedure review and update

---

**Last Updated**: 2024-01-28  
**Next Review**: 2024-04-28  
**Document Owner**: Infrastructure Team  
**Approved By**: CTO
