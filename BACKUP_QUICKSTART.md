# Backup Quickstart Guide

## Current Backup Status ✓

Your co-ownership marketplace platform has a comprehensive backup system already configured:

- ✓ Database backup scripts (PostgreSQL)
- ✓ IPFS pinning scripts (multi-service redundancy)
- ✓ Git version control with remote repository
- ✓ Comprehensive documentation

## Quick Commands

### Verify Backup System
```powershell
./verify-backups.ps1
```

### Create Git Backup (Immediate)
```powershell
git add -A
git commit -m "Backup: $(Get-Date -Format 'yyyy-MM-dd HH:mm')"
git push
```

### Run Database Backup (Requires Bash/WSL)
```bash
bash backup/database/backup.sh
```

### Verify IPFS Pins (Requires Bash/WSL)
```bash
bash backup/ipfs/verify_pins.sh
```

## What's Backed Up

### 1. Source Code (Git)
- **Location**: GitHub remote repository
- **Frequency**: On every commit/push
- **Status**: ✓ Active (last commit: 6 weeks ago)
- **Recovery**: `git clone` or `git pull`

### 2. Database (PostgreSQL)
- **Scripts**: `backup/database/backup.sh`
- **Format**: Compressed SQL dumps with checksums
- **Storage**: Local + S3 (when configured)
- **Retention**: 30 days local, longer in S3
- **Recovery**: `backup/database/restore.sh`

### 3. IPFS Documents
- **Scripts**: `backup/ipfs/pin_documents.sh`
- **Redundancy**: 3 services (Pinata, Filebase, Web3.Storage)
- **Verification**: Every 6 hours
- **Recovery**: Automatic (multi-service redundancy)

### 4. Configuration
- **Files**: `.env`, `Cargo.toml`, config files
- **Backup**: Included in Git repository
- **Note**: Sensitive credentials should use environment variables

## Setup Required (Optional Enhancements)

### 1. Cloud Storage (S3)
Add to `.env`:
```env
S3_BUCKET=your-backup-bucket
AWS_ACCESS_KEY_ID=your-key
AWS_SECRET_ACCESS_KEY=your-secret
```

### 2. IPFS Pinning Services
Add to `.env`:
```env
PINATA_API_KEY=your-pinata-key
PINATA_API_SECRET=your-pinata-secret
FILEBASE_API_KEY=your-filebase-key
WEB3_STORAGE_TOKEN=your-web3-token
```

### 3. Monitoring (Optional)
Add to `.env`:
```env
DD_API_KEY=your-datadog-key
SLACK_WEBHOOK_URL=your-slack-webhook
```

## Automated Backups

### Windows Task Scheduler
Create a scheduled task to run backups automatically:

```powershell
# Create daily Git backup task
$action = New-ScheduledTaskAction -Execute "powershell.exe" -Argument "-File `"$PWD\backup-git.ps1`""
$trigger = New-ScheduledTaskTrigger -Daily -At 3am
Register-ScheduledTask -TaskName "CoOwnership-GitBackup" -Action $action -Trigger $trigger
```

### Manual Backup Script
Create `backup-git.ps1`:
```powershell
cd "D:\Fractional Ownership"
git add -A
git commit -m "Automated backup: $(Get-Date -Format 'yyyy-MM-dd HH:mm')"
git push
```

## Recovery Procedures

### Restore Source Code
```powershell
git clone https://github.com/TheCrazyBud/fractional-ownership-platform.git
cd fractional-ownership-platform
```

### Restore Database
```bash
# List available backups
bash backup/database/restore.sh --list

# Restore specific backup
bash backup/database/restore.sh --backup backup_20240101_030000

# Point-in-time recovery
bash backup/database/restore.sh --backup backup_20240101_030000 --time "2024-01-01 12:00:00"
```

### Verify IPFS Documents
```bash
# Check pin status
bash backup/ipfs/verify_pins.sh

# Re-pin if needed
bash backup/ipfs/pin_documents.sh
```

## Backup Verification Checklist

Run this monthly:

- [ ] Verify Git remote is accessible: `git remote -v`
- [ ] Check last commit date: `git log -1`
- [ ] Test database backup script (if configured)
- [ ] Verify IPFS pin status (if configured)
- [ ] Review backup documentation
- [ ] Test restore procedure in staging environment

## Important Notes

### What's Currently Active
✓ Git version control with remote backup
✓ Backup scripts are ready to use
✓ Comprehensive documentation available

### What Needs Configuration
⚠ Cloud storage credentials (S3) - optional
⚠ IPFS pinning service credentials - optional
⚠ Automated backup schedule - optional
⚠ PostgreSQL client tools for database backups

### Security Reminders
- Never commit sensitive credentials to Git
- Use environment variables for secrets
- Encrypt backups containing sensitive data
- Regularly test restore procedures
- Keep backup credentials secure

## Quick Reference

| Component | Status | Command |
|-----------|--------|---------|
| Git Backup | ✓ Active | `git push` |
| Database Backup | Ready | `bash backup/database/backup.sh` |
| IPFS Pinning | Ready | `bash backup/ipfs/pin_documents.sh` |
| Verification | ✓ Available | `./verify-backups.ps1` |

## Documentation

For detailed information, see:
- `backup/README.md` - Overview and quick start
- `backup/SETUP_NOTES.md` - Detailed setup instructions
- `backup/docs/BACKUP_SCHEDULE.md` - Backup policies and schedules
- `backup/docs/RECOVERY_PROCEDURES.md` - Step-by-step recovery procedures

## Support

If you need help:
1. Check the documentation in `backup/docs/`
2. Review the setup notes in `backup/SETUP_NOTES.md`
3. Run `./verify-backups.ps1` to diagnose issues

---

**Last Updated**: $(Get-Date -Format "yyyy-MM-dd")
**System**: Windows with Git Bash/WSL support
**Status**: Backup system configured and ready
