use crate::error::AppError;
use chrono::{DateTime, Utc};
use reqwest::{Client, StatusCode};
use serde::{Deserialize, Serialize};
use std::time::Duration;
use tracing::{error, info, warn};

/// VerifyInvestor API client for third-party accredited investor verification
/// 
/// Requirements: 2.5
/// 
/// This client integrates with the VerifyInvestor third-party verification service
/// to verify investor accreditation status through income, net worth, professional
/// certification, or entity asset verification.
pub struct VerifyInvestorClient {
    api_key: String,
    base_url: String,
    http_client: Client,
    max_retries: u32,
}

/// User data for verification request
#[derive(Debug, Clone, Serialize)]
pub struct UserVerificationData {
    pub user_id: String,
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub phone: Option<String>,
    pub date_of_birth: String, // YYYY-MM-DD format
    pub ssn_last_four: Option<String>,
    pub address: VerificationAddress,
}

/// Address information for verification
#[derive(Debug, Clone, Serialize)]
pub struct VerificationAddress {
    pub street: String,
    pub city: String,
    pub state: String,
    pub postal_code: String,
    pub country: String,
}

/// Verification method type
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum VerificationMethod {
    /// Verify by annual income ($200K individual, $300K joint)
    Income,
    /// Verify by net worth ($1M excluding primary residence)
    NetWorth,
    /// Verify by professional certification (Series 7, 65, 82)
    ProfessionalCertification,
    /// Verify entity assets ($5M+)
    EntityAssets,
}

/// Verification request to VerifyInvestor API
#[derive(Debug, Clone, Serialize)]
struct VerificationRequest {
    user_data: UserVerificationData,
    verification_method: VerificationMethod,
    callback_url: Option<String>,
}

/// Response from verification initiation
#[derive(Debug, Clone, Deserialize)]
struct VerificationInitiationResponse {
    verification_id: String,
    status: String,
    created_at: String,
    estimated_completion: Option<String>,
}

/// Verification status from VerifyInvestor API
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct VerificationStatus {
    pub verification_id: String,
    pub status: String, // "PENDING", "IN_PROGRESS", "COMPLETED", "FAILED"
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub estimated_completion: Option<DateTime<Utc>>,
}

/// Complete verification result
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct VerificationResult {
    pub verification_id: String,
    pub status: String, // "APPROVED", "REJECTED", "MANUAL_REVIEW"
    pub verification_method: String,
    pub verified_at: DateTime<Utc>,
    pub expiration_date: DateTime<Utc>,
    pub details: VerificationDetails,
    pub rejection_reason: Option<String>,
}

/// Detailed verification information
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct VerificationDetails {
    pub income_verified: Option<bool>,
    pub net_worth_verified: Option<bool>,
    pub certification_verified: Option<bool>,
    pub entity_assets_verified: Option<bool>,
    pub verification_source: String,
    pub confidence_score: Option<f64>,
    pub additional_notes: Option<String>,
}

impl VerifyInvestorClient {
    /// Create a new VerifyInvestor client
    /// 
    /// # Arguments
    /// * `api_key` - VerifyInvestor API key
    /// * `base_url` - Optional base URL (defaults to production API)
    pub fn new(api_key: String, base_url: Option<String>) -> Self {
        let http_client = Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .expect("Failed to create HTTP client");

        Self {
            api_key,
            base_url: base_url.unwrap_or_else(|| {
                "https://api.verifyinvestor.com/v1".to_string()
            }),
            http_client,
            max_retries: 3,
        }
    }

    /// Create VerifyInvestor client from environment variables
    /// 
    /// Expects:
    /// - VERIFY_INVESTOR_API_KEY: API key for authentication
    /// - VERIFY_INVESTOR_BASE_URL: Optional custom base URL
    pub fn from_env() -> Result<Self, AppError> {
        let api_key = std::env::var("VERIFY_INVESTOR_API_KEY").map_err(|_| {
            AppError::InternalError("VERIFY_INVESTOR_API_KEY not set".to_string())
        })?;

        let base_url = std::env::var("VERIFY_INVESTOR_BASE_URL").ok();

        Ok(Self::new(api_key, base_url))
    }

    /// Initiate verification request
    /// 
    /// Requirements: 2.5
    /// 
    /// # Arguments
    /// * `user_data` - User information for verification
    /// * `method` - Verification method to use
    /// 
    /// # Returns
    /// * `Ok(String)` - Verification ID for tracking
    /// * `Err(AppError)` - Verification initiation error
    pub async fn initiate_verification(
        &self,
        user_data: UserVerificationData,
        method: VerificationMethod,
    ) -> Result<String, AppError> {
        info!(
            "Initiating {:?} verification for user: {}",
            method, user_data.user_id
        );

        let request = VerificationRequest {
            user_data,
            verification_method: method,
            callback_url: None, // Could be configured for webhooks
        };

        // Submit with retry logic
        let response = self.submit_verification_with_retry(&request).await?;

        info!(
            "Verification initiated successfully. Verification ID: {}",
            response.verification_id
        );

        Ok(response.verification_id)
    }

