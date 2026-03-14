use crate::error::AppError;
use crate::models::spv::{CreateSpvRequest, Spv, SpvProviderResponse, SpvStatus, UpdateSpvRequest};
use crate::repositories::asset::AssetRepository;
use crate::repositories::spv::SpvRepository;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Mock legal service provider client
/// In production, this would integrate with actual legal service providers
/// like Stripe Atlas, Clerky, or other entity formation services
#[derive(Clone)]
pub struct LegalServiceProvider {
    api_key: String,
    base_url: String,
}

impl LegalServiceProvider {
    /// Create a new legal service provider client
    pub fn new(api_key: String, base_url: String) -> Self {
        Self { api_key, base_url }
    }

    /// Submit SPV formation request to legal service provider
    /// 
    /// In production, this would make an HTTP request to the provider's API
    /// For now, this is a mock implementation that simulates the provider response
    pub async fn submit_formation_request(
        &self,
        entity_name: &str,
        entity_type: &str,
        jurisdiction: &str,
        legal_address: Option<&str>,
    ) -> Result<SpvProviderResponse, AppError> {
        tracing::info!(
            "Submitting SPV formation request to legal provider: {} ({} in {})",
            entity_name,
            entity_type,
            jurisdiction
        );

        // Mock implementation - in production, this would call the actual API
        // Example:
        // let response = reqwest::Client::new()
        //     .post(&format!("{}/formations", self.base_url))
        //     .header("Authorization", format!("Bearer {}", self.api_key))
        //     .json(&FormationRequest {
        //         entity_name,
        //         entity_type,
        //         jurisdiction,
        //         legal_address,
        //     })
        //     .send()
        //     .await?;

        // Simulate successful provider response
        let provider_id = format!("provider-{}", Uuid::new_v4());
        let provider_reference = format!("ref-{}", Uuid::new_v4());

        Ok(SpvProviderResponse {
            provider_id,
            provider_reference,
            status: "IN_FORMATION".to_string(),
            estimated_completion_date: Some(Utc::now() + chrono::Duration::days(30)),
            registration_number: None,
        })
    }

    /// Check status of SPV formation with legal service provider
    pub async fn check_formation_status(
        &self,
        provider_reference: &str,
    ) -> Result<SpvProviderResponse, AppError> {
        tracing::info!(
            "Checking SPV formation status with provider: {}",
            provider_reference
        );

        // Mock implementation - in production, this would call the actual API
        // Example:
        // let response = reqwest::Client::new()
        //     .get(&format!("{}/formations/{}", self.base_url, provider_reference))
        //     .header("Authorization", format!("Bearer {}", self.api_key))
        //     .send()
        //     .await?;

        // Simulate provider response
        Ok(SpvProviderResponse {
            provider_id: "provider-123".to_string(),
            provider_reference: provider_reference.to_string(),
            status: "IN_FORMATION".to_string(),
            estimated_completion_date: Some(Utc::now() + chrono::Duration::days(15)),
            registration_number: None,
        })
    }
}

/// SPV service for managing Special Purpose Vehicle entities
#[derive(Clone)]
pub struct SpvService {
    spv_repo: SpvRepository,
    asset_repo: AssetRepository,
    legal_provider: Option<LegalServiceProvider>,
}

impl SpvService {
    /// Create a new SPV service
    pub fn new(spv_repo: SpvRepository, asset_repo: AssetRepository) -> Self {
        Self {
            spv_repo,
            asset_repo,
            legal_provider: None,
        }
    }

    /// Create a new SPV service with legal provider integration
    pub fn with_legal_provider(
        spv_repo: SpvRepository,
        asset_repo: AssetRepository,
        legal_provider: LegalServiceProvider,
    ) -> Self {
        Self {
            spv_repo,
            asset_repo,
            legal_provider: Some(legal_provider),
        }
    }

