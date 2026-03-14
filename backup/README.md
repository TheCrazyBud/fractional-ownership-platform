# Backup and Disaster Recovery

## Overview

This directory contains backup configurations and disaster recovery procedures for the Co-Ownership Marketplace platform.

## Components

### 1. Database Backups
- **Location**: `database/`
- **Frequency**: Daily automated backups
- **Retention**: 30 days
- **Type**: Full backups + WAL archiving for point-in-time recovery

### 2. IPFS Pinning
- **Location**: `ipfs/`
- **Service**: Pinata Cloud
- **Purpose**: Ensure document availability
- **Redundancy**: Multi-region pinning

### 3. Configuration Backups
- **Location**: `config/`
- **Contents**: Environment variables, secrets metadata, infrastructure configs
- **Frequency**: On change + daily snapshots

### 4. Blockchain Data
- **Location**: `blockchain/`
- **Contents**: Program source code, deployment scripts, upgrade authorities
- **Backup**: Git repository + encrypted keys

## Quick Start

### Run All Backups
```bash
./scripts/backup_all.sh
```

### Restore from Backup
```bash
./scripts/restore.sh <backup-date>
```

### Test Recovery
```bash
./scripts/test_recovery.sh
```

## Directory Structure

```
backup/
├── README.md                    # This file
├── database/
│   ├── backup_config.yaml      # Database backup configuration
│   ├── backup.sh               # Backup script
│   └── restore.sh              # Restore script
├── ipfs/
│   ├── pinning_config.yaml     # IPFS pinning configuration
│   ├── pin_documents.sh        # Pin all documents
│   └── verify_pins.sh          # Verify pin status
├── config/
│   ├── backup_config.sh        # Configuration backup script
│   └── restore_config.sh       # Configuration restore script
├── blockchain/
│   ├── backup_programs.sh      # Backup Solana programs
│   └── program_metadata.yaml   # Program deployment info
└── docs/
    ├── RECOVERY_PROCEDURES.md  # Detailed recovery procedures
    ├── BACKUP_SCHEDULE.md      # Backup schedule and policies
    └── TESTING_GUIDE.md        # Recovery testing guide
```

## Backup Schedule

| Component | Frequency | Retention | Storage Location |
|-----------|-----------|-----------|------------------|
| PostgreSQL Full | Daily 3 AM UTC | 30 days | AWS S3 + Glacier |
| PostgreSQL WAL | Continuous | 7 days | AWS S3 |
| Redis Snapshots | Every 6 hours | 7 days | AWS S3 |
| IPFS Documents | On upload | Permanent | Pinata + Filebase |
| Configuration | Daily + on change | 90 days | AWS S3 (encrypted) |
| Program Source | On commit | Permanent | Git + S3 |

## Recovery Time Objectives (RTO)

| Scenario | RTO | RPO |
|----------|-----|-----|
| Database failure | 15 minutes | 5 minutes |
| Application failure | 5 minutes | 0 (stateless) |
| IPFS node failure | Immediate | 0 (redundant) |
| Complete region failure | 1 hour | 15 minutes |

## Monitoring

All backup jobs are monitored via:
- CloudWatch Logs
- Datadog metrics
- PagerDuty alerts on failure

## Security

- All backups encrypted at rest (AES-256)
- Encryption keys stored in AWS KMS
- Access controlled via IAM roles
- Audit logging enabled

## Testing

Recovery procedures are tested:
- Weekly: Database restore to staging
- Monthly: Full disaster recovery drill
- Quarterly: Cross-region failover test

## Support

For backup/recovery issues:
- **Email**: infrastructure@example.com
- **Slack**: #infrastructure
- **On-call**: PagerDuty escalation
