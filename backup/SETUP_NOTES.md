# Backup System Setup Notes

## Script Permissions

On Linux/Unix systems, make all scripts executable:

```bash
chmod +x backup/database/backup.sh
chmod +x backup/database/restore.sh
chmod +x backup/ipfs/pin_documents.sh
chmod +x backup/ipfs/verify_pins.sh
chmod +x scripts/backup_all.sh
chmod +x scripts/test_recovery.sh
```

## Environment Variables

Create a `.env` file in the project root with the following variables:

```bash
# Database
DB_HOST=your-rds-endpoint.rds.amazonaws.com
DB_PORT=5432
DB_NAME=co_ownership_marketplace
DB_USER=postgres
DB_PASSWORD=your-secure-password
DB_BACKUP_USER=backup_user
DB_BACKUP_PASSWORD=your-backup-password

# AWS
AWS_REGION=us-east-1
S3_BUCKET=co-ownership-backups

# IPFS Pinning Services
PINATA_API_KEY=your-pinata-api-key
PINATA_API_SECRET=your-pinata-secret
FILEBASE_API_KEY=your-filebase-key
FILEBASE_API_SECRET=your-filebase-secret
WEB3_STORAGE_TOKEN=your-web3storage-token

# Monitoring
DD_API_KEY=your-datadog-api-key

# Notifications
SLACK_WEBHOOK_URL=your-slack-webhook
BACKUP_EMAIL=ops-team@example.com
ALERT_WEBHOOK=your-alert-webhook
```

## Initial Setup

1. **Install Dependencies**:
   ```bash
   # On Ubuntu/Debian
   sudo apt-get update
   sudo apt-get install -y postgresql-client awscli jq curl
   
   # On macOS
   brew install postgresql awscli jq curl
   ```

2. **Configure AWS CLI**:
   ```bash
   aws configure
   # Enter your AWS Access Key ID
   # Enter your AWS Secret Access Key
   # Default region: us-east-1
   # Default output format: json
   ```

3. **Create S3 Buckets**:
   ```bash
   # Primary backup bucket
   aws s3 mb s3://co-ownership-backups --region us-east-1
   
   # Archive bucket (secondary region)
   aws s3 mb s3://co-ownership-backups-archive --region us-west-2
   
   # Enable versioning
   aws s3api put-bucket-versioning \
     --bucket co-ownership-backups \
     --versioning-configuration Status=Enabled
   
   # Enable encryption
   aws s3api put-bucket-encryption \
     --bucket co-ownership-backups \
     --server-side-encryption-configuration '{
       "Rules": [{
         "ApplyServerSideEncryptionByDefault": {
           "SSEAlgorithm": "AES256"
         }
       }]
     }'
   ```

4. **Set Up Cron Jobs**:
   ```bash
   # Edit crontab
   crontab -e
   
   # Add the following lines:
   # Daily full backup at 3 AM UTC
   0 3 * * * /path/to/scripts/backup_all.sh >> /var/log/backups/cron.log 2>&1
   
   # IPFS pin verification every 6 hours
   0 */6 * * * /path/to/backup/ipfs/verify_pins.sh >> /var/log/ipfs-pinning/cron.log 2>&1
   
   # Weekly recovery test on Sundays at 2 AM
   0 2 * * 0 /path/to/scripts/test_recovery.sh >> /var/log/recovery-tests/cron.log 2>&1
   ```

5. **Create Log Directories**:
   ```bash
   sudo mkdir -p /var/log/backups
   sudo mkdir -p /var/log/ipfs-pinning
   sudo mkdir -p /var/log/recovery-tests
   sudo mkdir -p /var/backups/postgresql
   sudo mkdir -p /var/backups/config
   sudo mkdir -p /var/backups/programs
   sudo mkdir -p /var/restore/postgresql
   
   # Set permissions
   sudo chown -R $USER:$USER /var/log/backups /var/log/ipfs-pinning /var/log/recovery-tests
   sudo chown -R $USER:$USER /var/backups /var/restore
   ```

6. **Test Backup System**:
   ```bash
   # Run manual backup
   ./scripts/backup_all.sh
   
   # Check logs
   tail -f /var/log/backups/backup_all_*.log
   
   # Verify S3 uploads
   aws s3 ls s3://co-ownership-backups/database/postgresql/
   aws s3 ls s3://co-ownership-backups/ipfs/pin-lists/
   ```

7. **Test Recovery**:
   ```bash
   # Run recovery tests
   ./scripts/test_recovery.sh
   
   # Check test report
   cat /var/log/recovery-tests/latest-test-report.txt
   ```

## Database Setup

1. **Create Backup User**:
   ```sql
   CREATE USER backup_user WITH PASSWORD 'secure-password';
   GRANT CONNECT ON DATABASE co_ownership_marketplace TO backup_user;
   GRANT USAGE ON SCHEMA public TO backup_user;
   GRANT SELECT ON ALL TABLES IN SCHEMA public TO backup_user;
   ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT SELECT ON TABLES TO backup_user;
   ```

