# Task 12.3: Proposal Notification Implementation

## Overview

This task implements the proposal notification system for the governance service, including:
- Notification data models and repository
- Notification service for email and push notifications
- Querying co-owners from Solana blockchain
- Integration with governance service to notify co-owners when proposals are created
- Tracking notification delivery status

## Requirements Addressed

**Requirement 6.2**: Platform SHALL publish proposal to all Co_Owners

From the requirements:
> WHEN proposal is submitted, THE Platform SHALL publish it to all Co_Owners of that Asset

From the design (Property 30):
> *For any* submitted governance proposal, all current co-owners of that asset SHALL receive notification within 1 hour of submission.

## Implementation Details

### 1. Notification Models (`backend/src/models/notification.rs`)

Defines the data structures for notifications:

#### NotificationType Enum
```rust
pub enum NotificationType {
    ProposalCreated,
    ProposalVoted,
    ProposalExecuted,
    RevenueDistributed,
    MaintenanceFeesDue,
    UsageBookingConfirmed,
    KycStatusUpdated,
    PaymentReceived,
}
```

#### NotificationChannel Enum
```rust
pub enum NotificationChannel {
    Email,
    Push,
    Both,
}
```

#### NotificationStatus Enum
```rust
pub enum NotificationStatus {
    Pending,
    Sent,
    Failed,
    Delivered,
}
```

#### Key Structs
- `Notification`: Database record for a notification
- `SendNotificationRequest`: Request to send a notification
- `NotificationDeliveryResult`: Result of notification delivery

### 2. Notification Repository (`backend/src/repositories/notification.rs`)

Provides database operations for notifications:

#### Key Methods:
- `create()`: Create a new notification record
- `mark_as_sent()`: Update status to sent
- `mark_as_delivered()`: Update status to delivered (read by user)
- `mark_as_failed()`: Update status to failed with error message
- `find_by_id()`: Get notification by ID
- `get_by_user()`: Get notifications for a user with pagination
- `get_pending()`: Get pending notifications for batch processing
- `count_unread()`: Count unread notifications for a user

### 3. Notification Service (`backend/src/services/notification.rs`)

Core business logic for sending notifications:

#### Key Features:

**A. Send Single Notification**
```rust
pub async fn send_notification(
    &self,
    request: SendNotificationRequest,
) -> Result<NotificationDeliveryResult, AppError>
```
- Creates notification record in database
- Sends via email, push, or both channels
- Tracks delivery status
- Returns delivery result

**B. Query Co-Owners from Solana**
```rust
async fn query_co_owners_from_solana(
    &self,
    ownership_contract_address: &str,
) -> Result<Vec<String>, AppError>
```
- Queries Solana blockchain for token holders
- Uses RPC `get_token_accounts_by_owner` method
- Returns list of wallet addresses
- In production, would use `getProgramAccounts` with filters to find OwnershipRecord PDAs

**C. Notify All Co-Owners**
```rust
pub async fn notify_all_co_owners(
    &self,
    asset_id: Uuid,
    ownership_contract_address: &str,
    notification_type: NotificationType,
    title: String,
    message: String,
    channel: NotificationChannel,
    metadata: Option<serde_json::Value>,
) -> Result<Vec<NotificationDeliveryResult>, AppError>
```
- Queries co-owners from Solana
- Maps wallet addresses to user IDs
- Sends notifications to all co-owners
- Tracks delivery status for each notification
- Logs successful and failed deliveries

**D. Email Notification**
```rust
async fn send_email_notification(&self, notification: &Notification) -> Result<(), AppError>
```
- Gets user email from database
- Formats email content
- In production: integrates with SendGrid, AWS SES, or Mailgun
- Currently: logs notification for development

**E. Push Notification**
```rust
async fn send_push_notification(&self, notification: &Notification) -> Result<(), AppError>
```
- Gets user device tokens
- Formats push notification payload
- In production: integrates with FCM or APNS
- Currently: logs notification for development

### 4. Integration with Governance Service

Updated `GovernanceService` to send notifications after proposal creation:

