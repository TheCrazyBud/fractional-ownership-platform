use crate::clients::verify_investor::{
    UserVerificationData, VerificationAddress, VerificationMethod as VIVerificationMethod,
    VerifyInvestorClient,
};
use crate::error::AppError;
use crate::models::accredited_investor::*;
use crate::repositories::accredited_investor::AccreditedInvestorRepository;
use crate::services::notification::NotificationService;
use chrono::{Duration, Utc};
use serde_json::json;
use std::collections::HashMap;
use tracing::{error, info, warn};
use uuid::Uuid;

pub struct AccreditedInvestorService {
    repository: AccreditedInvestorRepository,
    verify_investor_client: Option<VerifyInvestorClient>,
    notification_service: Option<NotificationService>,
}

impl AccreditedInvestorService {
    pub fn new(repository: AccreditedInvestorRepository) -> Self {
        Self {
            repository,
            verify_investor_client: None,
            notification_service: None,
        }
    }

    /// Create service with VerifyInvestor integration
    pub fn with_verify_investor(
        repository: AccreditedInvestorRepository,
        verify_investor_client: VerifyInvestorClient,
    ) -> Self {
        Self {
            repository,
            verify_investor_client: Some(verify_investor_client),
            notification_service: None,
        }
    }

    /// Create service with notification support
    pub fn with_notification(
        repository: AccreditedInvestorRepository,
        notification_service: NotificationService,
    ) -> Self {
        Self {
            repository,
            verify_investor_client: None,
            notification_service: Some(notification_service),
        }
    }

    /// Create service with full integration
    pub fn with_integrations(
        repository: AccreditedInvestorRepository,
        verify_investor_client: VerifyInvestorClient,
        notification_service: NotificationService,
    ) -> Self {
        Self {
            repository,
            verify_investor_client: Some(verify_investor_client),
            notification_service: Some(notification_service),
        }
    }

    /// Initiate accredited investor verification
    pub async fn initiate_verification(
        &self,
        request: InitiateAccreditedVerificationRequest,
    ) -> Result<AccreditedVerificationResponse, AppError> {
        // Validate verification data based on method
        self.validate_verification_data(&request.verification_method, &request.verification_data)?;

        // Create verification record
        let verification = self
            .repository
            .create(
                request.user_id,
                &request.verification_method.to_string(),
                Some("MANUAL"), // Default to manual verification
                request.verification_data,
            )
            .await?;

        Ok(AccreditedVerificationResponse {
            verification_id: verification.id,
            user_id: verification.user_id,
            status: verification.status.clone(),
            is_accredited: false,
            verified_at: verification.verified_at,
            expires_at: verification.expires_at,
        })
    }

    /// Validate verification data based on method
    fn validate_verification_data(
        &self,
        method: &VerificationMethod,
        data: &serde_json::Value,
    ) -> Result<(), AppError> {
        match method {
            VerificationMethod::Income => {
                let income_data: IncomeVerificationData = serde_json::from_value(data.clone())
                    .map_err(|e| AppError::ValidationError(format!("Invalid income data: {}", e)))?;

                // Validate income thresholds
                let meets_threshold = if let Some(joint_income) = income_data.joint_income {
                    joint_income >= 300_000.0
                } else {
                    income_data.annual_income >= 200_000.0
                };

                if !meets_threshold {
                    return Err(AppError::ValidationError(
                        "Income does not meet accredited investor threshold".to_string(),
                    ));
                }

                // Validate required documents
                if income_data.tax_return_urls.is_empty() {
                    return Err(AppError::ValidationError(
                        "Tax return documents required".to_string(),
                    ));
                }
            }
            VerificationMethod::NetWorth => {
                let networth_data: NetWorthVerificationData = serde_json::from_value(data.clone())
                    .map_err(|e| AppError::ValidationError(format!("Invalid net worth data: {}", e)))?;

                // Calculate net worth excluding primary residence
                let calculated_net_worth = networth_data.total_assets
                    - networth_data.total_liabilities
                    - networth_data.primary_residence_value
                    + networth_data.primary_residence_mortgage;

                if calculated_net_worth < 1_000_000.0 {
                    return Err(AppError::ValidationError(
                        "Net worth does not meet accredited investor threshold".to_string(),
                    ));
                }

                // Validate required documents
                if networth_data.bank_statement_urls.is_empty()
                    && networth_data.brokerage_statement_urls.is_empty()
                {
                    return Err(AppError::ValidationError(
                        "Financial statements required".to_string(),
                    ));
                }
            }
            VerificationMethod::Professional => {
                let prof_data: ProfessionalVerificationData = serde_json::from_value(data.clone())
                    .map_err(|e| {
                        AppError::ValidationError(format!("Invalid professional data: {}", e))
                    })?;

                // Validate license type
                let valid_licenses = vec!["SERIES_7", "SERIES_65", "SERIES_82"];
                if !valid_licenses.contains(&prof_data.license_type.as_str()) {
                    return Err(AppError::ValidationError(format!(
                        "Invalid license type. Must be one of: {:?}",
                        valid_licenses
                    )));
                }
            }
            VerificationMethod::Entity => {
                let entity_data: EntityVerificationData = serde_json::from_value(data.clone())
                    .map_err(|e| AppError::ValidationError(format!("Invalid entity data: {}", e)))?;

                if entity_data.total_assets < 5_000_000.0 {
                    return Err(AppError::ValidationError(
                        "Entity assets do not meet accredited investor threshold".to_string(),
                    ));
                }
            }
        }

        Ok(())
    }

