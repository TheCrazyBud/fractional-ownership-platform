use crate::error::AppError;
use crate::models::notification::{Notification, NotificationStatus, NotificationType};
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

/// Repository for notification database operations
#[derive(Clone)]
pub struct NotificationRepository {
    pool: PgPool,
}

impl NotificationRepository {
    /// Create a new notification repository
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Create a new notification
    pub async fn create(
        &self,
        user_id: Uuid,
        notification_type: &NotificationType,
        title: &str,
        message: &str,
        channel: &str,
        metadata: Option<serde_json::Value>,
    ) -> Result<Notification, AppError> {
        let notification = sqlx::query_as::<_, Notification>(
            r#"
            INSERT INTO notifications (
                user_id, notification_type, title, message, channel, 
                status, metadata, created_at
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            RETURNING *
            "#,
        )
        .bind(user_id)
        .bind(notification_type.to_string())
        .bind(title)
        .bind(message)
        .bind(channel)
        .bind(NotificationStatus::Pending.to_string())
        .bind(metadata)
        .bind(Utc::now())
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(notification)
    }

    /// Update notification status to sent
    pub async fn mark_as_sent(
        &self,
        notification_id: Uuid,
        sent_at: DateTime<Utc>,
    ) -> Result<Notification, AppError> {
        let notification = sqlx::query_as::<_, Notification>(
            r#"
            UPDATE notifications
            SET status = $1, sent_at = $2
            WHERE id = $3
            RETURNING *
            "#,
        )
        .bind(NotificationStatus::Sent.to_string())
        .bind(sent_at)
        .bind(notification_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(notification)
    }

    /// Update notification status to delivered
    pub async fn mark_as_delivered(
        &self,
        notification_id: Uuid,
        delivered_at: DateTime<Utc>,
    ) -> Result<Notification, AppError> {
        let notification = sqlx::query_as::<_, Notification>(
            r#"
            UPDATE notifications
            SET status = $1, delivered_at = $2
            WHERE id = $3
            RETURNING *
            "#,
        )
        .bind(NotificationStatus::Delivered.to_string())
        .bind(delivered_at)
        .bind(notification_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(notification)
    }

    /// Update notification status to failed
    pub async fn mark_as_failed(
        &self,
        notification_id: Uuid,
        error_message: &str,
    ) -> Result<Notification, AppError> {
        let notification = sqlx::query_as::<_, Notification>(
            r#"
            UPDATE notifications
            SET status = $1, error_message = $2
            WHERE id = $3
            RETURNING *
            "#,
        )
        .bind(NotificationStatus::Failed.to_string())
        .bind(error_message)
        .bind(notification_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(notification)
    }

    /// Get notification by ID
    pub async fn find_by_id(&self, notification_id: Uuid) -> Result<Option<Notification>, AppError> {
        let notification = sqlx::query_as::<_, Notification>(
            r#"
            SELECT * FROM notifications WHERE id = $1
            "#,
        )
        .bind(notification_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(notification)
    }

    /// Get notifications for a user
    pub async fn get_by_user(
        &self,
        user_id: Uuid,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Notification>, AppError> {
        let notifications = sqlx::query_as::<_, Notification>(
            r#"
            SELECT * FROM notifications
            WHERE user_id = $1
            ORDER BY created_at DESC
            LIMIT $2 OFFSET $3
            "#,
        )
        .bind(user_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(notifications)
    }

    /// Get pending notifications
    pub async fn get_pending(&self, limit: i64) -> Result<Vec<Notification>, AppError> {
        let notifications = sqlx::query_as::<_, Notification>(
            r#"
            SELECT * FROM notifications
            WHERE status = $1
            ORDER BY created_at ASC
            LIMIT $2
            "#,
        )
        .bind(NotificationStatus::Pending.to_string())
        .bind(limit)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(notifications)
    }

    /// Count unread notifications for a user
    pub async fn count_unread(&self, user_id: Uuid) -> Result<i64, AppError> {
        let count: (i64,) = sqlx::query_as(
            r#"
            SELECT COUNT(*) FROM notifications
            WHERE user_id = $1 AND status != $2
            "#,
        )
        .bind(user_id)
        .bind(NotificationStatus::Delivered.to_string())
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(count.0)
    }
}
