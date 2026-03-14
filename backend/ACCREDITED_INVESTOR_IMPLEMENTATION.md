# Accredited Investor Verification Service Implementation

## Overview

This document summarizes the implementation of the Accredited Investor Verification Service for the Co-Ownership Marketplace Platform. This service enables users to verify their accredited investor status through multiple methods as required by SEC regulations.

## Implementation Date

February 2, 2026

## Components Implemented

### 1. Database Schema

**Table**: `accredited_investor_verifications`

The database migration was already created in `migrations/20260202000000_add_compliance_tables.sql` with the following structure:

- `id`: UUID primary key
- `user_id`: Foreign key to users table
- `verification_method`: INCOME, NET_WORTH, PROFESSIONAL, ENTITY
- `verification_provider`: VERIFY_INVESTOR, NORTH_CAPITAL, MANUAL
- `verification_data`: JSONB containing method-specific data
- `status`: PENDING, APPROVED, REJECTED, EXPIRED
- `verified_at`: Timestamp of approval
- `expires_at`: Expiration timestamp
- `created_at`, `updated_at`: Audit timestamps

**Indexes**:
- `idx_accredited_user_id`: On user_id for fast user lookups
- `idx_accredited_status`: On status for filtering
- `idx_accredited_expires_at`: On expires_at for expiration checks

### 2. Data Models

**File**: `backend/src/models/accredited_investor.rs`

Implemented models:
- `AccreditedInvestorVerification`: Main verification record
- `VerificationMethod`: Enum for verification types (Income, NetWorth, Professional, Entity)
- `VerificationStatus`: Enum for status tracking (Pending, Approved, Rejected, Expired)
- `InitiateAccreditedVerificationRequest`: Request to start verification
- `AccreditedVerificationResponse`: Response with verification status
- Method-specific data structures:
  - `IncomeVerificationData`: For income-based verification ($200K/$300K threshold)
  - `NetWorthVerificationData`: For net worth verification ($1M threshold)
  - `ProfessionalVerificationData`: For Series 7/65/82 license holders
  - `EntityVerificationData`: For entities with $5M+ assets

### 3. Repository Layer

**File**: `backend/src/repositories/accredited_investor.rs`

Implemented repository methods:
- `create()`: Create new verification record
- `get_by_id()`: Retrieve verification by ID
- `get_by_user_id()`: Get all verifications for a user
- `get_active_verification()`: Get current valid verification
- `update_status()`: Update verification status
- `is_user_accredited()`: Check if user has valid accreditation
- `get_pending_verifications()`: Get all pending verifications (admin)
- `mark_expired_verifications()`: Batch expire old verifications
- `update_user_accredited_status()`: Sync user table with verification status

### 4. Service Layer

**File**: `backend/src/services/accredited_investor.rs`

Implemented business logic:
- `initiate_verification()`: Start verification process with validation
- `validate_verification_data()`: Validate data based on verification method
- `approve_verification()`: Approve verification with expiration
- `reject_verification()`: Reject verification with reason
- `is_user_accredited()`: Check accreditation status
- `get_user_verification_status()`: Get current status
- `get_user_verifications()`: Get verification history
- `get_pending_verifications()`: Admin view of pending verifications
- `mark_expired_verifications()`: Background job for expiration
- `verify_with_provider()`: Placeholder for third-party integration

**Validation Rules**:
- Income: $200K individual or $300K joint for last 2 years
- Net Worth: $1M+ excluding primary residence
- Professional: Valid Series 7, 65, or 82 license
- Entity: $5M+ in assets

### 5. HTTP Handlers

**File**: `backend/src/handlers/accredited_investor.rs`

Implemented API endpoints:

**User Endpoints**:
- `POST /api/accredited-investor/verify`: Initiate verification
- `GET /api/accredited-investor/status`: Get current status
- `GET /api/accredited-investor/verifications`: Get verification history
- `GET /api/accredited-investor/check/{user_id}`: Check if user is accredited

**Admin Endpoints**:
- `POST /api/admin/accredited-investor/{verification_id}/approve`: Approve verification
- `POST /api/admin/accredited-investor/{verification_id}/reject`: Reject verification
- `GET /api/admin/accredited-investor/pending`: Get pending verifications

## Verification Methods

### 1. Income Verification

**Threshold**: $200,000 individual or $300,000 joint income for the last 2 years

**Required Documents**:
- Tax returns for last 2 years
- W-2 forms

**Data Structure**:
```json
{
  "annual_income": 250000.0,
  "joint_income": null,
  "year_1": 2024,
  "year_2": 2025,
  "tax_return_urls": ["https://..."],
  "w2_urls": ["https://..."]
}
```

### 2. Net Worth Verification

**Threshold**: $1,000,000+ net worth excluding primary residence

**Required Documents**:
- Bank statements
- Brokerage statements

**Data Structure**:
```json
{
  "total_assets": 2000000.0,
  "total_liabilities": 500000.0,
  "primary_residence_value": 600000.0,
  "primary_residence_mortgage": 400000.0,
  "net_worth": 1300000.0,
  "bank_statement_urls": ["https://..."],
  "brokerage_statement_urls": ["https://..."]
}
```

### 3. Professional Certification

**Valid Licenses**: Series 7, Series 65, Series 82

