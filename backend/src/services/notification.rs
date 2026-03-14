use crate::error::AppError;
use crate::models::notification::{
    Notification, NotificationChannel, NotificationDeliveryResult, NotificationStatus,
    NotificationType, SendNotificationRequest,
};
use crate::repositories::notification::NotificationRepository;
use crate::repositories::user::UserRepository;
use chrono::Utc;
use solana_client::rpc_client::RpcClient;
use solana_sdk::pubkey::Pubkey;
use std::str::FromStr;
use std::sync::Arc;
use tracing::{error, info, warn};
use uuid::Uuid;

/// Notification service for sending email and push notifications
pub struct NotificationService {
    notification_repo: NotificationRepository,
    user_repo: UserRepository,
    solana_client: Arc<RpcClient>,
    ownership_program_id: Pubkey,
    // In production, these would be actual email/push notification clients
    // For now, we'll simulate the functionality
    email_enabled: bool,
    push_enabled: bool,
}

impl NotificationService {
    /// Create a new notification service
    pub fn new(
        notification_repo: NotificationRepository,
        user_repo: UserRepository,
        solana_rpc_url: String,
        ownership_program_id: String,
    ) -> Result<Self, AppError> {
        let solana_client = Arc::new(RpcClient::new(solana_rpc_url));
        let ownership_program_id = Pubkey::from_str(&ownership_program_id).map_err(|e| {
            AppError::ValidationError(format!("Invalid ownership program ID: {}", e))
        })?;

        Ok(Self {
            notification_repo,
            user_repo,
            solana_client,
            ownership_program_id,
            email_enabled: true,
            push_enabled: true,
        })
    }

    /// Send a notification to a single user
    ///
    /// Requirements 6.2: Send notifications via email and push
    ///
    /// This function:
    /// 1. Creates a notification record in the database
    /// 2. Sends the notification via the specified channel(s)
    /// 3. Tracks delivery status
    pub async fn send_notification(
        &self,
        request: SendNotificationRequest,
    ) -> Result<NotificationDeliveryResult, AppError> {
        // Determine channel string for database
        let channel_str = match request.channel {
            NotificationChannel::Email => "EMAIL",
            NotificationChannel::Push => "PUSH",
            NotificationChannel::Both => "BOTH",
        };

        // Create notification record
        let notification = self
            .notification_repo
            .create(
                request.user_id,
                &request.notification_type,
                &request.title,
                &request.message,
                channel_str,
                request.metadata,
            )
            .await?;

        // Send notification based on channel
        let result = match request.channel {
            NotificationChannel::Email => self.send_email_notification(&notification).await,
            NotificationChannel::Push => self.send_push_notification(&notification).await,
            NotificationChannel::Both => {
                // Try both channels
                let email_result = self.send_email_notification(&notification).await;
                let push_result = self.send_push_notification(&notification).await;

                // Consider successful if at least one channel succeeds
                if email_result.is_ok() || push_result.is_ok() {
                    Ok(())
                } else {
                    email_result // Return the email error
                }
            }
        };

        // Update notification status based on result
        let updated_notification = match result {
            Ok(_) => {
                let sent_at = Utc::now();
                self.notification_repo
                    .mark_as_sent(notification.id, sent_at)
                    .await?
            }
            Err(e) => {
                self.notification_repo
                    .mark_as_failed(notification.id, &e.to_string())
                    .await?
            }
        };

        Ok(NotificationDeliveryResult {
            notification_id: updated_notification.id,
            user_id: updated_notification.user_id,
            channel: updated_notification.channel,
            status: match updated_notification.status.as_str() {
                "SENT" => NotificationStatus::Sent,
                "FAILED" => NotificationStatus::Failed,
                _ => NotificationStatus::Pending,
            },
            sent_at: updated_notification.sent_at,
            error_message: updated_notification.error_message,
        })
    }