    /// Create SPV entity for an asset
    /// 
    /// Requirements 1.5: Platform SHALL create an SPV legal structure mapped to the Asset
    /// 
    /// Process:
    /// 1. Validate asset exists
    /// 2. Check if SPV already exists for asset
    /// 3. Create SPV entity in database
    /// 4. Submit formation request to legal service provider
    /// 5. Update SPV with provider details
    /// 6. Link SPV to asset
    pub async fn create_spv(&self, request: CreateSpvRequest) -> Result<Spv, AppError> {
        // Validate asset exists
        let asset = self
            .asset_repo
            .find_by_id(request.asset_id)
            .await?
            .ok_or_else(|| {
                AppError::NotFound(format!("Asset {} not found", request.asset_id))
            })?;

        // Check if SPV already exists for this asset
        if let Some(existing_spv) = self.spv_repo.find_by_asset_id(request.asset_id).await? {
            if !existing_spv.is_dissolved() {
                return Err(AppError::ValidationError(format!(
                    "SPV already exists for asset {} (SPV ID: {})",
                    request.asset_id, existing_spv.id
                )));
            }
        }

        // Validate entity name is not empty
        if request.entity_name.trim().is_empty() {
            return Err(AppError::ValidationError(
                "Entity name is required and cannot be empty".to_string(),
            ));
        }

        // Validate jurisdiction is not empty
        if request.jurisdiction.trim().is_empty() {
            return Err(AppError::ValidationError(
                "Jurisdiction is required and cannot be empty".to_string(),
            ));
        }

        // Create SPV entity in database
        let mut spv = self
            .spv_repo
            .create(
                request.asset_id,
                &request.entity_name,
                request.entity_type.clone(),
                &request.jurisdiction,
                request.legal_address.as_deref(),
            )
            .await?;

        tracing::info!(
            "Created SPV entity {} for asset {}",
            spv.id,
            request.asset_id
        );

        // Submit formation request to legal service provider if configured
        if let Some(provider) = &self.legal_provider {
            match provider
                .submit_formation_request(
                    &request.entity_name,
                    &request.entity_type.to_string(),
                    &request.jurisdiction,
                    request.legal_address.as_deref(),
                )
                .await
            {
                Ok(provider_response) => {
                    // Update SPV with provider details
                    spv = self
                        .spv_repo
                        .update(
                            spv.id,
                            None,
                            None,
                            None,
                            None,
                            Some(SpvStatus::InFormation),
                            Some(&provider_response.provider_id),
                            Some(&provider_response.provider_reference),
                        )
                        .await?;

                    tracing::info!(
                        "Submitted SPV formation to legal provider: {} (reference: {})",
                        provider_response.provider_id,
                        provider_response.provider_reference
                    );
                }
                Err(e) => {
                    tracing::error!("Failed to submit SPV formation to legal provider: {}", e);
                    // Continue without provider integration - SPV remains in Pending status
                }
            }
        }

        // Link SPV to asset by updating asset's spv_entity_id
        self.asset_repo
            .update(
                request.asset_id,
                None,
                None,
                None,
                None,
                None,
                None,
                Some(&spv.id.to_string()),
            )
            .await?;

        tracing::info!(
            "Linked SPV {} to asset {}",
            spv.id,
            request.asset_id
        );

        Ok(spv)
    }