    /// Check verification status
    /// 
    /// Requirements: 2.5
    /// 
    /// # Arguments
    /// * `verification_id` - Verification ID from initiate_verification
    /// 
    /// # Returns
    /// * `Ok(VerificationStatus)` - Current verification status
    /// * `Err(AppError)` - Status check error
    pub async fn check_verification_status(
        &self,
        verification_id: &str,
    ) -> Result<VerificationStatus, AppError> {
        info!("Checking verification status for ID: {}", verification_id);

        let url = format!("{}/verifications/{}/status", self.base_url, verification_id);

        let response = self
            .http_client
            .get(&url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .send()
            .await
            .map_err(|e| {
                error!("Failed to check verification status: {}", e);
                AppError::InternalError(format!("VerifyInvestor API request failed: {}", e))
            })?;

        match response.status() {
            StatusCode::OK => {
                let status: VerificationStatus = response.json().await.map_err(|e| {
                    error!("Failed to parse verification status response: {}", e);
                    AppError::InternalError(format!("Invalid VerifyInvestor response: {}", e))
                })?;

                info!("Verification status: {}", status.status);
                Ok(status)
            }
            StatusCode::NOT_FOUND => Err(AppError::NotFound(format!(
                "Verification not found: {}",
                verification_id
            ))),
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => {
                error!("VerifyInvestor authentication failed");
                Err(AppError::Unauthorized(
                    "VerifyInvestor authentication failed. Check API key.".to_string(),
                ))
            }
            status => {
                let error_text = response.text().await.unwrap_or_default();
                error!("VerifyInvestor API error {}: {}", status, error_text);
                Err(AppError::InternalError(format!(
                    "VerifyInvestor API error {}: {}",
                    status, error_text
                )))
            }
        }
    }

    /// Get complete verification details
    /// 
    /// Requirements: 2.5
    /// 
    /// # Arguments
    /// * `verification_id` - Verification ID from initiate_verification
    /// 
    /// # Returns
    /// * `Ok(VerificationResult)` - Complete verification result
    /// * `Err(AppError)` - Error retrieving verification details
    pub async fn get_verification_details(
        &self,
        verification_id: &str,
    ) -> Result<VerificationResult, AppError> {
        info!(
            "Retrieving verification details for ID: {}",
            verification_id
        );

        let url = format!("{}/verifications/{}", self.base_url, verification_id);

        let response = self
            .http_client
            .get(&url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .send()
            .await
            .map_err(|e| {
                error!("Failed to get verification details: {}", e);
                AppError::InternalError(format!("VerifyInvestor API request failed: {}", e))
            })?;

        match response.status() {
            StatusCode::OK => {
                let result: VerificationResult = response.json().await.map_err(|e| {
                    error!("Failed to parse verification result: {}", e);
                    AppError::InternalError(format!("Invalid VerifyInvestor response: {}", e))
                })?;

                info!(
                    "Verification result retrieved: {} - {}",
                    result.verification_id, result.status
                );
                Ok(result)
            }
            StatusCode::NOT_FOUND => Err(AppError::NotFound(format!(
                "Verification not found: {}",
                verification_id
            ))),
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => {
                error!("VerifyInvestor authentication failed");
                Err(AppError::Unauthorized(
                    "VerifyInvestor authentication failed. Check API key.".to_string(),
                ))
            }
            StatusCode::CONFLICT => {
                // Verification not yet complete
                Err(AppError::ValidationError(
                    "Verification not yet complete. Check status first.".to_string(),
                ))
            }
            status => {
                let error_text = response.text().await.unwrap_or_default();
                error!("VerifyInvestor API error {}: {}", status, error_text);
                Err(AppError::InternalError(format!(
                    "VerifyInvestor API error {}: {}",
                    status, error_text
                )))
            }
        }
    }

    /// Submit verification with exponential backoff retry logic
    /// 
    /// Implements retry logic for transient failures:
    /// - Network errors
    /// - Rate limiting (429)
    /// - Server errors (5xx)
    /// 
    /// Does NOT retry for:
    /// - Validation errors (4xx except 429)
    /// - Authentication errors (401, 403)
    async fn submit_verification_with_retry(
        &self,
        request: &VerificationRequest,
    ) -> Result<VerificationInitiationResponse, AppError> {
        let mut attempt = 0;
        let mut delay = Duration::from_secs(1);

        loop {
            attempt += 1;

            match self.submit_verification(request).await {
                Ok(response) => return Ok(response),
                Err(e) if attempt >= self.max_retries => {
                    error!(
                        "Max retries ({}) exceeded for verification initiation",
                        self.max_retries
                    );
                    return Err(e);
                }
                Err(e) if self.is_retryable_error(&e) => {
                    warn!(
                        "Retryable error on attempt {}/{}: {}. Retrying in {:?}",
                        attempt, self.max_retries, e, delay
                    );
                    tokio::time::sleep(delay).await;
                    delay *= 2; // Exponential backoff
                }
                Err(e) => {
                    error!("Non-retryable error: {}", e);
                    return Err(e);
                }
            }
        }
    }

    /// Submit verification to VerifyInvestor API (single attempt)
    async fn submit_verification(
        &self,
        request: &VerificationRequest,
    ) -> Result<VerificationInitiationResponse, AppError> {
        let url = format!("{}/verifications", self.base_url);

        let response = self
            .http_client
            .post(&url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(request)
            .send()
            .await
            .map_err(|e| {
                error!("Failed to submit verification: {}", e);
                AppError::InternalError(format!("VerifyInvestor API request failed: {}", e))
            })?;

        match response.status() {
            StatusCode::OK | StatusCode::CREATED => {
                let verification_response: VerificationInitiationResponse =
                    response.json().await.map_err(|e| {
                        error!("Failed to parse verification response: {}", e);
                        AppError::InternalError(format!(
                            "Invalid VerifyInvestor response: {}",
                            e
                        ))
                    })?;
                Ok(verification_response)
            }
            StatusCode::BAD_REQUEST => {
                let error_text = response.text().await.unwrap_or_default();
                error!("Verification validation error: {}", error_text);
                Err(AppError::ValidationError(format!(
                    "Verification validation failed: {}",
                    error_text
                )))
            }
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => {
                error!("VerifyInvestor authentication failed");
                Err(AppError::Unauthorized(
                    "VerifyInvestor authentication failed. Check API key.".to_string(),
                ))
            }
            StatusCode::TOO_MANY_REQUESTS => {
                warn!("VerifyInvestor rate limit exceeded");
                Err(AppError::InternalError(
                    "VerifyInvestor rate limit exceeded".to_string(),
                ))
            }
            status if status.is_server_error() => {
                let error_text = response.text().await.unwrap_or_default();
                error!("VerifyInvestor server error {}: {}", status, error_text);
                Err(AppError::InternalError(format!(
                    "VerifyInvestor server error: {}",
                    error_text
                )))
            }
            status => {
                let error_text = response.text().await.unwrap_or_default();
                error!(
                    "Unexpected VerifyInvestor response {}: {}",
                    status, error_text
                );
                Err(AppError::InternalError(format!(
                    "Unexpected VerifyInvestor response: {}",
                    error_text
                )))
            }
        }
    }

    /// Check if error is retryable
    fn is_retryable_error(&self, err: &AppError) -> bool {
        match err {
            AppError::InternalError(msg) => {
                // Retry on rate limits, server errors, and network failures
                msg.contains("rate limit")
                    || msg.contains("server error")
                    || msg.contains("request failed")
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_user_data() -> UserVerificationData {
        UserVerificationData {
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
        }
    }

    #[test]
    fn test_verify_investor_client_creation() {
        let client = VerifyInvestorClient::new("test_api_key".to_string(), None);

        assert_eq!(client.api_key, "test_api_key");
        assert_eq!(
            client.base_url,
            "https://api.verifyinvestor.com/v1".to_string()
        );
        assert_eq!(client.max_retries, 3);
    }

    #[test]
    fn test_verify_investor_client_custom_url() {
        let client = VerifyInvestorClient::new(
            "test_api_key".to_string(),
            Some("https://test.api.com".to_string()),
        );

        assert_eq!(client.base_url, "https://test.api.com".to_string());
    }

    #[test]
    fn test_is_retryable_error() {
        let client = VerifyInvestorClient::new("test_api_key".to_string(), None);

        // Retryable errors
        assert!(client.is_retryable_error(&AppError::InternalError(
            "rate limit exceeded".to_string()
        )));
        assert!(client.is_retryable_error(&AppError::InternalError(
            "server error".to_string()
        )));
        assert!(client.is_retryable_error(&AppError::InternalError(
            "request failed".to_string()
        )));

        // Non-retryable errors
        assert!(!client.is_retryable_error(&AppError::ValidationError(
            "invalid data".to_string()
        )));
        assert!(!client.is_retryable_error(&AppError::Unauthorized(
            "auth failed".to_string()
        )));
        assert!(!client.is_retryable_error(&AppError::NotFound("not found".to_string())));
    }

    #[test]
    fn test_user_verification_data_creation() {
        let user_data = create_test_user_data();

        assert_eq!(user_data.user_id, "user_123");
        assert_eq!(user_data.first_name, "John");
        assert_eq!(user_data.last_name, "Doe");
        assert_eq!(user_data.email, "john.doe@example.com");
        assert_eq!(user_data.address.city, "New York");
    }

    // Integration tests would require mocking the VerifyInvestor API
    // These should be added in a separate integration test file
}