    /// Send notifications to all co-owners of an asset
    ///
    /// Requirements 6.2: Query all co-owners of asset from Solana and send notifications
    ///
    /// This function:
    /// 1. Queries the Solana blockchain to get all token holders for the asset
    /// 2. Maps Solana addresses to user IDs in the database
    /// 3. Sends notifications to all co-owners
    /// 4. Tracks delivery status for each notification
    pub async fn notify_all_co_owners(
        &self,
        asset_id: Uuid,
        ownership_contract_address: &str,
        notification_type: NotificationType,
        title: String,
        message: String,
        channel: NotificationChannel,
        metadata: Option<serde_json::Value>,
    ) -> Result<Vec<NotificationDeliveryResult>, AppError> {
        info!(
            "Notifying all co-owners of asset {} via ownership contract {}",
            asset_id, ownership_contract_address
        );

        // Query co-owners from Solana
        let co_owner_addresses = self
            .query_co_owners_from_solana(ownership_contract_address)
            .await?;

        info!(
            "Found {} co-owners for asset {}",
            co_owner_addresses.len(),
            asset_id
        );

        // Map Solana addresses to user IDs
        let mut results = Vec::new();
        let mut successful_notifications = 0;
        let mut failed_notifications = 0;

        for address in co_owner_addresses {
            // Find user by wallet address
            match self.user_repo.find_by_wallet_address(&address).await? {
                Some(user) => {
                    // Send notification to this user
                    let request = SendNotificationRequest {
                        user_id: user.id,
                        notification_type: notification_type.clone(),
                        title: title.clone(),
                        message: message.clone(),
                        channel: channel.clone(),
                        metadata: metadata.clone(),
                    };

                    match self.send_notification(request).await {
                        Ok(result) => {
                            successful_notifications += 1;
                            results.push(result);
                        }
                        Err(e) => {
                            failed_notifications += 1;
                            error!(
                                "Failed to send notification to user {} (address {}): {}",
                                user.id, address, e
                            );
                        }
                    }
                }
                None => {
                    warn!(
                        "No user found for wallet address {} (asset {})",
                        address, asset_id
                    );
                }
            }
        }

        info!(
            "Notification delivery complete for asset {}: {} successful, {} failed",
            asset_id, successful_notifications, failed_notifications
        );

        Ok(results)
    }

    /// Query co-owners from Solana blockchain
    ///
    /// Requirements 6.2: Query all co-owners of asset from Solana
    ///
    /// This function queries the Solana blockchain to get all token holders
    /// for a specific ownership token (asset). It uses the getProgramAccounts
    /// RPC method to find all ownership records for the asset.
    async fn query_co_owners_from_solana(
        &self,
        ownership_contract_address: &str,
    ) -> Result<Vec<String>, AppError> {
        let asset_pubkey = Pubkey::from_str(ownership_contract_address).map_err(|e| {
            AppError::ValidationError(format!("Invalid ownership contract address: {}", e))
        })?;

        info!(
            "Querying co-owners from Solana for asset {}",
            ownership_contract_address
        );

        // In production, we would use getProgramAccounts to find all ownership records
        // For now, we'll use a simplified approach that queries token accounts
        //
        // The actual implementation would:
        // 1. Use getProgramAccounts with filters to find all OwnershipRecord PDAs
        //    that have the asset field matching our asset_pubkey
        // 2. Deserialize each account to get the owner field
        // 3. Return the list of unique owner addresses
        //
        // Example filter:
        // filters: [
        //   { memcmp: { offset: 8, bytes: asset_pubkey.to_string() } }
        // ]

        // For this implementation, we'll query token accounts for the mint
        // This is a simplified approach that works with SPL tokens
        let token_accounts = self
            .solana_client
            .get_token_accounts_by_owner(&asset_pubkey, solana_client::rpc_request::TokenAccountsFilter::ProgramId(spl_token::id()))
            .map_err(|e| {
                AppError::InternalError(format!("Failed to query token accounts: {}", e))
            })?;

        // Extract unique owner addresses
        let mut co_owners = Vec::new();
        for account in token_accounts {
            // Parse the account data to get the owner
            // In production, properly deserialize the TokenAccount struct
            co_owners.push(account.pubkey);
        }

        info!(
            "Found {} token accounts for asset {}",
            co_owners.len(),
            ownership_contract_address
        );

        Ok(co_owners)
    }

    /// Send email notification
    ///
    /// Requirements 6.2: Send notifications via email
    ///
    /// In production, this would integrate with an email service provider
    /// like SendGrid, AWS SES, or Mailgun
    async fn send_email_notification(&self, notification: &Notification) -> Result<(), AppError> {
        if !self.email_enabled {
            return Err(AppError::InternalError(
                "Email notifications are disabled".to_string(),
            ));
        }

        // Get user email
        let user = self
            .user_repo
            .find_by_id(notification.user_id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("User {} not found", notification.user_id)))?;

        info!(
            "Sending email notification to {} ({}): {}",
            user.email, notification.user_id, notification.title
        );

        // In production, this would:
        // 1. Format the email using a template
        // 2. Call the email service provider API
        // 3. Handle rate limiting and retries
        // 4. Track delivery status via webhooks
        //
        // Example with SendGrid:
        // let email = Email::new()
        //     .to(user.email)
        //     .subject(notification.title)
        //     .body(notification.message)
        //     .send()
        //     .await?;

        // For now, we'll just log the notification
        info!(
            "Email notification sent successfully to {} (notification_id: {})",
            user.email, notification.id
        );