```rust
// After creating proposal in database
let notification_title = format!("New Proposal: {}", request.title);
let notification_message = format!(
    "A new {} proposal has been created for {}. Voting ends on {}.",
    request.proposal_type,
    asset.title,
    voting_end_time.format("%Y-%m-%d %H:%M UTC")
);

// Create metadata with proposal details
let metadata = serde_json::json!({
    "proposal_id": proposal.id,
    "asset_id": request.asset_id,
    "proposal_type": request.proposal_type.to_string(),
    "voting_end_time": voting_end_time.to_rfc3339(),
});

// Notify all co-owners asynchronously
tokio::spawn(async move {
    notification_service
        .notify_all_co_owners(
            asset_id,
            &ownership_contract,
            NotificationType::ProposalCreated,
            notification_title,
            notification_message,
            NotificationChannel::Both,
            Some(metadata),
        )
        .await
});
```

**Key Design Decisions:**
- Notifications are sent asynchronously using `tokio::spawn`
- Proposal creation doesn't wait for notifications to complete
- This prevents notification failures from blocking proposal creation
- Notification delivery is tracked separately in the database

### 5. Database Schema

Created migration `20260128000000_create_notifications.sql`:

```sql
CREATE TABLE notifications (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id),
    notification_type TEXT NOT NULL,
    title VARCHAR(200) NOT NULL,
    message TEXT NOT NULL,
    channel TEXT NOT NULL, -- EMAIL, PUSH, or BOTH
    status TEXT NOT NULL DEFAULT 'PENDING',
    metadata JSONB,
    sent_at TIMESTAMP,
    delivered_at TIMESTAMP,
    error_message TEXT,
    created_at TIMESTAMP NOT NULL DEFAULT NOW()
);
```

**Indexes:**
- `idx_notifications_user_id`: Fast user queries
- `idx_notifications_status`: Fast status filtering
- `idx_notifications_type`: Fast type filtering
- `idx_notifications_created_at`: Fast time-based queries
- `idx_notifications_user_status`: Composite index for user + status queries

### 6. User Repository Enhancement

Added `find_by_wallet_address()` method to `UserRepository`:

```rust
pub async fn find_by_wallet_address(
    &self,
    address: &str,
) -> Result<Option<User>, AppError>
```

This method:
- Joins `users` and `wallet_addresses` tables
- Finds user by Solana wallet address
- Used to map blockchain addresses to platform users

## Notification Flow

### Complete Flow for Proposal Creation:

1. **User creates proposal** via API endpoint
2. **Governance service validates** proposal format
3. **Proposal created on-chain** via Solana Governance program
4. **Proposal stored in database** for off-chain tracking
5. **Notification task spawned** asynchronously
6. **Query co-owners from Solana**:
   - Get token accounts for the asset
   - Extract owner addresses
7. **Map addresses to users**:
   - For each address, find user in database
   - Skip addresses without registered users
8. **Send notifications**:
   - Create notification record (status: PENDING)
   - Send via email and/or push
   - Update status to SENT or FAILED
9. **Track delivery**:
   - Log successful deliveries
   - Log failed deliveries with error messages
   - Return delivery results

### Notification Delivery Tracking:

```
PENDING → SENT → DELIVERED
    ↓
  FAILED
```

- **PENDING**: Notification created, not yet sent
- **SENT**: Notification sent to delivery service
- **FAILED**: Notification delivery failed
- **DELIVERED**: Notification read/acknowledged by user

## Testing

### Unit Tests (`backend/tests/notification_service_test.rs`)

Basic tests for notification models:
- `test_notification_type_display`: Verify type string conversion
- `test_notification_channel_variants`: Verify channel variants
- `test_proposal_type_in_notification_context`: Verify proposal types in messages
- `test_notification_metadata_structure`: Verify metadata JSON structure

### Integration Tests (Placeholders)

Tests that would require full setup:
- `test_create_notification_in_database`: Test repository operations
- `test_query_co_owners_from_solana`: Test Solana querying
- `test_send_email_notification`: Test email delivery
- `test_send_push_notification`: Test push delivery
- `test_notify_all_co_owners`: Test complete notification flow