**Required Information**:
- License type
- License number
- Issuing authority
- Issue and expiration dates

**Data Structure**:
```json
{
  "license_type": "SERIES_7",
  "license_number": "12345678",
  "issuing_authority": "FINRA",
  "issue_date": "2020-01-15",
  "expiration_date": "2025-01-15",
  "verification_url": "https://..."
}
```

### 4. Entity Verification

**Threshold**: Entity with $5,000,000+ in assets

**Required Documents**:
- Financial statements
- Formation documents

**Data Structure**:
```json
{
  "entity_name": "Example LLC",
  "entity_type": "LLC",
  "total_assets": 10000000.0,
  "financial_statement_url": "https://...",
  "formation_documents_url": "https://..."
}
```

## Integration Points

### User Table Updates

The service automatically updates the `users` table with:
- `is_accredited_investor`: Boolean flag
- `accredited_verified_at`: Verification timestamp
- `accredited_expires_at`: Expiration timestamp
- `investor_type`: Set to 'ACCREDITED' or 'RETAIL'

### Asset Purchase Validation

The `check_user_accredited` endpoint can be called during asset purchase to verify if a user meets accreditation requirements for Reg D 506(c) offerings.

## Security Considerations

1. **Authentication Required**: All endpoints require valid JWT token
2. **User Isolation**: Users can only initiate verification for themselves
3. **Admin Access**: Approval/rejection endpoints should be restricted to admins (TODO: implement RBAC)
4. **Document Security**: Document URLs should be encrypted and access-controlled
5. **Data Privacy**: Verification data contains sensitive financial information

## Future Enhancements

### Third-Party Integration

Placeholder methods exist for integration with:
- **VerifyInvestor**: Automated verification service
- **North Capital**: Compliance and verification platform

### Automated Verification

Currently, verification is manual. Future versions should:
1. Integrate with third-party verification providers
2. Implement automated document analysis
3. Add real-time license verification with FINRA
4. Implement automated expiration notifications

### Role-Based Access Control

TODO: Implement proper RBAC for admin endpoints:
- Add `role` field to JWT Claims
- Implement middleware for role checking
- Restrict admin endpoints to users with ADMIN role

## Testing

### Unit Tests

Basic unit tests are included in the models for:
- Verification method display formatting
- Verification status display formatting
- Income threshold validation
- Net worth calculation

### Integration Tests

TODO: Add integration tests for:
- Complete verification flow
- Expiration handling
- User status updates
- Admin approval/rejection

## API Examples

### Initiate Income Verification

```bash
POST /api/accredited-investor/verify
Authorization: Bearer <jwt_token>
Content-Type: application/json

{
  "user_id": "123e4567-e89b-12d3-a456-426614174000",
  "verification_method": "INCOME",
  "verification_data": {
    "annual_income": 250000.0,
    "joint_income": null,
    "year_1": 2024,
    "year_2": 2025,
    "tax_return_urls": ["https://example.com/tax2024.pdf", "https://example.com/tax2025.pdf"],
    "w2_urls": ["https://example.com/w2_2024.pdf"]
  }
}
```

### Check Verification Status

```bash
GET /api/accredited-investor/status
Authorization: Bearer <jwt_token>
```

Response:
```json
{
  "verification_id": "123e4567-e89b-12d3-a456-426614174000",
  "user_id": "123e4567-e89b-12d3-a456-426614174000",
  "status": "APPROVED",
  "is_accredited": true,
  "verified_at": "2026-02-02T10:00:00Z",
  "expires_at": "2027-02-02T10:00:00Z"
}
```

### Admin Approve Verification

```bash
POST /api/admin/accredited-investor/{verification_id}/approve
Authorization: Bearer <jwt_token>
Content-Type: application/json

{
  "expires_in_days": 365
}
```

## Compliance Notes

This implementation follows SEC regulations for accredited investor verification:

- **Rule 501 of Regulation D**: Defines accredited investor criteria
- **Rule 506(c)**: Requires reasonable steps to verify accredited status
- **Verification Methods**: Implements all standard verification methods
- **Record Retention**: Verification records are retained indefinitely
- **Expiration**: Verifications can be set to expire (typically 90 days to 5 years)

## Module Registration

The following files were updated to register the new modules:
- `backend/src/repositories/mod.rs`: Added `accredited_investor` module
- `backend/src/services/mod.rs`: Added `accredited_investor` module
- `backend/src/handlers/mod.rs`: Added `accredited_investor` module
- `backend/src/models/mod.rs`: Already included (pre-existing)

## Next Steps

1. **Run Database Migration**: Execute the migration to create the table
2. **Test Endpoints**: Use Postman or curl to test all endpoints
3. **Implement RBAC**: Add role-based access control for admin endpoints
4. **Third-Party Integration**: Integrate with VerifyInvestor or North Capital
5. **Background Jobs**: Implement scheduled job for expiration checking
6. **Frontend Integration**: Create UI for verification submission and status checking
7. **Document Upload**: Implement secure document upload and storage
8. **Notifications**: Add email notifications for status changes

## Conclusion

The Accredited Investor Verification Service is now implemented and ready for testing. The service provides a complete workflow for users to submit verification requests, admins to review and approve/reject them, and the system to track accreditation status for compliance with securities regulations.
