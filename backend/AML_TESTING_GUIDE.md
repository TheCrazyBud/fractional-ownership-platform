# AML Integration Testing Guide

## Prerequisites

1. **Chainalysis Account**: Sign up at https://www.chainalysis.com/
2. **API Credentials**: Get your API Key from Chainalysis dashboard
3. **Environment Variables**: Set the following in your `.env` file:

```bash
# Chainalysis API Credentials
CHAINALYSIS_API_KEY=your_api_key_here

# Database
DATABASE_URL=postgresql://user:password@localhost:5432/co_ownership_marketplace

# Redis
REDIS_URL=redis://localhost:6379

# JWT
JWT_SECRET=your_jwt_secret_here

# Sumsub (for KYC)
SUMSUB_APP_TOKEN=your_app_token_here
SUMSUB_SECRET_KEY=your_secret_key_here
```

## Testing Workflow

### 1. Start the Backend Server

```bash
cd backend
cargo run
```

The server should start on `http://localhost:8080`

### 2. Register and Authenticate User

Follow the KYC Testing Guide to register a user and obtain an access token.

### 3. Complete KYC Verification

Before performing AML screening, users must complete KYC verification. Follow the KYC Testing Guide to complete this step.

### 4. Perform AML Screening

```bash
curl -X POST http://localhost:8080/api/compliance/aml/screen \
  -H "Authorization: Bearer YOUR_ACCESS_TOKEN" \
  -H "Content-Type: application/json" \
  -d '{
    "user_id": "user-uuid-from-registration",
    "wallet_address": "7EqQdEULxWcraVx3mXKFjc84LhCkMGZCkRuDpvcMwJeK",
    "chain": "solana"
  }'
```

**Supported Chains**:
- `solana` or `sol`
- `ethereum` or `eth`
- `bitcoin` or `btc`

**Response**:
```json
{
  "user_id": "user-uuid",
  "wallet_address": "7EqQdEULxWcraVx3mXKFjc84LhCkMGZCkRuDpvcMwJeK",
  "risk_level": "LOW|MEDIUM|HIGH|SEVERE",
  "risk_reason": "Optional reason for risk assessment",
  "flags": [
    "sanctions: 0.00%",
    "stolen funds: 0.00%"
  ],
  "screened_at": "2024-01-01T00:00:00Z",
  "is_blocked": false
}
```

### 5. View AML Screening Records

```bash
curl -X GET http://localhost:8080/api/compliance/aml/records/user-uuid \
  -H "Authorization: Bearer YOUR_ACCESS_TOKEN"
```

**Response**: Array of compliance records with AML screening details

### 6. Check Transaction Eligibility

```bash
curl -X GET http://localhost:8080/api/compliance/eligibility/user-uuid \
  -H "Authorization: Bearer YOUR_ACCESS_TOKEN"
```

**Response**:
```json
{
  "user_id": "user-uuid",
  "is_eligible": true,
  "has_kyc": true,
  "has_aml": true
}
```

## Risk Level Assessment

The AML screening service assesses risk levels based on Chainalysis data:

### Risk Levels

1. **LOW**: No significant risk indicators
   - Clean transaction history
   - No exposure to high-risk entities
   - User can proceed with transactions

2. **MEDIUM**: Some minor risk indicators
   - Limited exposure to medium-risk entities
   - User can proceed with transactions but may require additional monitoring

3. **HIGH**: Significant risk indicators
   - Exposure to high-risk entities or activities
   - **User is BLOCKED from platform**
   - Compliance team notified

4. **SEVERE**: Critical risk indicators
   - Direct exposure to sanctions, stolen funds, ransomware, or terrorism financing
   - **User is BLOCKED from platform**
   - Compliance team notified immediately

### Blocking Logic

Users with **HIGH** or **SEVERE** risk levels are automatically blocked from:
- Making asset purchases
- Trading on secondary market
- Receiving revenue distributions
- Any other platform transactions

## AML Screening Flow

```
┌─────────┐
│  User   │
└────┬────┘
     │
     │ 1. Complete KYC
     ▼
┌─────────────┐
│   Backend   │
│  KYC Check  │
└──────┬──────┘
       │
       │ 2. Request AML Screening
       ▼
┌──────────────┐
│   Backend    │
│  Register    │
│  Address     │
└──────┬───────┘
       │
       │ 3. Register with Chainalysis
       ▼
┌──────────────┐
│ Chainalysis  │
│   Register   │
│   Address    │
└──────┬───────┘
       │
       │ 4. Screen Address
       ▼
┌──────────────┐
│ Chainalysis  │
│   Screen     │
│   Address    │
└──────┬───────┘
       │
       │ 5. Return Risk Assessment
       ▼
┌──────────────┐
│   Backend    │
│  Assess Risk │
│  Store Result│
└──────┬───────┘
       │
       │ 6. Block if HIGH/SEVERE
       ▼
┌──────────────┐
│   Backend    │
│ Update User  │
│   Status     │
└──────────────┘
```

## Testing Different Risk Scenarios