    /// Get SPV by ID
    pub async fn get_spv(&self, spv_id: Uuid) -> Result<Spv, AppError> {
        self.spv_repo
            .find_by_id(spv_id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("SPV {} not found", spv_id)))
    }

    /// Get SPV by asset ID
    pub async fn get_spv_by_asset(&self, asset_id: Uuid) -> Result<Option<Spv>, AppError> {
        self.spv_repo.find_by_asset_id(asset_id).await
    }

    /// Update SPV entity
    pub async fn update_spv(
        &self,
        spv_id: Uuid,
        request: UpdateSpvRequest,
    ) -> Result<Spv, AppError> {
        // Verify SPV exists
        let _existing = self.get_spv(spv_id).await?;

        // Update SPV
        let spv = self
            .spv_repo
            .update(
                spv_id,
                request.entity_name.as_deref(),
                request.registration_number.as_deref(),
                request.legal_address.as_deref(),
                request.formation_date,
                request.status,
                None,
                request.provider_reference.as_deref(),
            )
            .await?;

        tracing::info!("Updated SPV {}", spv_id);

        Ok(spv)
    }

    /// Check SPV formation status with legal service provider
    pub async fn check_formation_status(&self, spv_id: Uuid) -> Result<Spv, AppError> {
        let spv = self.get_spv(spv_id).await?;

        // Check if legal provider is configured
        let provider = self.legal_provider.as_ref().ok_or_else(|| {
            AppError::InternalError("Legal service provider not configured".to_string())
        })?;

        // Check if SPV has provider reference
        let provider_reference = spv.provider_reference.as_ref().ok_or_else(|| {
            AppError::ValidationError(
                "SPV does not have a provider reference - cannot check status".to_string(),
            )
        })?;

        // Query provider for status
        let provider_response = provider.check_formation_status(provider_reference).await?;

        // Update SPV status based on provider response
        let updated_status = match provider_response.status.as_str() {
            "IN_FORMATION" => SpvStatus::InFormation,
            "ACTIVE" | "COMPLETED" => SpvStatus::Active,
            "SUSPENDED" => SpvStatus::Suspended,
            "DISSOLVED" => SpvStatus::Dissolved,
            _ => spv.status.clone(),
        };

        // Update SPV with latest information
        let updated_spv = self
            .spv_repo
            .update(
                spv_id,
                None,
                provider_response.registration_number.as_deref(),
                None,
                None,
                Some(updated_status),
                None,
                None,
            )
            .await?;

        tracing::info!(
            "Updated SPV {} status from provider: {:?}",
            spv_id,
            updated_spv.status
        );

        Ok(updated_spv)
    }

    /// List all SPVs with pagination
    pub async fn list_spvs(&self, limit: i64, offset: i64) -> Result<Vec<Spv>, AppError> {
        self.spv_repo.list(limit, offset).await
    }

    /// List SPVs by status
    pub async fn list_spvs_by_status(&self, status: SpvStatus) -> Result<Vec<Spv>, AppError> {
        self.spv_repo.list_by_status(status).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::spv::SpvEntityType;

    fn create_test_service() -> SpvService {
        let pool = sqlx::PgPool::connect_lazy("").unwrap();
        let spv_repo = SpvRepository::new(pool.clone());
        let asset_repo = AssetRepository::new(pool);
        SpvService::new(spv_repo, asset_repo)
    }

    fn create_valid_request() -> CreateSpvRequest {
        CreateSpvRequest {
            asset_id: Uuid::new_v4(),
            entity_name: "Test Property SPV LLC".to_string(),
            entity_type: SpvEntityType::Llc,
            jurisdiction: "Delaware".to_string(),
            legal_address: Some("123 Main St, Wilmington, DE 19801".to_string()),
        }
    }

    #[test]
    fn test_create_spv_request_validation() {
        let request = create_valid_request();
        assert!(!request.entity_name.is_empty());
        assert!(!request.jurisdiction.is_empty());
    }

    #[test]
    fn test_legal_service_provider_creation() {
        let provider = LegalServiceProvider::new(
            "test-api-key".to_string(),
            "https://api.example.com".to_string(),
        );
        assert_eq!(provider.api_key, "test-api-key");
        assert_eq!(provider.base_url, "https://api.example.com");
    }

    #[tokio::test]
    async fn test_submit_formation_request_mock() {
        let provider = LegalServiceProvider::new(
            "test-api-key".to_string(),
            "https://api.example.com".to_string(),
        );

        let result = provider
            .submit_formation_request(
                "Test SPV LLC",
                "LLC",
                "Delaware",
                Some("123 Main St"),
            )
            .await;

        assert!(result.is_ok());
        let response = result.unwrap();
        assert!(!response.provider_id.is_empty());
        assert!(!response.provider_reference.is_empty());
        assert_eq!(response.status, "IN_FORMATION");
    }

    #[tokio::test]
    async fn test_check_formation_status_mock() {
        let provider = LegalServiceProvider::new(
            "test-api-key".to_string(),
            "https://api.example.com".to_string(),
        );

        let result = provider.check_formation_status("ref-123").await;

        assert!(result.is_ok());
        let response = result.unwrap();
        assert_eq!(response.provider_reference, "ref-123");
        assert_eq!(response.status, "IN_FORMATION");
    }
}
