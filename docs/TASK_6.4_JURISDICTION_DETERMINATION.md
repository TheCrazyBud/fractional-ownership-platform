# Task 6.4: Jurisdiction Determination Implementation

## Overview

This document describes the implementation of jurisdiction determination for the Co-Ownership Marketplace platform. The system determines user jurisdiction based on IP address geolocation and KYC data, then applies jurisdiction-specific compliance rules.

## Implementation Summary

### Components Implemented

1. **JurisdictionService** (`backend/src/services/jurisdiction.rs`)
   - IP geolocation using MaxMind GeoLite2 database
   - Jurisdiction determination with fallback to KYC data
   - Jurisdiction-specific rules engine
   - Eligibility checking for user actions

2. **ComplianceService Extensions** (`backend/src/services/compliance.rs`)
   - Integration with JurisdictionService
   - Jurisdiction determination methods
   - Eligibility checking methods

3. **API Handlers** (`backend/src/handlers/jurisdiction.rs`)
   - POST `/api/jurisdiction/determine` - Determine user jurisdiction
   - GET `/api/jurisdiction/:user_id` - Get user jurisdiction
   - POST `/api/jurisdiction/check-eligibility` - Check action eligibility

### Requirements Validated

- **Requirement 15.1**: Determine jurisdiction based on IP address and KYC data
- **Requirement 15.2**: Apply jurisdiction-specific rules (investment limits, accreditation requirements, restricted assets)

## Architecture

### Jurisdiction Determination Flow

```
User Request
    ↓
1. Extract IP Address (from request or parameter)
    ↓
2. MaxMind GeoIP Lookup
    ↓
3. If IP lookup fails → Fallback to KYC Data
    ↓
4. Load Jurisdiction-Specific Rules
    ↓
5. Store Determination in Compliance Records
    ↓
6. Update User's Jurisdiction Fields
    ↓
Return Jurisdiction with Rules
```

### Jurisdiction Rules Engine

The rules engine supports multiple rule types:

1. **InvestmentLimit**: Maximum investment amount per asset
2. **AccreditedInvestorRequired**: Accreditation requirement for high-value investments
3. **AssetTypeRestriction**: Restricted asset types per jurisdiction
4. **HoldingPeriod**: Minimum holding period before transfer
5. **Restricted**: Complete access restriction (sanctions)

### Example Jurisdiction Rules

#### United States (US)
- Accredited investor required for investments > $10,000
- State-specific rules:
  - **California (CA)**: Max $100,000 for non-accredited investors
  - **New York (NY)**: Max $50,000 for non-accredited investors, 12-month holding period

#### United Kingdom (GB)
- Max 10% of net investable assets for non-sophisticated investors

#### Restricted Countries
- China (CN), North Korea (KP), Iran (IR), Syria (SY): Complete restriction due to OFAC sanctions

## API Documentation

### 1. Determine Jurisdiction

**Endpoint**: `POST /api/jurisdiction/determine`

**Authentication**: Required (JWT)

**Request Body**:
```json
{
  "ip_address": "192.168.1.1"  // Optional, uses request IP if not provided
}
```

**Response**:
```json
{
  "user_id": "550e8400-e29b-41d4-a716-446655440000",
  "jurisdiction": {
    "country": "US",
    "state": "CA",
    "rules": [
      {
        "rule_type": "AccreditedInvestorRequired",
        "description": "Accredited investor status required for investments over $10,000",
        "parameters": {
          "threshold_usd": 10000,
          "verification_required": true
        }
      },
      {
        "rule_type": "InvestmentLimit",
        "description": "Maximum investment of $100,000 per asset for non-accredited investors",
        "parameters": {
          "max_investment_usd": 100000,
          "applies_to": "non_accredited"
        }
      }
    ],
    "determination_method": "IpAddress"
  },
  "determined_at": "2024-01-15T10:30:00Z"
}
```

### 2. Get User Jurisdiction

**Endpoint**: `GET /api/jurisdiction/:user_id`

**Authentication**: Required (JWT, own jurisdiction only)