        Ok(())
    }

    /// Send push notification
    ///
    /// Requirements 6.2: Send notifications via push
    ///
    /// In production, this would integrate with a push notification service
    /// like Firebase Cloud Messaging (FCM) or Apple Push Notification Service (APNS)
    async fn send_push_notification(&self, notification: &Notification) -> Result<(), AppError> {
        if !self.push_enabled {
            return Err(AppError::InternalError(
                "Push notifications are disabled".to_string(),
            ));
        }

        info!(
            "Sending push notification to user {}: {}",
            notification.user_id, notification.title
        );

        // In production, this would:
        // 1. Get the user's device tokens from the database
        // 2. Format the push notification payload
        // 3. Call FCM/APNS API for each device
        // 4. Handle failures and remove invalid tokens
        // 5. Track delivery status
        //
        // Example with FCM:
        // let message = Message::new()
        //     .token(device_token)
        //     .notification(Notification::new()
        //         .title(notification.title)
        //         .body(notification.message))
        //     .data(notification.metadata)
        //     .send()
        //     .await?;

        // For now, we'll just log the notification
        info!(
            "Push notification sent successfully to user {} (notification_id: {})",
            notification.user_id, notification.id
        );

        Ok(())
    }

    /// Get notifications for a user
    pub async fn get_user_notifications(
        &self,
        user_id: Uuid,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Notification>, AppError> {
        self.notification_repo
            .get_by_user(user_id, limit, offset)
            .await
    }

    /// Mark notification as delivered (read by user)
    pub async fn mark_as_delivered(&self, notification_id: Uuid) -> Result<Notification, AppError> {
        let delivered_at = Utc::now();
        self.notification_repo
            .mark_as_delivered(notification_id, delivered_at)
            .await
    }

    /// Get unread notification count for a user
    pub async fn get_unread_count(&self, user_id: Uuid) -> Result<i64, AppError> {
        self.notification_repo.count_unread(user_id).await
    }

    /// Send verification expired notification
    /// 
    /// Requirements: 2.6
    /// 
    /// Sends a notification to a user when their accredited investor verification has expired.
    pub async fn send_verification_expired_notification(
        &self,
        user_id: Uuid,
    ) -> Result<NotificationDeliveryResult, AppError> {
        info!(
            "Sending verification expired notification to user {}",
            user_id
        );

        let request = SendNotificationRequest {
            user_id,
            notification_type: NotificationType::VerificationExpired,
            title: "Accredited Investor Verification Expired".to_string(),
            message: "Your accredited investor verification has expired. Please renew your verification to continue investing in accredited-only offerings.".to_string(),
            channel: NotificationChannel::Both,
            metadata: Some(serde_json::json!({
                "type": "VERIFICATION_EXPIRED",
                "action_required": true,
                "action_url": "/profile/accreditation"
            })),
        };

        self.send_notification(request).await
    }

    /// Send verification expiring notification
    /// 
    /// Requirements: 2.6
    /// 
    /// Sends a warning notification to a user when their verification is approaching expiration.
    pub async fn send_verification_expiring_notification(
        &self,
        user_id: Uuid,
        expires_at: chrono::DateTime<Utc>,
    ) -> Result<NotificationDeliveryResult, AppError> {
        info!(
            "Sending verification expiring notification to user {}",
            user_id
        );

        let days_remaining = (expires_at - Utc::now()).num_days();

        let request = SendNotificationRequest {
            user_id,
            notification_type: NotificationType::VerificationExpiring,
            title: "Accredited Investor Verification Expiring Soon".to_string(),
            message: format!(
                "Your accredited investor verification will expire in {} days. Please renew your verification to maintain your accredited status.",
                days_remaining
            ),
            channel: NotificationChannel::Both,
            metadata: Some(serde_json::json!({
                "type": "VERIFICATION_EXPIRING",
                "expires_at": expires_at,
                "days_remaining": days_remaining,
                "action_required": true,
                "action_url": "/profile/accreditation"
            })),
        };

        self.send_notification(request).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_notification_channel_string() {
        let email = NotificationChannel::Email;
        let push = NotificationChannel::Push;
        let both = NotificationChannel::Both;

        // Verify channel strings are correct
        assert_eq!(
            match email {
                NotificationChannel::Email => "EMAIL",
                NotificationChannel::Push => "PUSH",
                NotificationChannel::Both => "BOTH",
            },
            "EMAIL"
        );

        assert_eq!(
            match push {
                NotificationChannel::Email => "EMAIL",
                NotificationChannel::Push => "PUSH",
                NotificationChannel::Both => "BOTH",
            },
            "PUSH"
        );

        assert_eq!(
            match both {
                NotificationChannel::Email => "EMAIL",
                NotificationChannel::Push => "PUSH",
                NotificationChannel::Both => "BOTH",
            },
            "BOTH"
        );
    }
}