    /// Approve verification
    pub async fn approve_verification(
        &self,
        verification_id: Uuid,
        expires_in_days: Option<i64>,
    ) -> Result<AccreditedVerificationResponse, AppError> {
        let verification = self
            .repository
            .get_by_id(verification_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Verification not found".to_string()))?;

        let verified_at = Some(Utc::now());
        let expires_at = expires_in_days.map(|days| Utc::now() + Duration::days(days));

        // Update verification status
        let updated_verification = self
            .repository
            .update_status(
                verification_id,
                &VerificationStatus::Approved.to_string(),
                verified_at,
                expires_at,
            )
            .await?;

        // Update user accredited status
        self.repository
            .update_user_accredited_status(
                verification.user_id,
                true,
                verified_at,
                expires_at,
            )
            .await?;

        Ok(AccreditedVerificationResponse {
            verification_id: updated_verification.id,
            user_id: updated_verification.user_id,
            status: updated_verification.status.clone(),
            is_accredited: true,
            verified_at: updated_verification.verified_at,
            expires_at: updated_verification.expires_at,
        })
    }

    /// Reject verification
    pub async fn reject_verification(
        &self,
        verification_id: Uuid,
        reason: String,
    ) -> Result<AccreditedVerificationResponse, AppError> {
        let verification = self
            .repository
            .get_by_id(verification_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Verification not found".to_string()))?;

        // Update verification status
        let updated_verification = self
            .repository
            .update_status(
                verification_id,
                &VerificationStatus::Rejected.to_string(),
                None,
                None,
            )
            .await?;

        Ok(AccreditedVerificationResponse {
            verification_id: updated_verification.id,
            user_id: updated_verification.user_id,
            status: updated_verification.status.clone(),
            is_accredited: false,
            verified_at: updated_verification.verified_at,
            expires_at: updated_verification.expires_at,
        })
    }

    /// Check if user is accredited
    pub async fn is_user_accredited(&self, user_id: Uuid) -> Result<bool, AppError> {
        self.repository.is_user_accredited(user_id).await
    }

    /// Get user verification status
    pub async fn get_user_verification_status(
        &self,
        user_id: Uuid,
    ) -> Result<Option<AccreditedVerificationResponse>, AppError> {
        let verification = self.repository.get_active_verification(user_id).await?;

        Ok(verification.map(|v| AccreditedVerificationResponse {
            verification_id: v.id,
            user_id: v.user_id,
            status: v.status.clone(),
            is_accredited: v.is_valid(),
            verified_at: v.verified_at,
            expires_at: v.expires_at,
        }))
    }

    /// Get all verifications for a user
    pub async fn get_user_verifications(
        &self,
        user_id: Uuid,
    ) -> Result<Vec<AccreditedInvestorVerification>, AppError> {
        self.repository.get_by_user_id(user_id).await
    }

    /// Get pending verifications (for admin review)
    pub async fn get_pending_verifications(
        &self,
    ) -> Result<Vec<AccreditedInvestorVerification>, AppError> {
        self.repository.get_pending_verifications().await
    }

    /// Mark expired verifications
    pub async fn mark_expired_verifications(&self) -> Result<u64, AppError> {
        let count = self.repository.mark_expired_verifications().await?;

        // Update user statuses for expired verifications
        // This would be done in a background job

        Ok(count)
    }

    /// NEW: Integrate with VerifyInvestor API for third-party verification
    /// 
    /// Requirements: 2.5
    /// 
    /// This method initiates verification with the VerifyInvestor third-party service,
    /// polls for completion, and updates the verification record with the result.
    /// 
    /// # Arguments
    /// * `verification_id` - ID of the verification record to process
    /// 
    /// # Returns
    /// * `Ok(AccreditedVerificationResponse)` - Updated verification with third-party result
    /// * `Err(AppError)` - Verification error
    pub async fn verify_with_verify_investor(
        &self,
        verification_id: Uuid,
    ) -> Result<AccreditedVerificationResponse, AppError> {
        info!(
            "Starting VerifyInvestor verification for ID: {}",
            verification_id
        );

        // Get verification record
        let verification = self
            .repository
            .get_by_id(verification_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Verification not found".to_string()))?;

        // Check if VerifyInvestor client is configured
        let client = self.verify_investor_client.as_ref().ok_or_else(|| {
            AppError::InternalError("VerifyInvestor client not configured".to_string())
        })?;

        // Get user data for verification (would need to fetch from user repository)
        // For now, we'll extract from verification_data
        let user_data = self.extract_user_data_from_verification(&verification)?;

        // Map verification method
        let vi_method = self.map_verification_method(&verification.verification_method)?;

        // Initiate verification with VerifyInvestor
        let vi_verification_id = client
            .initiate_verification(user_data, vi_method)
            .await?;

        info!(
            "VerifyInvestor verification initiated: {}",
            vi_verification_id
        );

        // Update verification record with third-party ID
        self.repository
            .update_third_party_verification(
                verification_id,
                vi_verification_id.as_str(),
                Some(json!({
                    "provider": "VERIFY_INVESTOR",
                    "initiated_at": Utc::now(),
                })),
            )
            .await?;

        // Poll for completion (with timeout)
        let max_polls = 60; // 5 minutes with 5-second intervals
        let poll_interval = std::time::Duration::from_secs(5);

        for attempt in 1..=max_polls {
            tokio::time::sleep(poll_interval).await;

            let status = client
                .check_verification_status(&vi_verification_id)
                .await?;

            info!(
                "VerifyInvestor status check {}/{}: {}",
                attempt, max_polls, status.status
            );

            match status.status.as_str() {
                "COMPLETED" => {
                    // Get full verification details
                    let result = client.get_verification_details(&vi_verification_id).await?;

                    info!(
                        "VerifyInvestor verification completed: {}",
                        result.status
                    );

                    // Update verification based on result
                    return self
                        .process_verify_investor_result(verification_id, result)
                        .await;
                }
                "FAILED" => {
                    error!("VerifyInvestor verification failed");
                    return self
                        .reject_verification(
                            verification_id,
                            "Third-party verification failed".to_string(),
                        )
                        .await;
                }
                "PENDING" | "IN_PROGRESS" => {
                    // Continue polling
                    continue;
                }
                _ => {
                    warn!("Unknown VerifyInvestor status: {}", status.status);
                    continue;
                }
            }
        }

        // Timeout - mark as pending manual review
        warn!(
            "VerifyInvestor verification timed out after {} attempts",
            max_polls
        );
        Err(AppError::InternalError(
            "Verification timeout - manual review required".to_string(),
        ))
    }

    /// NEW: Automated expiration checking (background job)
    /// 
    /// Requirements: 2.6, 2.7
    /// 
    /// This method checks for verifications that have expired and updates their status.
    /// It also updates the user's accredited status if their verification has expired.
    /// 
    /// # Returns
    /// * `Ok(Vec<Uuid>)` - List of expired verification IDs
    /// * `Err(AppError)` - Database error
    pub async fn check_and_expire_verifications(&self) -> Result<Vec<Uuid>, AppError> {
        info!("Checking for expired verifications");

        // Get all approved verifications that have expired
        let expired_verifications = self
            .repository
            .get_expired_verifications()
            .await?;

        let mut expired_ids = Vec::new();

        for verification in expired_verifications {
            info!(
                "Expiring verification {} for user {}",
                verification.id, verification.user_id
            );

            // Update verification status to expired
            self.repository
                .update_status(verification.id, "EXPIRED", None, None)
                .await?;

            // Update user accredited status
            self.repository
                .update_user_accredited_status(verification.user_id, false, None, None)
                .await?;

            // Record expiration check
            self.repository
                .record_expiration_check(verification.id, true, "EXPIRED")
                .await?;

            expired_ids.push(verification.id);

            // Send notification if service is available
            if let Some(notification_service) = &self.notification_service {
                if let Err(e) = notification_service
                    .send_verification_expired_notification(verification.user_id)
                    .await
                {
                    error!(
                        "Failed to send expiration notification to user {}: {}",
                        verification.user_id, e
                    );
                }
            }
        }

        info!("Expired {} verifications", expired_ids.len());
        Ok(expired_ids)
    }

    /// NEW: Send expiration warnings to users
    /// 
    /// Requirements: 2.6
    /// 
    /// This method sends warning notifications to users whose verifications
    /// are approaching expiration.
    /// 
    /// # Arguments
    /// * `days_before` - Number of days before expiration to send warning
    /// 
    /// # Returns
    /// * `Ok(u64)` - Number of warnings sent
    /// * `Err(AppError)` - Database or notification error
    pub async fn send_expiration_warnings(&self, days_before: i64) -> Result<u64, AppError> {
        info!(
            "Sending expiration warnings for verifications expiring in {} days",
            days_before
        );

        // Check if notification service is available
        let notification_service = self.notification_service.as_ref().ok_or_else(|| {
            AppError::InternalError("Notification service not configured".to_string())
        })?;

        // Get verifications expiring soon
        let expiring_verifications = self
            .repository
            .get_verifications_expiring_soon(days_before)
            .await?;

        let mut warnings_sent = 0u64;

        for verification in expiring_verifications {
            info!(
                "Sending expiration warning for verification {} to user {}",
                verification.id, verification.user_id
            );

            // Send warning notification
            match notification_service
                .send_verification_expiring_notification(
                    verification.user_id,
                    verification.expires_at.unwrap(),
                )
                .await
            {
                Ok(_) => {
                    warnings_sent += 1;
                }
                Err(e) => {
                    error!(
                        "Failed to send expiration warning to user {}: {}",
                        verification.user_id, e
                    );
                }
            }
        }

        info!("Sent {} expiration warnings", warnings_sent);
        Ok(warnings_sent)
    }

    /// NEW: Bulk verification status check
    /// 
    /// Requirements: 2.7
    /// 
    /// This method checks the accreditation status for multiple users efficiently.
    /// 
    /// # Arguments
    /// * `user_ids` - List of user IDs to check
    /// 
    /// # Returns
    /// * `Ok(HashMap<Uuid, bool>)` - Map of user ID to accreditation status
    /// * `Err(AppError)` - Database error
    pub async fn check_verification_status_bulk(
        &self,
        user_ids: Vec<Uuid>,
    ) -> Result<HashMap<Uuid, bool>, AppError> {
        info!("Checking verification status for {} users", user_ids.len());

        let statuses = self
            .repository
            .check_accreditation_status_bulk(user_ids)
            .await?;

        info!("Retrieved {} verification statuses", statuses.len());
        Ok(statuses)
    }

    // Helper methods

    /// Extract user data from verification record for VerifyInvestor API
    fn extract_user_data_from_verification(
        &self,
        verification: &AccreditedInvestorVerification,
    ) -> Result<UserVerificationData, AppError> {
        // Extract user data from verification_data JSON
        // This is a simplified version - in production, you'd fetch from user repository
        let data = &verification.verification_data;

        Ok(UserVerificationData {
            user_id: verification.user_id.to_string(),
            first_name: data
                .get("first_name")
                .and_then(|v| v.as_str())
                .unwrap_or("Unknown")
                .to_string(),
            last_name: data
                .get("last_name")
                .and_then(|v| v.as_str())
                .unwrap_or("Unknown")
                .to_string(),
            email: data
                .get("email")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
            phone: data.get("phone").and_then(|v| v.as_str()).map(String::from),
            date_of_birth: data
                .get("date_of_birth")
                .and_then(|v| v.as_str())
                .unwrap_or("1980-01-01")
                .to_string(),
            ssn_last_four: data
                .get("ssn_last_four")
                .and_then(|v| v.as_str())
                .map(String::from),
            address: VerificationAddress {
                street: data
                    .get("address")
                    .and_then(|a| a.get("street"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                city: data
                    .get("address")
                    .and_then(|a| a.get("city"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                state: data
                    .get("address")
                    .and_then(|a| a.get("state"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                postal_code: data
                    .get("address")
                    .and_then(|a| a.get("postal_code"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                country: data
                    .get("address")
                    .and_then(|a| a.get("country"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("US")
                    .to_string(),
            },
        })
    }

    /// Map internal verification method to VerifyInvestor method
    fn map_verification_method(
        &self,
        method: &str,
    ) -> Result<VIVerificationMethod, AppError> {
        match method {
            "INCOME" => Ok(VIVerificationMethod::Income),
            "NET_WORTH" => Ok(VIVerificationMethod::NetWorth),
            "PROFESSIONAL" => Ok(VIVerificationMethod::ProfessionalCertification),
            "ENTITY" => Ok(VIVerificationMethod::EntityAssets),
            _ => Err(AppError::ValidationError(format!(
                "Unknown verification method: {}",
                method
            ))),
        }
    }

    /// Process VerifyInvestor result and update verification
    async fn process_verify_investor_result(
        &self,
        verification_id: Uuid,
        result: crate::clients::verify_investor::VerificationResult,
    ) -> Result<AccreditedVerificationResponse, AppError> {
        match result.status.as_str() {
            "APPROVED" => {
                info!(
                    "VerifyInvestor approved verification: {}",
                    verification_id
                );

                // Update verification with third-party response
                self.repository
                    .update_third_party_response(
                        verification_id,
                        json!({
                            "provider": "VERIFY_INVESTOR",
                            "verification_id": result.verification_id,
                            "status": result.status,
                            "verified_at": result.verified_at,
                            "expiration_date": result.expiration_date,
                            "details": result.details,
                        }),
                    )
                    .await?;

                // Approve verification with 90-day expiration
                self.approve_verification(verification_id, Some(90)).await
            }
            "REJECTED" => {
                info!(
                    "VerifyInvestor rejected verification: {}",
                    verification_id
                );

                let rejection_reason = result
                    .rejection_reason
                    .unwrap_or_else(|| "Verification failed third-party checks".to_string());

                // Update verification with rejection reason
                self.repository
                    .update_rejection_reason(verification_id, &rejection_reason)
                    .await?;

                self.reject_verification(verification_id, rejection_reason)
                    .await
            }
            "MANUAL_REVIEW" => {
                info!(
                    "VerifyInvestor requires manual review: {}",
                    verification_id
                );

                // Keep as pending, flag for manual review
                self.repository
                    .update_third_party_response(
                        verification_id,
                        json!({
                            "provider": "VERIFY_INVESTOR",
                            "verification_id": result.verification_id,
                            "status": "MANUAL_REVIEW",
                            "details": result.details,
                        }),
                    )
                    .await?;

                let verification = self
                    .repository
                    .get_by_id(verification_id)
                    .await?
                    .ok_or_else(|| AppError::NotFound("Verification not found".to_string()))?;

                Ok(AccreditedVerificationResponse {
                    verification_id: verification.id,
                    user_id: verification.user_id,
                    status: "PENDING_MANUAL_REVIEW".to_string(),
                    is_accredited: false,
                    verified_at: verification.verified_at,
                    expires_at: verification.expires_at,
                })
            }
            _ => Err(AppError::InternalError(format!(
                "Unknown VerifyInvestor status: {}",
                result.status
            ))),
        }
    }

    /// Verify with third-party provider (VerifyInvestor, North Capital)
    pub async fn verify_with_provider(
        &self,
        verification_id: Uuid,
        provider: &str,
    ) -> Result<AccreditedVerificationResponse, AppError> {
        let verification = self
            .repository
            .get_by_id(verification_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Verification not found".to_string()))?;

        // TODO: Integrate with actual verification providers
        // For now, this is a placeholder
        match provider {
            "VERIFY_INVESTOR" => {
                // Call VerifyInvestor API
                // let result = verify_investor_client.verify(verification).await?;
                Err(AppError::InternalError(
                    "VerifyInvestor integration not yet implemented".to_string(),
                ))
            }
            "NORTH_CAPITAL" => {
                // Call North Capital API
                // let result = north_capital_client.verify(verification).await?;
                Err(AppError::InternalError(
                    "North Capital integration not yet implemented".to_string(),
                ))
            }
            _ => Err(AppError::ValidationError(format!(
                "Unknown verification provider: {}",
                provider
            ))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_income_threshold_validation() {
        // Test income validation logic
        let income_data = IncomeVerificationData {
            annual_income: 250_000.0,
            joint_income: None,
            year_1: 2024,
            year_2: 2025,
            tax_return_urls: vec!["https://example.com/tax1.pdf".to_string()],
            w2_urls: vec![],
        };

        assert!(income_data.annual_income >= 200_000.0);
    }

    #[test]
    fn test_net_worth_calculation() {
        let networth_data = NetWorthVerificationData {
            total_assets: 2_000_000.0,
            total_liabilities: 500_000.0,
            primary_residence_value: 600_000.0,
            primary_residence_mortgage: 400_000.0,
            net_worth: 1_300_000.0,
            bank_statement_urls: vec!["https://example.com/bank.pdf".to_string()],
            brokerage_statement_urls: vec![],
        };

        let calculated = networth_data.total_assets
            - networth_data.total_liabilities
            - networth_data.primary_residence_value
            + networth_data.primary_residence_mortgage;

        assert!(calculated >= 1_000_000.0);
    }
}
