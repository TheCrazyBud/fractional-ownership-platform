use crate::error::AppError;
use crate::repositories::user::UserRepository;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Service for liveness detection integration
/// Supports multiple providers: Onfido, Jumio, or custom implementation
pub struct LivenessDetectionService {
    user_repo: UserRepository,
    provider: LivenessProvider,
}

impl LivenessDetectionService {
    pub fn new(user_repo: UserRepository, provider: LivenessProvider) -> Self {
        Self {
            user_repo,
            provider,
        }
    }

    /// Initiate a liveness check session
    pub async fn initiate_liveness_check(
        &self,
        user_id: Uuid,
    ) -> Result<LivenessSession, AppError> {
        // Get user information
        let user = self.user_repo.find_by_id(user_id).await?
            .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

        // Create session based on provider
        let session = match &self.provider {
            LivenessProvider::Onfido { api_key, region } => {
                self.create_onfido_session(user_id, &user.email, api_key, region).await?
            }
            LivenessProvider::Jumio { api_token, api_secret } => {
                self.create_jumio_session(user_id, &user.email, api_token, api_secret).await?
            }
            LivenessProvider::Mock => {
                // Mock provider for testing
                LivenessSession {
                    session_id: Uuid::new_v4().to_string(),
                    user_id,
                    provider: "mock".to_string(),
                    status: LivenessStatus::Pending,
                    verification_url: Some("https://mock-liveness.example.com".to_string()),
                    created_at: Utc::now(),
                    expires_at: Utc::now() + chrono::Duration::hours(1),
                }
            }
        };

        Ok(session)
    }

    /// Create Onfido liveness session
    async fn create_onfido_session(
        &self,
        user_id: Uuid,
        email: &str,
        api_key: &str,
        region: &str,
    ) -> Result<LivenessSession, AppError> {
        // TODO: Implement actual Onfido API integration
        // This is a placeholder for the actual implementation
        
        // Example Onfido API call structure:
        // POST https://api.{region}.onfido.com/v3/applicants
        // POST https://api.{region}.onfido.com/v3/checks
        
        Ok(LivenessSession {
            session_id: Uuid::new_v4().to_string(),
            user_id,
            provider: "onfido".to_string(),
            status: LivenessStatus::Pending,
            verification_url: Some(format!("https://api.{}.onfido.com/verify", region)),
            created_at: Utc::now(),
            expires_at: Utc::now() + chrono::Duration::hours(1),
        })
    }

    /// Create Jumio liveness session
    async fn create_jumio_session(
        &self,
        user_id: Uuid,
        email: &str,
        api_token: &str,
        api_secret: &str,
    ) -> Result<LivenessSession, AppError> {
        // TODO: Implement actual Jumio API integration
        // This is a placeholder for the actual implementation
        
        // Example Jumio API call structure:
        // POST https://netverify.com/api/v4/initiate
        
        Ok(LivenessSession {
            session_id: Uuid::new_v4().to_string(),
            user_id,
            provider: "jumio".to_string(),
            status: LivenessStatus::Pending,
            verification_url: Some("https://netverify.com/verify".to_string()),
            created_at: Utc::now(),
            expires_at: Utc::now() + chrono::Duration::hours(1),
        })
    }

    /// Process liveness check result (webhook callback)
    pub async fn process_liveness_result(
        &self,
        session_id: &str,
        result: LivenessResult,
    ) -> Result<(), AppError> {
        // Verify result authenticity based on provider
        match &self.provider {
            LivenessProvider::Onfido { .. } => {
                self.verify_onfido_result(session_id, &result).await?;
            }
            LivenessProvider::Jumio { .. } => {
                self.verify_jumio_result(session_id, &result).await?;
            }
            LivenessProvider::Mock => {
                // Mock verification always passes
            }
        }

        // Update user's liveness verification status
        if result.is_live && result.confidence_score >= 0.85 {
            // Mark user as liveness verified
            // TODO: Add method to UserRepository to update liveness status
            // self.user_repo.update_liveness_verified(result.user_id, true).await?;
        }

        Ok(())
    }

    /// Verify Onfido webhook result
    async fn verify_onfido_result(
        &self,
        session_id: &str,
        result: &LivenessResult,
    ) -> Result<(), AppError> {
        // TODO: Implement Onfido webhook signature verification
        // Verify HMAC signature from Onfido webhook
        Ok(())
    }

    /// Verify Jumio webhook result
    async fn verify_jumio_result(
        &self,
        session_id: &str,
        result: &LivenessResult,
    ) -> Result<(), AppError> {
        // TODO: Implement Jumio webhook signature verification
        Ok(())
    }

    /// Get liveness check status
    pub async fn get_liveness_status(
        &self,
        user_id: Uuid,
    ) -> Result<LivenessCheckStatus, AppError> {
        let user = self.user_repo.find_by_id(user_id).await?
            .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

        // TODO: Get actual liveness status from user record
        // For now, return mock status
        Ok(LivenessCheckStatus {
            user_id,
            is_verified: false, // user.liveness_verified
            verified_at: None, // user.liveness_verified_at
            requires_reverification: false,
        })
    }

    /// Check if user requires liveness reverification
    pub async fn requires_reverification(
        &self,
        user_id: Uuid,
    ) -> Result<bool, AppError> {
        let user = self.user_repo.find_by_id(user_id).await?
            .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

        // TODO: Check if liveness verification is expired (e.g., > 1 year old)
        // For now, return false
        Ok(false)
    }
}

/// Liveness detection provider configuration
#[derive(Debug, Clone)]
pub enum LivenessProvider {
    Onfido {
        api_key: String,
        region: String, // us, eu, ca
    },
    Jumio {
        api_token: String,
        api_secret: String,
    },
    Mock, // For testing
}

/// Liveness check session
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LivenessSession {
    pub session_id: String,
    pub user_id: Uuid,
    pub provider: String,
    pub status: LivenessStatus,
    pub verification_url: Option<String>,
    pub created_at: chrono::DateTime<Utc>,
    pub expires_at: chrono::DateTime<Utc>,
}

/// Liveness check status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum LivenessStatus {
    Pending,
    InProgress,
    Completed,
    Failed,
    Expired,
}

/// Liveness check result from provider
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LivenessResult {
    pub user_id: Uuid,
    pub session_id: String,
    pub is_live: bool,
    pub confidence_score: f64, // 0.0 - 1.0
    pub face_match_score: Option<f64>,
    pub fraud_indicators: Vec<String>,
    pub provider_data: serde_json::Value,
}

/// User's liveness check status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LivenessCheckStatus {
    pub user_id: Uuid,
    pub is_verified: bool,
    pub verified_at: Option<chrono::DateTime<Utc>>,
    pub requires_reverification: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_liveness_status_serialization() {
        let status = LivenessStatus::Pending;
        let json = serde_json::to_string(&status).unwrap();
        assert_eq!(json, "\"PENDING\"");
    }

    #[test]
    fn test_liveness_result_confidence() {
        let result = LivenessResult {
            user_id: Uuid::new_v4(),
            session_id: "test-session".to_string(),
            is_live: true,
            confidence_score: 0.95,
            face_match_score: Some(0.92),
            fraud_indicators: vec![],
            provider_data: serde_json::json!({}),
        };

        assert!(result.confidence_score >= 0.85);
        assert!(result.is_live);
    }
}
