use crate::error::AppError;
use crate::models::asset::{Asset, AssetType, VerificationStatus};
use crate::models::verification::{
    CreateVerificationRequest, VerificationProviderResponse, VerificationReport,
    VerificationRequest, VerificationRequestStatus, VerificationType,
};
use crate::repositories::asset::AssetRepository;
use crate::repositories::verification::VerificationRepository;
use uuid::Uuid;

/// Service for managing asset verification workflow
/// 
/// Requirements:
/// - 1.4: Initiate third-party verification process
/// - 13.1: Require third-party verification report
/// - 13.2: Require on-site inspection for physical assets
/// - 13.3: Publish verification report to potential co-owners
#[derive(Clone)]
pub struct VerificationService {
    verification_repo: VerificationRepository,
    asset_repo: AssetRepository,
    provider_name: String,
}

impl VerificationService {
    /// Create a new verification service
    pub fn new(
        verification_repo: VerificationRepository,
        asset_repo: AssetRepository,
        provider_name: String,
    ) -> Self {
        Self {
            verification_repo,
            asset_repo,
            provider_name,
        }
    }

    /// Initiate verification for an asset
    /// 
    /// Requirements 1.4: Platform SHALL initiate third-party verification process
    /// Requirements 13.2: Physical assets require on-site inspection
    pub async fn initiate_verification(
        &self,
        request: CreateVerificationRequest,
    ) -> Result<VerificationRequest, AppError> {
        // Verify asset exists
        let asset = self
            .asset_repo
            .find_by_id(request.asset_id)
            .await?
            .ok_or_else(|| {
                AppError::NotFound(format!("Asset {} not found", request.asset_id))
            })?;

        // Check if asset already has a pending or in-progress verification
        if let Some(existing) = self
            .verification_repo
            .find_latest_by_asset_id(request.asset_id)
            .await?
        {
            if existing.is_in_progress() {
                return Err(AppError::ValidationError(
                    "Asset already has a verification in progress".to_string(),
                ));
            }
        }

        // Determine verification type based on asset type
        let verification_type = self.determine_verification_type(&asset, request.verification_type);

        // Create verification request in database
        let verification = self
            .verification_repo
            .create(request.asset_id, verification_type, &self.provider_name)
            .await?;

        // Update asset status to IN_PROGRESS
        self.asset_repo
            .update(
                request.asset_id,
                None,
                None,
                None,
                Some(VerificationStatus::InProgress),
                None,
                None,
                None,
            )
            .await?;

        tracing::info!(
            "Initiated verification for asset {}: verification_id={}",
            request.asset_id,
            verification.id
        );

        Ok(verification)
    }

    /// Submit verification request to third-party provider
    /// 
    /// This simulates integration with a third-party verification service.
    /// In production, this would make HTTP requests to the provider's API.
    pub async fn submit_to_provider(
        &self,
        verification_id: Uuid,
    ) -> Result<VerificationRequest, AppError> {
        let verification = self
            .verification_repo
            .find_by_id(verification_id)
            .await?
            .ok_or_else(|| {
                AppError::NotFound(format!("Verification {} not found", verification_id))
            })?;

        if !matches!(verification.status, VerificationRequestStatus::Pending) {
            return Err(AppError::ValidationError(
                "Verification request is not in pending status".to_string(),
            ));
        }

        // Simulate provider submission
        let provider_response = self.simulate_provider_submission(&verification).await?;

        // Update verification with provider response
        let updated = self
            .verification_repo
            .update_status(
                verification_id,
                provider_response.status,
                Some(&provider_response.provider_request_id),
                None,
                None,
            )
            .await?;

        tracing::info!(
            "Submitted verification {} to provider: provider_request_id={}",
            verification_id,
            provider_response.provider_request_id
        );

        Ok(updated)
    }

