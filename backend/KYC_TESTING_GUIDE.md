# KYC Integration Testing Guide

## Prerequisites

1. **Sumsub Account**: Sign up at https://sumsub.com/
2. **API Credentials**: Get your App Token and Secret Key from Sumsub dashboard
3. **Environment Variables**: Set the following in your `.env` file:

```bash
# Sumsub API Credentials
SUMSUB_APP_TOKEN=your_app_token_here
SUMSUB_SECRET_KEY=your_secret_key_here

# Database
DATABASE_URL=postgresql://user:password@localhost:5432/co_ownership_marketplace

# Redis
REDIS_URL=redis://localhost:6379

# JWT
JWT_SECRET=your_jwt_secret_here

# Sentry (optional)
SENTRY_DSN=your_sentry_dsn_here
```

## Testing Workflow

### 1. Start the Backend Server

```bash
cd backend
cargo run
```

The server should start on `http://localhost:8080`

### 2. Register a User

```bash
curl -X POST http://localhost:8080/api/users/register \
  -H "Content-Type: application/json" \
  -d '{
    "email": "test@example.com",
    "wallet_address": "7EqQdEULxWcraVx3mXKFjc84LhCkMGZCkRuDpvcMwJeK",
    "wallet_signature": "your_signature_here"
  }'
```

**Note**: You need to generate a valid Solana wallet signature. Use the Solana CLI or a wallet library to sign the message: `"Register with email: test@example.com"`

### 3. Login

```bash
curl -X POST http://localhost:8080/api/auth/login \
  -H "Content-Type: application/json" \
  -d '{
    "identifier": "test@example.com",
    "signature": "your_login_signature_here",
    "timestamp": 1234567890
  }'
```

**Note**: Sign the message: `"Login at timestamp: 1234567890"` with your wallet

Save the `access_token` from the response for subsequent requests.

### 4. Initiate KYC Verification

```bash
curl -X POST http://localhost:8080/api/compliance/kyc/initiate \
  -H "Authorization: Bearer YOUR_ACCESS_TOKEN" \
  -H "Content-Type: application/json" \
  -d '{
    "user_id": "user-uuid-from-registration",
    "level_name": "basic-kyc-level"
  }'
```

**Response**:
```json
{
  "applicant_id": "sumsub_applicant_id",
  "access_token": "sdk_access_token",
  "sdk_url": "https://api.sumsub.com/websdk"
}
```

### 5. Complete KYC in Sumsub

Use the `access_token` and `sdk_url` from step 4 to integrate the Sumsub SDK in your frontend:

```javascript
import SumsubWebSdk from '@sumsub/websdk-react';

function KycVerification({ accessToken }) {
  return (
    <SumsubWebSdk
      accessToken={accessToken}
      expirationHandler={() => {
        // Refresh token if needed
      }}
      config={{
        lang: 'en',
        theme: 'dark',
      }}
      options={{
        addViewportTag: false,
        adaptIframeHeight: true,
      }}
      onMessage={(type, payload) => {
        console.log('Sumsub message:', type, payload);
      }}
      onError={(error) => {
        console.error('Sumsub error:', error);
      }}
    />
  );
}
```

### 6. Check KYC Status

```bash
curl -X GET http://localhost:8080/api/compliance/kyc/status/user-uuid \
  -H "Authorization: Bearer YOUR_ACCESS_TOKEN"
```

**Response**:
```json
{
  "user_id": "user-uuid",
  "kyc_status": "PENDING|APPROVED|REJECTED"
}
```

### 7. View KYC Records

```bash
curl -X GET http://localhost:8080/api/compliance/kyc/records/user-uuid \
  -H "Authorization: Bearer YOUR_ACCESS_TOKEN"
```

**Response**: Array of compliance records with verification details

## Testing Webhook Locally

### Option 1: Using ngrok

1. Install ngrok: https://ngrok.com/
2. Start ngrok tunnel:
```bash
ngrok http 8080
```

3. Configure webhook URL in Sumsub dashboard:
```
https://your-ngrok-url.ngrok.io/api/compliance/kyc/webhook
```

### Option 2: Manual Webhook Simulation

For testing purposes, you can manually trigger the webhook endpoint:

```bash
curl -X POST http://localhost:8080/api/compliance/kyc/webhook \
  -H "Content-Type: application/json" \
  -d '{
    "applicant_id": "test_applicant_id",
    "inspection_id": "test_inspection_id",
    "correlation_id": "test_correlation_id",
    "external_user_id": "user-uuid",
    "type": "applicantReviewed",
    "review_status": "completed",
    "created_at": "2024-01-01T00:00:00Z"
  }'
```

**Note**: This will fail if the applicant_id doesn't exist in Sumsub. Use a real applicant_id from step 4.

## Sumsub Sandbox Environment

Sumsub provides a sandbox environment for testing:

1. Use sandbox credentials from your Sumsub dashboard
2. In sandbox mode, you can:
   - Upload test documents
   - Simulate different verification outcomes
   - Test webhook delivery

## Common Issues

### 1. HMAC Signature Mismatch

**Error**: "Invalid signature" or 401 Unauthorized from Sumsub

**Solution**: 
- Verify your `SUMSUB_SECRET_KEY` is correct
- Check that the timestamp is being included in the signature
- Ensure the request body is exactly as sent (no extra whitespace)

### 2. Applicant Already Exists

**Error**: "User already has approved KYC"

**Solution**: 
- Use a different user or email
- Or manually update the user's KYC status in the database to PENDING

### 3. Webhook Not Received

**Solution**:
- Check ngrok is running and forwarding to port 8080
- Verify webhook URL is configured correctly in Sumsub dashboard
- Check Sumsub webhook logs in their dashboard
- Ensure your server is accessible from the internet

### 4. Database Connection Error

**Solution**:
- Verify PostgreSQL is running
- Check `DATABASE_URL` in `.env` is correct
- Ensure the database schema is migrated (run migrations)

## Verification Flow Diagram

```
┌─────────┐
│  User   │
└────┬────┘
     │
     │ 1. Register
     ▼
┌─────────────┐
│   Backend   │
└──────┬──────┘
       │
       │ 2. Initiate KYC
       ▼
┌──────────────┐
│   Sumsub     │
│   Create     │
│  Applicant   │
└──────┬───────┘
       │
       │ 3. Return SDK Token
       ▼
┌──────────────┐
│   Frontend   │
│  Sumsub SDK  │
└──────┬───────┘
       │
       │ 4. User Uploads Documents
       │    & Completes Liveness
       ▼
┌──────────────┐
│   Sumsub     │
│   Review     │
└──────┬───────┘
       │
       │ 5. Webhook Callback
       ▼
┌──────────────┐
│   Backend    │
│  Update KYC  │
│   Status     │
└──────────────┘
```

## Next Steps

After successful KYC integration testing:

1. Integrate KYC check into asset purchase flow
2. Add KYC expiration handling (2 years)
3. Implement AML screening (Task 6.2)
4. Add accredited investor verification for high-value assets
5. Set up production webhook endpoint with proper security

## Support

For issues with:
- **Sumsub API**: Contact Sumsub support or check their documentation at https://docs.sumsub.com/
- **Backend Implementation**: Check the logs in `backend/logs/` or Sentry dashboard
- **Database Issues**: Check PostgreSQL logs and connection settings
