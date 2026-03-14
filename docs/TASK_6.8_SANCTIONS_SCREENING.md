# Task 6.8: Sanctions Screening Implementation

## Overview

This document describes the implementation of sanctions screening functionality for the Universal Co-Ownership Marketplace Platform, fulfilling **Requirement 15.7**: "Platform SHALL restrict access from sanctioned countries per OFAC guidelines."

## Implementation Summary

### Components Implemented

1. **SanctionsService** (`backend/src/services/sanctions.rs`)
   - OFAC SDN list integration
   - In-memory cache for fast lookups
   - Registration and transaction screening
   - Country and address sanctions checks

2. **ComplianceService Extensions** (`backend/src/services/compliance.rs`)
   - Sanctions screening integration
   - Initialization methods
   - Helper methods for sanctions checks

3. **API Endpoints** (`backend/src/handlers/compliance.rs`)
   - `POST /api/compliance/sanctions/screen` - Screen user for sanctions
   - `GET /api/compliance/sanctions/status/:user_id` - Get sanctions status
   - `GET /api/compliance/sanctions/statistics` - Get sanctions statistics (admin)

4. **Tests**
   - Unit tests: `backend/src/services/sanctions_test.rs`
   - Integration tests: `backend/tests/sanctions_integration_test.rs`

5. **Documentation**
   - Implementation summary: `backend/SANCTIONS_IMPLEMENTATION_SUMMARY.md`
   - This task documentation: `docs/TASK_6.8_SANCTIONS_SCREENING.md`

## Features

### Sanctioned Countries (OFAC Comprehensive Sanctions)

- **KP** - North Korea
- **IR** - Iran
- **SY** - Syria
- **CU** - Cuba
- **CN** - China (partial sanctions)

### Screening Capabilities

1. **Registration Screening**
   - Name matching (exact and fuzzy)
   - Country verification
   - Wallet address check
   - IP address-based country detection

2. **Transaction Screening**
   - Wallet address verification
   - Country of origin check
   - Real-time blocking

3. **OFAC SDN List Integration**
   - Downloads OFAC Specially Designated Nationals list
   - Parses CSV format
   - Updates in-memory cache
   - Supports periodic updates

### Blocking Logic

When a sanctions match is detected:

1. **Registration**: User registration is blocked
2. **Transactions**: Transaction is rejected immediately
3. **Logging**: All matches are logged with details
4. **Compliance Record**: Screening result stored for audit trail
5. **User Notification**: User informed of restriction

## API Usage

### Screen User for Sanctions

```bash
POST /api/compliance/sanctions/screen
Authorization: Bearer <jwt_token>
Content-Type: application/json

{
  "user_id": "123e4567-e89b-12d3-a456-426614174000",
  "full_name": "John Doe",
  "country": "US",
  "wallet_address": "SomeWalletAddress123",
  "ip_address": "192.168.1.1"
}
```

**Response:**
```json
{
  "user_id": "123e4567-e89b-12d3-a456-426614174000",
  "is_sanctioned": false,
  "match_type": null,
  "match_details": null,
  "screened_at": "2024-01-15T10:30:00Z"
}
```

### Get Sanctions Status

```bash
GET /api/compliance/sanctions/status/123e4567-e89b-12d3-a456-426614174000
Authorization: Bearer <jwt_token>
```

**Response:**
```json
{
  "user_id": "123e4567-e89b-12d3-a456-426614174000",
  "is_sanctioned": false,
  "match_type": null,
  "match_details": null,
  "screened_at": "2024-01-15T10:30:00Z"
}
```

### Get Statistics (Admin Only)

```bash
GET /api/compliance/sanctions/statistics
Authorization: Bearer <jwt_token>
```

**Response:**
```json
{
  "total_names": 1000,
  "total_addresses": 50,
  "total_countries": 5,
  "last_updated": "2024-01-15T00:00:00Z"
}
```

## Integration with Existing Services

### User Registration Flow

```rust
// 1. User submits registration
// 2. Screen for sanctions
let sanctions_result = compliance_service
    .screen_sanctions_registration(SanctionsScreeningRequest {
        user_id,
        full_name: Some(kyc_data.full_name),
        country: Some(jurisdiction.country),
        wallet_address: Some(wallet_address),
        ip_address: Some(ip_address),
    })
    .await?;

// 3. Block if sanctioned
if sanctions_result.is_sanctioned {
    return Err(AppError::Forbidden(
        "Registration blocked due to sanctions".to_string()
    ));
}

// 4. Continue with registration
```

### Transaction Flow

```rust
// 1. User initiates transaction
// 2. Screen transaction
let sanctions_result = compliance_service
    .screen_sanctions_transaction(
        user_id,
        wallet_address,
        Some(&country_code)
    )
    .await?;

// 3. Block if sanctioned
if sanctions_result.is_sanctioned {
    return Err(AppError::Forbidden(
        "Transaction blocked due to sanctions".to_string()
    ));
}

// 4. Process transaction
```