    /// Check verification status with provider
    /// 
    /// This simulates polling the provider's API for status updates.
    /// In production, this would be called by a background job or webhook handler.
    pub async fn check_verification_status(
        &self,
        verification_id: Uuid,
    ) -> Result<VerificationRequest, AppError> {
        let verification = self
            .verification_repo
            .find_by_id(verification_id)
            .await?
            .ok_or_else(|| {
                AppError::NotFound(format!("Verification {} not found", verification_id))
            })?;

        if !verification.is_in_progress() {
            return Ok(verification);
        }

        // Simulate provider status check
        let provider_response = self.simulate_provider_status_check(&verification).await?;

        // Update verification with provider response
        let updated = self
            .verification_repo
            .update_status(
                verification_id,
                provider_response.status.clone(),
                None,
                provider_response.report_url.as_deref(),
                provider_response.rejection_reason.as_deref(),
            )
            .await?;

        // If verification is complete, update asset status
        if matches!(provider_response.status, VerificationRequestStatus::Completed) {
            self.asset_repo
                .update(
                    verification.asset_id,
                    None,
                    None,
                    None,
                    Some(VerificationStatus::Verified),
                    None,
                    None,
                    None,
                )
                .await?;

            tracing::info!(
                "Verification {} completed successfully for asset {}",
                verification_id,
                verification.asset_id
            );
        } else if matches!(provider_response.status, VerificationRequestStatus::Rejected) {
            self.asset_repo
                .update(
                    verification.asset_id,
                    None,
                    None,
                    None,
                    Some(VerificationStatus::Rejected),
                    None,
                    None,
                    None,
                )
                .await?;

            tracing::warn!(
                "Verification {} rejected for asset {}: {}",
                verification_id,
                verification.asset_id,
                provider_response
                    .rejection_reason
                    .unwrap_or_else(|| "No reason provided".to_string())
            );
        }

        Ok(updated)
    }

    /// Get verification report for an asset
    /// 
    /// Requirements 13.3: Platform SHALL publish verification report to potential co-owners
    pub async fn get_verification_report(
        &self,
        asset_id: Uuid,
    ) -> Result<Option<VerificationReport>, AppError> {
        // Get the latest completed verification for the asset
        let verifications = self.verification_repo.find_by_asset_id(asset_id).await?;

        let completed_verification = verifications
            .into_iter()
            .find(|v| v.is_complete() && v.verification_report_url.is_some());

        if let Some(verification) = completed_verification {
            let provider = verification.provider.clone();
            let report = VerificationReport {
                verification_id: verification.id,
                asset_id: verification.asset_id,
                verification_type: verification.request_type,
                provider: verification.provider,
                report_url: verification
                    .verification_report_url
                    .unwrap_or_default(),
                verified_at: verification.completed_at.unwrap_or(verification.updated_at),
                summary: format!(
                    "Asset verified by {} on {}",
                    provider,
                    verification
                        .completed_at
                        .unwrap_or(verification.updated_at)
                        .format("%Y-%m-%d")
                ),
            };

            Ok(Some(report))
        } else {
            Ok(None)
        }
    }

    /// Get all verification requests for an asset
    pub async fn get_asset_verifications(
        &self,
        asset_id: Uuid,
    ) -> Result<Vec<VerificationRequest>, AppError> {
        self.verification_repo.find_by_asset_id(asset_id).await
    }

    /// Cancel a verification request
    pub async fn cancel_verification(
        &self,
        verification_id: Uuid,
    ) -> Result<VerificationRequest, AppError> {
        let verification = self
            .verification_repo
            .find_by_id(verification_id)
            .await?
            .ok_or_else(|| {
                AppError::NotFound(format!("Verification {} not found", verification_id))
            })?;

        if !verification.can_be_cancelled() {
            return Err(AppError::ValidationError(
                "Verification cannot be cancelled in current status".to_string(),
            ));
        }

        let cancelled = self.verification_repo.cancel(verification_id).await?;

        // Update asset status back to PENDING
        self.asset_repo
            .update(
                verification.asset_id,
                None,
                None,
                None,
                Some(VerificationStatus::Pending),
                None,
                None,
                None,
            )
            .await?;

        tracing::info!("Cancelled verification {}", verification_id);

        Ok(cancelled)
    }

    /// Determine verification type based on asset type
    /// 
    /// Requirements 13.2: Physical assets require on-site inspection
    fn determine_verification_type(
        &self,
        asset: &Asset,
        requested_type: VerificationType,
    ) -> VerificationType {
        // Physical assets require at least physical inspection
        match asset.asset_type {
            AssetType::RealEstate | AssetType::Vehicle | AssetType::Machinery | AssetType::Art => {
                match requested_type {
                    VerificationType::DocumentReview => {
                        // Upgrade to full verification for physical assets
                        VerificationType::Full
                    }
                    _ => requested_type,
                }
            }
            AssetType::Digital | AssetType::Business => requested_type,
        }
    }