### Testing with Clean Addresses

Use well-known exchange addresses or your own personal wallets for LOW risk testing:

```bash
# Solana - Phantom Wallet (example)
{
  "wallet_address": "7EqQdEULxWcraVx3mXKFjc84LhCkMGZCkRuDpvcMwJeK",
  "chain": "solana"
}

# Ethereum - Coinbase (example)
{
  "wallet_address": "0x71660c4005BA85c37ccec55d0C4493E66Fe775d3",
  "chain": "ethereum"
}
```

### Testing with Chainalysis Test Addresses

Chainalysis provides test addresses for different risk levels in their sandbox environment. Contact Chainalysis support for test addresses.

## Integration with User Registration Flow

AML screening should be performed:

1. **During user registration** - Screen the primary wallet address
2. **When adding new wallet addresses** - Screen each new address
3. **Periodically** - Re-screen addresses every 30-90 days
4. **Before high-value transactions** - Additional screening for large purchases

## Common Issues

### 1. API Key Invalid

**Error**: "Chainalysis API request failed" or 401 Unauthorized

**Solution**: 
- Verify your `CHAINALYSIS_API_KEY` is correct
- Check that the API key has proper permissions
- Ensure you're using the correct environment (sandbox vs production)

### 2. Address Already Registered

**Error**: 409 Conflict when registering address

**Solution**: This is expected behavior. The service handles this gracefully and proceeds with screening.

### 3. Unsupported Chain

**Error**: "Invalid chain" or screening fails

**Solution**: 
- Verify the chain name is one of: `solana`, `ethereum`, `bitcoin`
- Check that Chainalysis supports the chain in your subscription

### 4. User Not Found

**Error**: "User not found"

**Solution**: 
- Verify the user_id is correct
- Ensure the user has completed registration
- Check database connection

### 5. KYC Not Completed

**Error**: User cannot proceed with transactions

**Solution**: 
- Complete KYC verification first
- Check KYC status: `GET /api/compliance/kyc/status/:user_id`
- Ensure KYC status is "APPROVED"

## Compliance Requirements

### Requirements Validated

This AML integration validates the following requirements:

- **Requirement 4.4**: AML screening performed on all users
- **Requirement 4.5**: High-risk users blocked from platform

### Compliance Record Retention

AML screening records are retained for **7 years** as required by regulatory compliance (Requirement 4.6).

## Production Considerations

### 1. Webhook Integration

For production, consider setting up webhooks from Chainalysis for real-time risk updates:

```bash
# Configure webhook URL in Chainalysis dashboard
https://your-domain.com/api/compliance/aml/webhook
```

### 2. Periodic Re-screening

Implement a background job to re-screen addresses periodically:

```rust
// Example: Re-screen all users every 30 days
async fn periodic_aml_rescreening() {
    // Get all users with wallet addresses
    // For each user, call screen_aml
    // Update compliance records
}
```

### 3. Manual Review Process

For HIGH and SEVERE risk users:
- Notify compliance team immediately
- Provide manual review interface
- Allow compliance officers to override blocking if justified
- Document all decisions in audit trail

### 4. Rate Limiting

Chainalysis API has rate limits. Implement:
- Request queuing for bulk screening
- Exponential backoff for retries
- Caching of recent screening results

### 5. Monitoring and Alerts

Set up monitoring for:
- Failed AML screening requests
- High/Severe risk user detections
- API errors and timeouts
- Unusual patterns in risk assessments

## Next Steps

After successful AML integration testing:

1. Integrate AML check into asset purchase flow
2. Add AML check to wallet address addition
3. Implement periodic re-screening (every 30-90 days)
4. Set up compliance team notifications for high-risk users
5. Create manual review interface for compliance officers
6. Implement sanctions screening (Task 6.8)
7. Add jurisdiction-specific compliance rules (Task 6.4)

## Support

For issues with:
- **Chainalysis API**: Contact Chainalysis support or check their documentation
- **Backend Implementation**: Check the logs in `backend/logs/` or Sentry dashboard
- **Database Issues**: Check PostgreSQL logs and connection settings
- **Compliance Questions**: Consult with legal and compliance team

## API Reference

### POST /api/compliance/aml/screen

Screen a wallet address for AML risk.

**Request**:
```json
{
  "user_id": "uuid",
  "wallet_address": "string",
  "chain": "solana|ethereum|bitcoin"
}
```

**Response**:
```json
{
  "user_id": "uuid",
  "wallet_address": "string",
  "risk_level": "LOW|MEDIUM|HIGH|SEVERE",
  "risk_reason": "string|null",
  "flags": ["string"],
  "screened_at": "timestamp",
  "is_blocked": boolean
}
```

### GET /api/compliance/aml/records/:user_id

Get AML screening records for a user.

**Response**: Array of compliance records

### GET /api/compliance/eligibility/:user_id

Check if user is eligible for transactions.

**Response**:
```json
{
  "user_id": "uuid",
  "is_eligible": boolean,
  "has_kyc": boolean,
  "has_aml": boolean
}
```