**Response**:
```json
{
  "country": "US",
  "state": "CA",
  "rules": [...],
  "determination_method": "IpAddress"
}
```

### 3. Check Eligibility

**Endpoint**: `POST /api/jurisdiction/check-eligibility`

**Authentication**: Required (JWT)

**Request Body**:
```json
{
  "action": "purchase_asset",
  "parameters": {
    "investment_amount_usd": 50000,
    "is_accredited_investor": false,
    "asset_type": "REAL_ESTATE"
  }
}
```

**Response**:
```json
{
  "user_id": "550e8400-e29b-41d4-a716-446655440000",
  "action": "purchase_asset",
  "eligible": false,
  "reasons": [
    "Accredited investor status required for investments over $10,000"
  ],
  "required_actions": [
    "Complete accredited investor verification"
  ]
}
```

## Database Schema

The jurisdiction information is stored in the `users` table:

```sql
-- Users table (existing)
CREATE TABLE users (
    id UUID PRIMARY KEY,
    email VARCHAR(255) UNIQUE NOT NULL,
    kyc_status VARCHAR(50) NOT NULL DEFAULT 'PENDING',
    jurisdiction_country VARCHAR(2),      -- ISO 3166-1 alpha-2 country code
    jurisdiction_state VARCHAR(50),       -- State/province code
    created_at TIMESTAMP NOT NULL,
    updated_at TIMESTAMP NOT NULL,
    last_login_at TIMESTAMP
);
```

Jurisdiction determinations are also logged in `compliance_records`:

```sql
-- Compliance records table (existing)
CREATE TABLE compliance_records (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id),
    record_type VARCHAR(50) NOT NULL,     -- 'AUDIT_TRAIL' for jurisdiction
    data JSONB NOT NULL,                  -- Contains jurisdiction details
    created_at TIMESTAMP NOT NULL,
    expires_at TIMESTAMP
);
```

## MaxMind GeoIP Database Setup

### Installation

1. **Download GeoLite2 Database**:
   - Sign up for a free MaxMind account: https://www.maxmind.com/en/geolite2/signup
   - Download GeoLite2-City.mmdb

2. **Place Database File**:
   ```bash
   mkdir -p data
   cp GeoLite2-City.mmdb data/
   ```

3. **Alternative Paths** (checked in order):
   - `data/GeoLite2-City.mmdb`
   - `/usr/share/GeoIP/GeoLite2-City.mmdb`
   - `/var/lib/GeoIP/GeoLite2-City.mmdb`
   - Path from `GEOIP_DATABASE_PATH` environment variable

### Environment Variables

```bash
# Optional: Custom GeoIP database path
GEOIP_DATABASE_PATH=/path/to/GeoLite2-City.mmdb
```

### Fallback Behavior

If the GeoIP database is not available:
- The service will log a warning
- IP-based determination will be skipped
- System will fall back to KYC data for jurisdiction determination
- If KYC data is also unavailable, an error will be returned

## Integration with User Registration

The jurisdiction determination should be called during or after user registration:

```rust
// Example integration in user registration flow
async fn register_user(
    user_service: &UserService,
    compliance_service: &ComplianceService,
    email: &str,
    wallet_address: &str,
    ip_address: Option<String>,
) -> Result<User, AppError> {
    // 1. Create user
    let user = user_service.register(email, wallet_address).await?;
    
    // 2. Determine jurisdiction
    let jurisdiction = compliance_service
        .determine_jurisdiction(user.id, ip_address)
        .await?;
    
    // 3. Check if jurisdiction is restricted
    if jurisdiction.jurisdiction.rules.iter().any(|r| matches!(r.rule_type, RuleType::Restricted)) {
        return Err(AppError::Forbidden("Registration not allowed from your jurisdiction".to_string()));
    }
    
    Ok(user)
}
```

## Integration with Asset Purchase

The jurisdiction eligibility check should be called before allowing asset purchases:

