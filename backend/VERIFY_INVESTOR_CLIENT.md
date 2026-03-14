# VerifyInvestor Client Integration

## Overview

The VerifyInvestor client provides integration with the VerifyInvestor third-party verification service for accredited investor verification. This client is part of Task 2.2 of the Production Readiness implementation.

**Requirements**: 2.5 (Complete Accredited Investor Verification)

## Features

- ✅ **Multiple Verification Methods**: Income, Net Worth, Professional Certification, Entity Assets
- ✅ **Retry Logic**: Exponential backoff for transient failures
- ✅ **Error Handling**: Comprehensive error handling with clear error messages
- ✅ **Timeout Configuration**: 30-second timeout for API requests
- ✅ **Logging**: Detailed logging for debugging and audit trails
- ✅ **Environment Configuration**: Load credentials from environment variables

## Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                  AccreditedInvestorService                  │
│                                                             │
│  - verify_with_verify_investor()                           │
│  - check_and_expire_verifications()                        │
│  - send_expiration_warnings()                              │
└──────────────────────┬──────────────────────────────────────┘
                       │
                       │ uses
                       │
                       ▼
┌─────────────────────────────────────────────────────────────┐
│                  VerifyInvestorClient                       │
│                                                             │
│  + initiate_verification(user_data, method)                │
│  + check_verification_status(verification_id)              │
│  + get_verification_details(verification_id)               │
│                                                             │
│  - submit_with_retry() [exponential backoff]               │
│  - is_retryable_error()                                    │
└──────────────────────┬──────────────────────────────────────┘
                       │
                       │ HTTP/HTTPS
                       │
                       ▼
┌─────────────────────────────────────────────────────────────┐
│              VerifyInvestor API (Third-Party)               │
│                                                             │
│  POST   /verifications                                      │
│  GET    /verifications/{id}/status                         │
│  GET    /verifications/{id}                                │
└─────────────────────────────────────────────────────────────┘
```

## Installation

The VerifyInvestor client is included in the `backend/src/clients/` module.

```rust
use backend::clients::verify_investor::{
    VerifyInvestorClient,
    UserVerificationData,
    VerificationMethod,
};
```

## Configuration

### Environment Variables

Set the following environment variables:

```bash
# Required
export VERIFY_INVESTOR_API_KEY="your_api_key_here"

# Optional (defaults to production API)
export VERIFY_INVESTOR_BASE_URL="https://api.verifyinvestor.com/v1"
```

### Creating a Client

```rust
// From environment variables (recommended)
let client = VerifyInvestorClient::from_env()?;

// Or with explicit configuration
let client = VerifyInvestorClient::new(
    "your_api_key".to_string(),
    Some("https://sandbox.verifyinvestor.com/v1".to_string())
);
```

## Usage

### 1. Initiate Verification

```rust
use backend::clients::verify_investor::{
    UserVerificationData,
    VerificationAddress,
    VerificationMethod,
};

// Prepare user data
let user_data = UserVerificationData {
    user_id: "user_123".to_string(),
    first_name: "John".to_string(),
    last_name: "Doe".to_string(),
    email: "john.doe@example.com".to_string(),
    phone: Some("555-0100".to_string()),
    date_of_birth: "1980-01-15".to_string(),
    ssn_last_four: Some("1234".to_string()),
    address: VerificationAddress {
        street: "123 Main St".to_string(),
        city: "New York".to_string(),
        state: "NY".to_string(),
        postal_code: "10001".to_string(),
        country: "US".to_string(),
    },
};

// Initiate income verification
let verification_id = client
    .initiate_verification(user_data, VerificationMethod::Income)
    .await?;

println!("Verification initiated: {}", verification_id);
```

### 2. Check Verification Status

```rust
let status = client
    .check_verification_status(&verification_id)
    .await?;

println!("Status: {}", status.status);
// Status values: "PENDING", "IN_PROGRESS", "COMPLETED", "FAILED"

if let Some(completion) = status.estimated_completion {
    println!("Estimated completion: {}", completion);
}
```

### 3. Get Verification Details

```rust
// Only call this when status is "COMPLETED"
let result = client
    .get_verification_details(&verification_id)
    .await?;

println!("Verification result: {}", result.status);
// Result status: "APPROVED", "REJECTED", "MANUAL_REVIEW"

if result.status == "APPROVED" {
    println!("Verified at: {}", result.verified_at);
    println!("Expires: {}", result.expiration_date);
    
    // Check verification details
    if let Some(income_verified) = result.details.income_verified {
        println!("Income verified: {}", income_verified);
    }
}