    /// Simulate submission to third-party provider
    /// 
    /// In production, this would make HTTP requests to the provider's API
    async fn simulate_provider_submission(
        &self,
        _verification: &VerificationRequest,
    ) -> Result<VerificationProviderResponse, AppError> {
        // Simulate provider accepting the request
        let provider_request_id = format!("VER-{}", Uuid::new_v4().to_string()[..8].to_uppercase());

        Ok(VerificationProviderResponse {
            provider_request_id,
            status: VerificationRequestStatus::Submitted,
            report_url: None,
            rejection_reason: None,
        })
    }

    /// Simulate checking status with third-party provider
    /// 
    /// In production, this would make HTTP requests to the provider's API
    /// or be triggered by webhooks from the provider
    async fn simulate_provider_status_check(
        &self,
        verification: &VerificationRequest,
    ) -> Result<VerificationProviderResponse, AppError> {
        // Simulate verification completion
        // In a real implementation, this would query the provider's API
        
        let status = match verification.status {
            VerificationRequestStatus::Submitted => {
                // Simulate moving to in-progress
                VerificationRequestStatus::InProgress
            }
            VerificationRequestStatus::InProgress => {
                // Simulate completion (in production, this would be based on actual provider status)
                VerificationRequestStatus::Completed
            }
            _ => verification.status.clone(),
        };

        let report_url = if matches!(status, VerificationRequestStatus::Completed) {
            Some(format!(
                "https://verification-provider.example.com/reports/{}",
                verification
                    .provider_request_id
                    .as_ref()
                    .unwrap_or(&"unknown".to_string())
            ))
        } else {
            None
        };

        Ok(VerificationProviderResponse {
            provider_request_id: verification
                .provider_request_id
                .clone()
                .unwrap_or_default(),
            status,
            report_url,
            rejection_reason: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::asset::Location;
    use rust_decimal_macros::dec;

    fn create_test_asset(asset_type: AssetType) -> Asset {
        Asset {
            id: Uuid::new_v4(),
            asset_type,
            title: "Test Asset".to_string(),
            description: Some("A test asset".to_string()),
            valuation: dec!(1000000.00),
            location_country: Some("US".to_string()),
            location_state: Some("CA".to_string()),
            location_city: Some("San Francisco".to_string()),
            fraction_count: 100,
            available_fractions: 100,
            ownership_contract_address: None,
            ownership_chain: None,
            spv_entity_id: None,
            verification_status: VerificationStatus::Pending,
            listing_fee_amount: None,
            listing_fee_paid: false,
            listing_fee_paid_at: None,
            published: false,
            published_at: None,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        }
    }

    #[test]
    fn test_determine_verification_type_physical_asset() {
        let pool = sqlx::PgPool::connect_lazy("").unwrap();
        let verification_repo = VerificationRepository::new(pool.clone());
        let asset_repo = AssetRepository::new(pool);
        let service = VerificationService::new(
            verification_repo,
            asset_repo,
            "TestProvider".to_string(),
        );

        // Physical assets should upgrade document review to full verification
        let real_estate = create_test_asset(AssetType::RealEstate);
        assert!(matches!(
            service.determine_verification_type(&real_estate, VerificationType::DocumentReview),
            VerificationType::Full
        ));

        let vehicle = create_test_asset(AssetType::Vehicle);
        assert!(matches!(
            service.determine_verification_type(&vehicle, VerificationType::DocumentReview),
            VerificationType::Full
        ));

        // Physical inspection should remain as-is
        assert!(matches!(
            service.determine_verification_type(&real_estate, VerificationType::PhysicalInspection),
            VerificationType::PhysicalInspection
        ));

        // Full verification should remain as-is
        assert!(matches!(
            service.determine_verification_type(&real_estate, VerificationType::Full),
            VerificationType::Full
        ));
    }

    #[test]
    fn test_determine_verification_type_digital_asset() {
        let pool = sqlx::PgPool::connect_lazy("").unwrap();
        let verification_repo = VerificationRepository::new(pool.clone());
        let asset_repo = AssetRepository::new(pool);
        let service = VerificationService::new(
            verification_repo,
            asset_repo,
            "TestProvider".to_string(),
        );

        // Digital assets can use document review
        let digital = create_test_asset(AssetType::Digital);
        assert!(matches!(
            service.determine_verification_type(&digital, VerificationType::DocumentReview),
            VerificationType::DocumentReview
        ));

        let business = create_test_asset(AssetType::Business);
        assert!(matches!(
            service.determine_verification_type(&business, VerificationType::DocumentReview),
            VerificationType::DocumentReview
        ));
    }
}