2. **Enable WAL Archiving** (RDS):
   ```bash
   # Modify parameter group
   aws rds modify-db-parameter-group \
     --db-parameter-group-name co-ownership-params \
     --parameters \
       "ParameterName=wal_level,ParameterValue=replica,ApplyMethod=pending-reboot" \
       "ParameterName=archive_mode,ParameterValue=on,ApplyMethod=pending-reboot" \
       "ParameterName=archive_command,ParameterValue='aws s3 cp %p s3://co-ownership-backups/database/wal/%f',ApplyMethod=pending-reboot"
   
   # Reboot instance
   aws rds reboot-db-instance --db-instance-identifier co-ownership-db
   ```

## IPFS Setup

1. **Register for Pinning Services**:
   - Pinata: https://pinata.cloud
   - Filebase: https://filebase.com
   - Web3.Storage: https://web3.storage

2. **Add Database Columns** (if not exists):
   ```sql
   ALTER TABLE asset_documents 
   ADD COLUMN IF NOT EXISTS pinned_services TEXT[],
   ADD COLUMN IF NOT EXISTS pin_status VARCHAR(50),
   ADD COLUMN IF NOT EXISTS pin_verification_status VARCHAR(50),
   ADD COLUMN IF NOT EXISTS pin_count INTEGER DEFAULT 0,
   ADD COLUMN IF NOT EXISTS gateway_accessible BOOLEAN DEFAULT false,
   ADD COLUMN IF NOT EXISTS last_pin_check TIMESTAMP;
   ```

## Monitoring Setup

1. **Create CloudWatch Log Groups**:
   ```bash
   aws logs create-log-group --log-group-name /backups/database
   aws logs create-log-group --log-group-name /backups/ipfs
   aws logs create-log-group --log-group-name /ipfs/audit
   ```

2. **Create CloudWatch Alarms**:
   ```bash
   # Backup failure alarm
   aws cloudwatch put-metric-alarm \
     --alarm-name backup-failed \
     --alarm-description "Alert when backup fails" \
     --metric-name backup_success \
     --namespace CoOwnership/Backups \
     --statistic Sum \
     --period 3600 \
     --evaluation-periods 1 \
     --threshold 0 \
     --comparison-operator LessThanOrEqualToThreshold \
     --alarm-actions arn:aws:sns:us-east-1:ACCOUNT:backup-alerts
   ```

3. **Configure Datadog** (if using):
   ```bash
   # Install Datadog agent
   DD_API_KEY=your-api-key bash -c "$(curl -L https://s3.amazonaws.com/dd-agent/scripts/install_script.sh)"
   
   # Configure agent
   sudo vi /etc/datadog-agent/datadog.yaml
   # Add: api_key: your-api-key
   
   # Restart agent
   sudo systemctl restart datadog-agent
   ```

## Security Checklist

- [ ] All scripts have appropriate permissions (700)
- [ ] Environment variables stored securely
- [ ] S3 buckets have encryption enabled
- [ ] S3 buckets have versioning enabled
- [ ] IAM roles follow least privilege principle
- [ ] CloudTrail logging enabled
- [ ] Access logs enabled for S3 buckets
- [ ] Backup credentials rotated regularly
- [ ] Recovery procedures tested
- [ ] Team trained on procedures

## Troubleshooting

### Backup Script Fails

1. Check log file for errors
2. Verify database connectivity: `psql $DATABASE_URL -c "SELECT 1"`
3. Check AWS credentials: `aws sts get-caller-identity`
4. Verify S3 bucket access: `aws s3 ls s3://co-ownership-backups/`
5. Check disk space: `df -h`

### IPFS Pinning Fails

1. Check API credentials
2. Test API connectivity: `curl -H "pinata_api_key: $PINATA_API_KEY" https://api.pinata.cloud/data/testAuthentication`
3. Check IPFS CID validity
4. Verify database connection
5. Check rate limits

### Restore Fails

1. Verify backup file exists and is not corrupted
2. Check checksum: `sha256sum backup.sql.gz`
3. Test decompression: `gunzip -t backup.sql.gz`
4. Verify target database exists
5. Check database permissions

## Support

For issues or questions:
- Email: infrastructure@example.com
- Slack: #infrastructure
- On-call: PagerDuty

## References

- [PostgreSQL Backup Documentation](https://www.postgresql.org/docs/current/backup.html)
- [AWS RDS Backup](https://docs.aws.amazon.com/AmazonRDS/latest/UserGuide/CHAP_CommonTasks.BackupRestore.html)
- [IPFS Pinning](https://docs.ipfs.tech/concepts/persistence/)
- [Disaster Recovery Best Practices](https://aws.amazon.com/disaster-recovery/)