if let Some(reason) = result.rejection_reason {
    println!("Rejection reason: {}", reason);
}
```

## Verification Methods

### 1. Income Verification

Verifies annual income meets SEC thresholds:
- Individual: ≥$200,000
- Joint: ≥$300,000

```rust
VerificationMethod::Income
```

### 2. Net Worth Verification

Verifies net worth ≥$1,000,000 (excluding primary residence):

```rust
VerificationMethod::NetWorth
```

### 3. Professional Certification

Verifies professional certifications:
- Series 7 (General Securities Representative)
- Series 65 (Investment Adviser Representative)
- Series 82 (Private Securities Offerings Representative)

```rust
VerificationMethod::ProfessionalCertification
```

### 4. Entity Assets

Verifies entity assets ≥$5,000,000:

```rust
VerificationMethod::EntityAssets
```

## Error Handling

The client implements comprehensive error handling:

### Error Types

```rust
pub enum AppError {
    ValidationError(String),    // Invalid input data (400)
    Unauthorized(String),        // Authentication failed (401, 403)
    NotFound(String),           // Verification not found (404)
    InternalError(String),      // API errors, network failures (5xx)
}
```

### Retry Logic

The client automatically retries on transient failures:

- **Retryable Errors**:
  - Network failures
  - Rate limiting (429)
  - Server errors (5xx)

- **Non-Retryable Errors**:
  - Validation errors (400)
  - Authentication errors (401, 403)
  - Not found errors (404)

- **Retry Configuration**:
  - Max retries: 3
  - Initial delay: 1 second
  - Backoff: Exponential (1s, 2s, 4s)

### Example Error Handling

```rust
match client.initiate_verification(user_data, method).await {
    Ok(verification_id) => {
        println!("Success: {}", verification_id);
    }
    Err(AppError::ValidationError(msg)) => {
        eprintln!("Invalid data: {}", msg);
        // Fix data and retry
    }
    Err(AppError::Unauthorized(msg)) => {
        eprintln!("Auth failed: {}", msg);
        // Check API key configuration
    }
    Err(AppError::InternalError(msg)) => {
        eprintln!("API error: {}", msg);
        // Log and alert operations team
    }
    Err(e) => {
        eprintln!("Unexpected error: {}", e);
    }
}
```

## Integration with AccreditedInvestorService

The VerifyInvestor client is used by the AccreditedInvestorService:

```rust
impl AccreditedInvestorService {
    pub async fn verify_with_verify_investor(
        &self,
        verification_id: Uuid,
    ) -> Result<VerificationResult, AppError> {
        // 1. Get verification record from database
        let verification = self.repository
            .get_verification(verification_id)
            .await?;
        
        // 2. Prepare user data
        let user_data = self.prepare_user_data(&verification).await?;
        
        // 3. Determine verification method
        let method = self.determine_method(&verification);
        
        // 4. Initiate verification with VerifyInvestor
        let third_party_id = self.verify_investor_client
            .initiate_verification(user_data, method)
            .await?;
        
        // 5. Store third-party verification ID
        self.repository
            .update_third_party_id(verification_id, &third_party_id)
            .await?;
        
        // 6. Poll for completion (or use webhooks)
        let result = self.poll_verification_completion(&third_party_id).await?;
        
        // 7. Update verification record
        self.repository
            .update_verification_result(verification_id, &result)
            .await?;
        
        Ok(result)
    }
}
```

## Verification Workflow

```
┌─────────────────────────────────────────────────────────────┐
│                    User Submits Verification                │
└──────────────────────┬──────────────────────────────────────┘
                       │
                       ▼
┌─────────────────────────────────────────────────────────────┐
│         AccreditedInvestorService.create_verification()     │
│         - Validate user data                                │
│         - Create verification record (status: PENDING)      │
└──────────────────────┬──────────────────────────────────────┘
                       │
                       ▼
┌─────────────────────────────────────────────────────────────┐
│    AccreditedInvestorService.verify_with_verify_investor()  │
│    - Prepare user data                                      │
│    - Call VerifyInvestorClient.initiate_verification()     │
│    - Store third_party_verification_id                      │
└──────────────────────┬──────────────────────────────────────┘
                       │
                       ▼
┌─────────────────────────────────────────────────────────────┐
│              VerifyInvestor API Processing                  │
│              Status: PENDING → IN_PROGRESS → COMPLETED      │
│              Duration: 1-24 hours (typically)               │
└──────────────────────┬──────────────────────────────────────┘
                       │
                       ▼
┌─────────────────────────────────────────────────────────────┐
│         Background Job: Poll Verification Status            │
│         - Check status every 30 minutes                     │
│         - Call VerifyInvestorClient.check_status()         │
│         - When COMPLETED, get details                       │
└──────────────────────┬──────────────────────────────────────┘
                       │
                       ▼
