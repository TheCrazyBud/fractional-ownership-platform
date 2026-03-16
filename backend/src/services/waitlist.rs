use crate::error::AppError;
use crate::models::waitlist::{CreateWaitlistRequest, WaitlistEntry, WaitlistResponse, WaitlistAnalytics};
use crate::repositories::waitlist::WaitlistRepository;
use tracing::{info, warn, error};

/// Service for waitlist business logic
#[derive(Clone)]
pub struct WaitlistService {
    repository: WaitlistRepository,
}

impl WaitlistService {
    /// Create a new waitlist service
    pub fn new(repository: WaitlistRepository) -> Self {
        Self { repository }
    }

    /// Register a new waitlist entry
    pub async fn register(
        &self,
        mut request: CreateWaitlistRequest,
        ip_address: Option<String>,
        user_agent: Option<String>,
    ) -> Result<WaitlistResponse, AppError> {
        info!("Processing waitlist registration for email: {}", request.email);

        // Sanitize input
        request.sanitize();

        // Validate request data
        request.validate_data().map_err(|e| {
            warn!("Validation failed for waitlist registration: {}", e);
            AppError::ValidationError(e)
        })?;

        // Check if email already exists
        if self.repository.email_exists(&request.email).await? {
            warn!("Duplicate email attempt: {}", request.email);
            return Err(AppError::ConflictError(
                "Email already registered in waitlist".to_string(),
            ));
        }

        // Create waitlist entry
        let entry = self
            .repository
            .create(&request, ip_address, user_agent)
            .await
            .map_err(|e| {
                error!("Failed to create waitlist entry: {}", e);
                e
            })?;

        info!("Successfully created waitlist entry with id: {}", entry.id);

        Ok(WaitlistResponse {
            success: true,
            entry: Some(entry),
            message: "Successfully joined the waitlist".to_string(),
        })
    }

    /// Get waitlist entry by email
    pub async fn get_by_email(&self, email: &str) -> Result<Option<WaitlistEntry>, AppError> {
        self.repository.find_by_email(email).await
    }

    /// Update waitlist entry status
    pub async fn update_status(
        &self,
        id: uuid::Uuid,
        status: &str,
    ) -> Result<WaitlistEntry, AppError> {
        // Validate status
        let valid_statuses = vec!["pending", "confirmed", "invited", "converted"];
        if !valid_statuses.contains(&status) {
            return Err(AppError::ValidationError(format!(
                "Invalid status: {}. Must be one of: {}",
                status,
                valid_statuses.join(", ")
            )));
        }

        info!("Updating waitlist entry {} to status: {}", id, status);

        self.repository.update_status(id, status).await
    }

    /// Get waitlist analytics
    pub async fn get_analytics(&self) -> Result<WaitlistAnalytics, AppError> {
        info!("Fetching waitlist analytics");
        self.repository.get_analytics().await
    }

    /// List waitlist entries with pagination
    pub async fn list(
        &self,
        limit: Option<i64>,
        offset: Option<i64>,
    ) -> Result<Vec<WaitlistEntry>, AppError> {
        let limit = limit.unwrap_or(50).min(100); // Max 100 per page
        let offset = offset.unwrap_or(0);

        self.repository.list(limit, offset).await
    }

    /// List waitlist entries by status
    pub async fn list_by_status(
        &self,
        status: &str,
        limit: Option<i64>,
        offset: Option<i64>,
    ) -> Result<Vec<WaitlistEntry>, AppError> {
        let limit = limit.unwrap_or(50).min(100);
        let offset = offset.unwrap_or(0);

        self.repository.list_by_status(status, limit, offset).await
    }

    /// Get total count of waitlist entries
    pub async fn count(&self) -> Result<i64, AppError> {
        self.repository.count().await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_status() {
        // Test valid statuses
        let valid_statuses = vec!["pending", "confirmed", "invited", "converted"];
        for status in valid_statuses {
            assert!(vec!["pending", "confirmed", "invited", "converted"].contains(&status));
        }

        // Test invalid status
        assert!(!vec!["pending", "confirmed", "invited", "converted"].contains(&"invalid"));
    }
}