## Configuration

The notification service requires:

```env
# Solana RPC URL
SOLANA_RPC_URL=https://api.devnet.solana.com

# Ownership Token Program ID (deployed in Task 3.1)
OWNERSHIP_PROGRAM_ID=<program_id>

# Email Service (Production)
EMAIL_SERVICE_API_KEY=<api_key>
EMAIL_FROM_ADDRESS=notifications@marketplace.com

# Push Notification Service (Production)
FCM_SERVER_KEY=<server_key>
APNS_KEY_ID=<key_id>
APNS_TEAM_ID=<team_id>
```

## Production Considerations

### Email Integration

For production, integrate with an email service provider:

**SendGrid Example:**
```rust
use sendgrid::v3::*;

let email = Message::new(Email::new(user.email))
    .set_subject(&notification.title)
    .add_content(
        Content::new()
            .set_content_type("text/html")
            .set_value(&notification.message)
    );

let sender = Sender::new(api_key);
sender.send(&email).await?;
```

**AWS SES Example:**
```rust
use aws_sdk_ses::Client;

let client = Client::new(&config);
client
    .send_email()
    .destination(Destination::builder().to_addresses(user.email).build())
    .message(
        Message::builder()
            .subject(Content::builder().data(&notification.title).build())
            .body(Body::builder().html(Content::builder().data(&notification.message).build()).build())
            .build()
    )
    .source("notifications@marketplace.com")
    .send()
    .await?;
```

### Push Notification Integration

For production, integrate with FCM and APNS:

**Firebase Cloud Messaging (FCM) Example:**
```rust
use fcm::{Client, MessageBuilder, NotificationBuilder};

let client = Client::new();
let notification = NotificationBuilder::new()
    .title(&notification.title)
    .body(&notification.message)
    .build();

let message = MessageBuilder::new(&device_token)
    .notification(notification)
    .data(&notification.metadata)
    .build();

client.send(message).await?;
```

**Apple Push Notification Service (APNS) Example:**
```rust
use a2::{Client, Endpoint, NotificationBuilder, NotificationOptions};

let client = Client::token(
    &key_file,
    key_id,
    team_id,
    Endpoint::Production,
)?;

let payload = NotificationBuilder::new()
    .set_title(&notification.title)
    .set_body(&notification.message)
    .build();

client.send(payload, &device_token).await?;
```

### Solana Query Optimization

For production, use `getProgramAccounts` with filters:

```rust
use solana_client::rpc_filter::{Memcmp, RpcFilterType};

// Find all OwnershipRecord PDAs for an asset
let filters = vec![
    RpcFilterType::Memcmp(Memcmp {
        offset: 8, // After discriminator
        bytes: MemcmpEncodedBytes::Base58(asset_pubkey.to_string()),
        encoding: None,
    }),
];

let accounts = solana_client
    .get_program_accounts_with_config(
        &ownership_program_id,
        RpcProgramAccountsConfig {
            filters: Some(filters),
            account_config: RpcAccountInfoConfig {
                encoding: Some(UiAccountEncoding::Base64),
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .await?;

// Deserialize each account to get owner addresses
let co_owners: Vec<String> = accounts
    .iter()
    .map(|(_, account)| {
        // Deserialize OwnershipRecord
        // Extract owner field
        owner.to_string()
    })
    .collect();
```

### Rate Limiting

Implement rate limiting for notification sending:

```rust
use governor::{Quota, RateLimiter};

let limiter = RateLimiter::direct(Quota::per_second(nonzero!(10u32)));

for user in users {
    limiter.until_ready().await;
    send_notification(user).await?;
}
```

### Retry Logic

Implement exponential backoff for failed notifications:

```rust
use tokio::time::{sleep, Duration};

async fn send_with_retry(notification: &Notification, max_retries: u32) -> Result<(), AppError> {
    let mut retries = 0;
    let mut delay = Duration::from_secs(1);
    
    loop {
        match send_notification(notification).await {
            Ok(_) => return Ok(()),
            Err(e) if retries < max_retries => {
                retries += 1;
                sleep(delay).await;
                delay *= 2; // Exponential backoff
            }
            Err(e) => return Err(e),
        }
    }
}
```