┌─────────────────────────────────────────────────────────────┐
│         Update Verification Record                          │
│         - Store verification result                         │
│         - Set expiration date (90 days)                     │
│         - Notify user                                       │
└─────────────────────────────────────────────────────────────┘
```

## Testing

### Unit Tests

Run unit tests:

```bash
cargo test --lib clients::verify_investor
```

### Integration Tests

Integration tests require a valid API key and should be run against a sandbox environment:

```bash
export VERIFY_INVESTOR_API_KEY="sandbox_key"
export VERIFY_INVESTOR_BASE_URL="https://sandbox.verifyinvestor.com/v1"
cargo test --test verify_investor_integration_test
```

### Example Usage

Run the example:

```bash
export VERIFY_INVESTOR_API_KEY="your_api_key"
cargo run --example verify_investor_example
```

## Logging

The client uses the `tracing` crate for structured logging:

```rust
// Info level: Successful operations
info!("Verification initiated: {}", verification_id);

// Warn level: Retryable errors
warn!("Rate limit exceeded, retrying in {:?}", delay);

// Error level: Non-retryable errors
error!("Authentication failed: {}", error);
```

Configure logging in your application:

```rust
tracing_subscriber::fmt::init();
```

## Security Considerations

1. **API Key Storage**: Store API keys in environment variables, never in code
2. **HTTPS Only**: All API requests use HTTPS
3. **Timeout Configuration**: 30-second timeout prevents hanging requests
4. **PII Handling**: User data is transmitted securely and not logged
5. **Audit Trail**: All verification attempts are logged for compliance

## Performance

- **Request Timeout**: 30 seconds
- **Max Retries**: 3 attempts
- **Retry Delay**: 1s, 2s, 4s (exponential backoff)
- **Typical Verification Time**: 1-24 hours
- **Recommended Polling Interval**: 30 minutes

## Compliance

The VerifyInvestor client supports SEC compliance requirements:

- **Requirement 2.1**: Income verification (≥$200K individual, ≥$300K joint)
- **Requirement 2.2**: Net worth verification (≥$1M excluding primary residence)
- **Requirement 2.3**: Professional certification verification (Series 7, 65, 82)
- **Requirement 2.4**: Entity assets verification (≥$5M)
- **Requirement 2.5**: Third-party verification integration
- **Requirement 2.6**: 90-day expiration tracking
- **Requirement 2.9**: Clear rejection reasons
- **Requirement 2.10**: Complete audit trail

## Troubleshooting

### Common Issues

**Issue**: `VERIFY_INVESTOR_API_KEY not set`
- **Solution**: Set the environment variable before running the application

**Issue**: `Authentication failed`
- **Solution**: Verify API key is correct and has proper permissions

**Issue**: `Rate limit exceeded`
- **Solution**: The client automatically retries with exponential backoff. If persistent, contact VerifyInvestor support.

**Issue**: `Verification not found`
- **Solution**: Verify the verification_id is correct and the verification exists

**Issue**: `Verification not yet complete`
- **Solution**: Check status first. Only call `get_verification_details()` when status is "COMPLETED"

## API Reference

### VerifyInvestorClient

#### Methods

##### `new(api_key: String, base_url: Option<String>) -> Self`
Create a new client with explicit configuration.

##### `from_env() -> Result<Self, AppError>`
Create a client from environment variables.

##### `initiate_verification(user_data: UserVerificationData, method: VerificationMethod) -> Result<String, AppError>`
Initiate a new verification request. Returns verification ID.

##### `check_verification_status(verification_id: &str) -> Result<VerificationStatus, AppError>`
Check the current status of a verification.

##### `get_verification_details(verification_id: &str) -> Result<VerificationResult, AppError>`
Get complete verification details (only when status is COMPLETED).

### Data Structures

See `backend/src/clients/verify_investor.rs` for complete type definitions.

## Support

For issues with the VerifyInvestor client:
1. Check logs for detailed error messages
2. Verify environment configuration
3. Review this documentation
4. Contact the development team

For issues with the VerifyInvestor API:
- Contact VerifyInvestor support
- Check API status page
- Review API documentation

## Future Enhancements

Potential improvements for future iterations:

1. **Webhook Support**: Implement webhook handling for async notifications
2. **Caching**: Cache verification results to reduce API calls
3. **Batch Operations**: Support bulk verification requests
4. **Metrics**: Add Prometheus metrics for monitoring
5. **Circuit Breaker**: Implement circuit breaker pattern for API failures
6. **Mock Client**: Add mock client for testing without API access

## References

- [SEC Accredited Investor Definition](https://www.sec.gov/education/capitalraising/building-blocks/accredited-investor)
- [Production Readiness Requirements](../.kiro/specs/production-readiness/requirements.md)
- [Production Readiness Design](../.kiro/specs/production-readiness/design.md)
- [EdgarClient Implementation](./src/clients/edgar.rs)