```rust
// Example integration in asset purchase flow
async fn purchase_asset(
    compliance_service: &ComplianceService,
    user_id: Uuid,
    asset_id: Uuid,
    investment_amount: f64,
    is_accredited: bool,
) -> Result<(), AppError> {
    // 1. Check KYC/AML eligibility
    if !compliance_service.is_eligible_for_transactions(user_id).await? {
        return Err(AppError::Forbidden("Complete KYC/AML verification first".to_string()));
    }
    
    // 2. Check jurisdiction eligibility
    let parameters = serde_json::json!({
        "investment_amount_usd": investment_amount,
        "is_accredited_investor": is_accredited,
        "asset_type": "REAL_ESTATE"
    });
    
    let eligibility = compliance_service
        .check_jurisdiction_eligibility(user_id, "purchase_asset", &parameters)
        .await?;
    
    if !eligibility.eligible {
        return Err(AppError::Forbidden(format!(
            "Purchase not allowed: {}",
            eligibility.reasons.join(", ")
        )));
    }
    
    // 3. Proceed with purchase...
    Ok(())
}
```

## Testing

### Unit Tests

The jurisdiction service includes unit tests for:
- Rule type display formatting
- Jurisdiction determination logic
- Eligibility checking

Run tests:
```bash
cd backend
cargo test services::jurisdiction
```

### Integration Testing

Test the complete flow:

1. **Determine Jurisdiction**:
```bash
curl -X POST http://localhost:8080/api/jurisdiction/determine \
  -H "Authorization: Bearer $JWT_TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"ip_address": "8.8.8.8"}'
```

2. **Get Jurisdiction**:
```bash
curl http://localhost:8080/api/jurisdiction/$USER_ID \
  -H "Authorization: Bearer $JWT_TOKEN"
```

3. **Check Eligibility**:
```bash
curl -X POST http://localhost:8080/api/jurisdiction/check-eligibility \
  -H "Authorization: Bearer $JWT_TOKEN" \
  -H "Content-Type: application/json" \
  -d '{
    "action": "purchase_asset",
    "parameters": {
      "investment_amount_usd": 50000,
      "is_accredited_investor": false,
      "asset_type": "REAL_ESTATE"
    }
  }'
```

## Compliance Records

All jurisdiction determinations are logged in the `compliance_records` table with:
- User ID
- Record type: `AUDIT_TRAIL`
- Data containing:
  - Country and state
  - Determination method (IP or KYC)
  - IP address used (if applicable)
  - Applied rules
  - Timestamp

This provides a complete audit trail for regulatory compliance.

## Future Enhancements

1. **Dynamic Rules Loading**: Load rules from database instead of hardcoded
2. **Rule Versioning**: Track changes to jurisdiction rules over time
3. **Accredited Investor Verification**: Integrate with third-party verification services
4. **Regulatory Reporting**: Generate jurisdiction-specific compliance reports
5. **Multi-Jurisdiction Support**: Handle users with multiple jurisdictions
6. **Rule Exceptions**: Allow manual overrides for specific users
7. **GeoIP Database Updates**: Automated updates of MaxMind database

## Security Considerations

1. **IP Spoofing**: IP addresses can be spoofed; always verify with KYC data
2. **VPN Detection**: Consider integrating VPN/proxy detection services
3. **Sanctions Screening**: Regularly update sanctions lists
4. **Data Privacy**: Ensure GDPR compliance when storing location data
5. **Access Control**: Only allow users to view their own jurisdiction data

## Monitoring and Alerts

Monitor the following metrics:
- Jurisdiction determination success rate
- GeoIP database availability
- Restricted jurisdiction access attempts
- Eligibility check failures
- Rule application errors

Set up alerts for:
- GeoIP database failures
- High rate of restricted jurisdiction attempts
- Unusual patterns in jurisdiction determination

## References

- MaxMind GeoLite2: https://dev.maxmind.com/geoip/geolite2-free-geolocation-data
- OFAC Sanctions: https://home.treasury.gov/policy-issues/office-of-foreign-assets-control-sanctions-programs-and-information
- SEC Accredited Investor: https://www.sec.gov/education/capitalraising/building-blocks/accredited-investor
- Requirements 15.1, 15.2 in `.kiro/specs/co-ownership-marketplace/requirements.md`