## Data Storage

All sanctions screenings are stored in the `compliance_records` table:

```sql
INSERT INTO compliance_records (
    user_id,
    record_type,
    data,
    created_at
) VALUES (
    $1,
    'SANCTIONS_CHECK',
    '{
        "is_sanctioned": false,
        "screened_at": "2024-01-15T10:30:00Z"
    }',
    NOW()
);
```

## Testing

### Unit Tests

Run unit tests:
```bash
cargo test --lib sanctions
```

### Integration Tests

Run integration tests (requires test database):
```bash
# Set up test database
export DATABASE_URL="postgresql://postgres:postgres@localhost/co_ownership_test"

# Run tests
cargo test --test sanctions_integration_test
```

### Test Coverage

- ✅ Sanctioned country detection
- ✅ Non-sanctioned country verification
- ✅ Transaction screening
- ✅ Multiple screenings for same user
- ✅ Case-insensitive country checks
- ✅ Statistics retrieval
- ✅ CSV parsing
- ✅ Record storage

## Compliance

### Requirement 15.7 Validation

✅ **"Platform SHALL restrict access from sanctioned countries per OFAC guidelines"**

**Implementation:**
- Sanctioned countries list maintained (KP, IR, SY, CU, CN)
- Registration blocked for users from sanctioned countries
- Transactions blocked from sanctioned countries
- OFAC SDN list integrated for comprehensive screening
- All screenings logged for audit trail (10-year retention)

### Audit Trail

- **Record Type**: `SANCTIONS_CHECK`
- **Retention**: 10 years (per compliance requirements)
- **Data Stored**: User ID, screening result, match details, timestamp
- **Access**: Compliance officers can query screening history

## Security Considerations

1. **Data Privacy**: Sanctions screening results stored securely
2. **Access Control**: Only authenticated users can screen themselves
3. **Rate Limiting**: API endpoints rate-limited via actix-governor
4. **Audit Logging**: All screenings logged for compliance
5. **False Positives**: Fuzzy name matching may produce false positives - manual review recommended

## Performance

- **In-Memory Cache**: O(1) lookups for countries and addresses
- **Name Matching**: O(n) for fuzzy matching (n = SDN entries)
- **Concurrent Access**: RwLock allows multiple concurrent reads
- **Update Overhead**: Write lock only during OFAC list updates

## Future Enhancements

1. **Automated Updates**: Scheduled job to update OFAC list daily
2. **Enhanced Name Matching**: Levenshtein distance for better fuzzy matching
3. **Address Screening**: Integration with Chainalysis for wallet sanctions
4. **Manual Review Queue**: Interface for compliance officers
5. **Whitelist Management**: Allow approved users from restricted regions
6. **Real-time OFAC API**: Direct integration with OFAC API
7. **Multi-language Support**: Handle names in different character sets
8. **Risk Scoring**: Assign risk scores instead of binary sanctioned/not-sanctioned

## Deployment

### Environment Variables

No additional environment variables required. The service uses:
- Existing database connection (via `DATABASE_URL`)
- OFAC public CSV endpoint (no authentication required)

### Initialization

Add to application startup:

```rust
// Initialize sanctions service
compliance_service.initialize_sanctions().await?;
```

### Monitoring

Key metrics to monitor:
- Number of sanctions screenings per day
- Number of sanctions matches (by type)
- OFAC list update success/failure
- API endpoint response times
- False positive rate

## Related Tasks

- **Task 6.1**: ✅ KYC integration (Sumsub) - Complete
- **Task 6.2**: ✅ AML integration (Chainalysis) - Complete
- **Task 6.4**: ✅ Jurisdiction determination - Complete
- **Task 6.6**: ✅ Compliance record retention - Complete
- **Task 6.8**: ✅ Sanctions screening - **COMPLETE**
- **Task 6.9**: ⏳ Property test for sanctions screening - Pending

## References

- OFAC SDN List: https://www.treasury.gov/ofac/downloads/sdn.csv
- OFAC Guidelines: https://home.treasury.gov/policy-issues/office-of-foreign-assets-control-sanctions-programs-and-information
- Requirements: `.kiro/specs/co-ownership-marketplace/requirements.md` (Requirement 15.7)
- Design: `.kiro/specs/co-ownership-marketplace/design.md` (Property 67)

## Conclusion

The sanctions screening implementation provides comprehensive OFAC compliance for the Universal Co-Ownership Marketplace Platform. It integrates seamlessly with existing KYC/AML workflows and provides robust blocking logic for sanctioned entities, countries, and addresses.

**Status**: ✅ Task 6.8 Complete

**Next Steps**: Implement property-based tests for sanctions screening (Task 6.9)
