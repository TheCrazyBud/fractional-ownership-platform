# Task 2.1: Database Migration for Verification Enhancements

## Overview

This migration enhances the `accredited_investor_verifications` table to support third-party verification integration and automated expiration tracking, as required by Phase 1 of the production readiness implementation.

## Migration Details

**Migration File**: `20260206000000_add_verification_enhancements.sql`

**Date**: February 6, 2026

**Requirements Addressed**:
- Requirement 2.5: Third-party verification integration
- Requirement 2.9: Verification rejection feedback
- Requirement 2.10: Verification audit trail

## Schema Changes

### 1. Enhanced accredited_investor_verifications Table

Added the following columns to support third-party verification:

| Column Name | Type | Nullable | Description |
|------------|------|----------|-------------|
| `third_party_verification_id` | TEXT | YES | External verification ID from third-party service (e.g., VerifyInvestor) |
| `third_party_response` | JSONB | YES | Complete response data from third-party verification service |
| `rejection_reason` | TEXT | YES | Human-readable explanation for why verification was rejected |
| `reviewer_id` | UUID | YES | User ID of compliance officer who manually reviewed this verification |
| `reviewed_at` | TIMESTAMP | YES | Timestamp when manual review was completed |

**New Indexes**:
- `idx_accredited_third_party_id`: Index on `third_party_verification_id` for efficient lookups
- `idx_accredited_reviewer_id`: Index on `reviewer_id` for audit queries

### 2. New verification_expiration_checks Table

Created a new table to track automated expiration monitoring:

| Column Name | Type | Nullable | Description |
|------------|------|----------|-------------|
| `id` | UUID | NO | Primary key |
| `verification_id` | UUID | NO | Foreign key to accredited_investor_verifications |
| `check_date` | TIMESTAMP | NO | When the expiration check was performed |
| `was_expired` | BOOLEAN | NO | Whether the verification was expired at check time |
| `action_taken` | VARCHAR(50) | YES | Action taken: 'EXPIRED', 'WARNING_SENT', 'NO_ACTION' |
| `notification_sent` | BOOLEAN | NO | Whether a notification was sent to the user |
| `created_at` | TIMESTAMP | NO | Record creation timestamp |

**Indexes**:
- `idx_expiration_checks_verification_id`: Index on `verification_id` for efficient lookups
- `idx_expiration_checks_check_date`: Index on `check_date` for time-based queries
- `idx_expiration_checks_was_expired`: Index on `was_expired` for filtering expired verifications

## Use Cases

### Third-Party Verification Integration

The new columns support integration with external verification services like VerifyInvestor:

1. **Initiate Verification**: Store the `third_party_verification_id` when creating a verification request
2. **Store Response**: Save the complete API response in `third_party_response` for audit purposes
3. **Handle Rejection**: Provide clear `rejection_reason` to users when verification fails
4. **Manual Review**: Track compliance officer reviews with `reviewer_id` and `reviewed_at`

### Expiration Tracking

The `verification_expiration_checks` table enables automated monitoring:

1. **Background Job**: Run daily job to check for expiring verifications (90-day expiration)
2. **Warning Notifications**: Send warnings 7 days before expiration
3. **Automatic Expiration**: Mark verifications as expired and block new investments
4. **Audit Trail**: Maintain complete history of all expiration checks

## Example Queries

### Check Third-Party Verification Status

```sql
SELECT 
    v.id,
    v.user_id,
    v.verification_method,
    v.status,
    v.third_party_verification_id,
    v.third_party_response->>'status' as external_status,
    v.rejection_reason,
    v.verified_at,
    v.expires_at
FROM accredited_investor_verifications v
WHERE v.third_party_verification_id IS NOT NULL
ORDER BY v.created_at DESC;
```

### Find Expiring Verifications

```sql
SELECT 
    v.id,
    v.user_id,
    v.verification_method,
    v.expires_at,
    v.expires_at - NOW() as time_until_expiration
FROM accredited_investor_verifications v
WHERE v.status = 'APPROVED'
    AND v.expires_at IS NOT NULL
    AND v.expires_at BETWEEN NOW() AND NOW() + INTERVAL '7 days'
ORDER BY v.expires_at ASC;
```

### Audit Expiration Checks

```sql
SELECT 
    ec.check_date,
    ec.was_expired,
    ec.action_taken,
    ec.notification_sent,
    v.user_id,
    v.verification_method,
    v.expires_at
FROM verification_expiration_checks ec
JOIN accredited_investor_verifications v ON ec.verification_id = v.id
WHERE ec.check_date >= NOW() - INTERVAL '30 days'
ORDER BY ec.check_date DESC;
```

### Manual Review Audit Trail

```sql
SELECT 
    v.id,
    v.user_id,
    v.verification_method,
    v.status,
    v.reviewer_id,
    u.email as reviewer_email,
    v.reviewed_at,
    v.rejection_reason
FROM accredited_investor_verifications v
LEFT JOIN users u ON v.reviewer_id = u.id
WHERE v.reviewer_id IS NOT NULL
ORDER BY v.reviewed_at DESC;
```

## Rollback Instructions

If you need to rollback this migration, uncomment and run the rollback section at the bottom of the migration file:

```sql
DROP TABLE IF EXISTS verification_expiration_checks;
DROP INDEX IF EXISTS idx_accredited_third_party_id;
DROP INDEX IF EXISTS idx_accredited_reviewer_id;
ALTER TABLE accredited_investor_verifications 
    DROP COLUMN IF EXISTS third_party_verification_id,
    DROP COLUMN IF EXISTS third_party_response,
    DROP COLUMN IF EXISTS rejection_reason,
    DROP COLUMN IF EXISTS reviewer_id,
    DROP COLUMN IF EXISTS reviewed_at;
```

## Verification

To verify the migration was applied successfully, run:

```bash
sqlx migrate info --source migrations
```

Or execute the verification script:

```bash
psql $DATABASE_URL -f scripts/verify_verification_migration.sql
```

## Next Steps

After this migration is applied:

1. **Task 2.2**: Implement VerifyInvestor client integration
2. **Task 2.3**: Enhance AccreditedInvestorService with new methods
3. **Task 2.4-2.6**: Write comprehensive unit tests

## Related Files

- Migration: `migrations/20260206000000_add_verification_enhancements.sql`
- Verification Script: `scripts/verify_verification_migration.sql`
- Requirements: `.kiro/specs/production-readiness/requirements.md`
- Design: `.kiro/specs/production-readiness/design.md`
- Tasks: `.kiro/specs/production-readiness/tasks.md`

## Status

✅ **COMPLETE** - Migration successfully applied and verified

- [x] Migration file created with proper naming convention
- [x] All required columns added to accredited_investor_verifications
- [x] verification_expiration_checks table created
- [x] All indexes created for performance
- [x] Comments added for documentation
- [x] Rollback script included
- [x] Migration successfully applied to database
- [x] Verification script created