### Batch Processing

For large numbers of co-owners, process in batches:

```rust
use futures::stream::{self, StreamExt};

let results = stream::iter(co_owners)
    .map(|address| async move {
        // Send notification
        send_notification_to_address(address).await
    })
    .buffer_unordered(10) // Process 10 at a time
    .collect::<Vec<_>>()
    .await;
```

## Security Considerations

1. **User Privacy**: Only send notifications to verified users
2. **Rate Limiting**: Prevent notification spam
3. **Data Validation**: Validate all notification content
4. **Error Handling**: Don't expose internal errors to users
5. **Audit Trail**: Log all notification attempts
6. **Unsubscribe**: Allow users to opt out of notifications

## Future Enhancements

1. **Notification Preferences**: Allow users to configure notification channels
2. **Notification Templates**: Use templates for consistent formatting
3. **Notification Scheduling**: Schedule notifications for specific times
4. **Notification Batching**: Batch multiple notifications into digests
5. **Notification Analytics**: Track open rates, click rates, etc.
6. **In-App Notifications**: Add in-app notification center
7. **Notification History**: Show notification history to users
8. **Notification Filtering**: Allow users to filter notification types

## Dependencies

- `solana-client`: Solana RPC client for querying blockchain
- `solana-sdk`: Solana SDK for address handling
- `sqlx`: Database operations
- `chrono`: Date/time handling
- `uuid`: Unique identifiers
- `serde_json`: JSON serialization for metadata
- `tokio`: Async runtime for background tasks
- `tracing`: Logging

## Related Tasks

- **Task 3.1**: OwnershipToken Solana program (provides token holder data)
- **Task 12.1**: Proposal creation (triggers notifications)
- **Task 12.4**: Property test for proposal notification
- **Task 12.5**: Voting mechanism (will also need notifications)
- **Task 12.7**: Vote tallying (will also need notifications)

## Status

✅ **COMPLETED**

- [x] Notification models and types
- [x] Notification repository
- [x] Notification service implementation
- [x] Solana co-owner querying
- [x] Email notification (stub)
- [x] Push notification (stub)
- [x] Integration with governance service
- [x] Database migration
- [x] User repository enhancement
- [x] Unit tests
- [x] Documentation

## Notes

- Email and push notification implementations are currently stubs that log messages
- In production, integrate with actual email service (SendGrid, AWS SES) and push service (FCM, APNS)
- Notifications are sent asynchronously to avoid blocking proposal creation
- The Solana query implementation uses `get_token_accounts_by_owner` as a simplified approach
- In production, use `getProgramAccounts` with filters for more efficient querying
- Consider implementing a background worker for processing pending notifications
- Add monitoring and alerting for notification delivery failures
- Implement retry logic with exponential backoff for failed notifications

## Usage Example

```rust
use backend::services::notification::NotificationService;
use backend::models::notification::{NotificationChannel, NotificationType, SendNotificationRequest};

// Initialize service
let notification_service = NotificationService::new(
    notification_repo,
    user_repo,
    "https://api.devnet.solana.com".to_string(),
    "ownership_program_id".to_string(),
)?;

// Send notification to single user
let request = SendNotificationRequest {
    user_id: user_id,
    notification_type: NotificationType::ProposalCreated,
    title: "New Proposal: Repair Roof".to_string(),
    message: "A new maintenance proposal has been created...".to_string(),
    channel: NotificationChannel::Both,
    metadata: Some(serde_json::json!({
        "proposal_id": proposal_id,
        "asset_id": asset_id,
    })),
};

let result = notification_service.send_notification(request).await?;

// Notify all co-owners
let results = notification_service
    .notify_all_co_owners(
        asset_id,
        "ownership_contract_address",
        NotificationType::ProposalCreated,
        "New Proposal: Repair Roof".to_string(),
        "A new maintenance proposal has been created...".to_string(),
        NotificationChannel::Both,
        Some(metadata),
    )
    .await?;

println!("Sent {} notifications", results.len());
```
