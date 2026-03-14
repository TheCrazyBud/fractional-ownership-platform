use crate::error::AppError;
use crate::models::compliance::{ComplianceRecord, ComplianceRecordType};
use crate::repositories::compliance::ComplianceRepository;
use crate::repositories::user::UserRepository;
use crate::services::jurisdiction::{JurisdictionService, DetermineJurisdictionRequest};
use crate::services::sanctions::{SanctionsService, SanctionsScreeningRequest};
use chrono::Utc;
use hmac::{Hmac, Mac};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use uuid::Uuid;

/// Sumsub API base URL
const SUMSUB_API_URL: &str = "https://api.sumsub.com";

/// Chainalysis API base URL
const CHAINALYSIS_API_URL: &str = "https://api.chainalysis.com";

/// KYC status constants
pub const KYC_STATUS_PENDING: &str = "PENDING";
pub const KYC_STATUS_APPROVED: &str = "APPROVED";
pub const KYC_STATUS_REJECTED: &str = "REJECTED";

/// AML risk level constants
pub const RISK_LEVEL_LOW: &str = "LOW";
pub const RISK_LEVEL_MEDIUM: &str = "MEDIUM";
pub const RISK_LEVEL_HIGH: &str = "HIGH";
pub const RISK_LEVEL_SEVERE: &str = "SEVERE";

/// Compliance service for KYC/AML operations
#[derive(Clone)]
pub struct ComplianceService {
    compliance_repo: ComplianceRepository,
    user_repo: UserRepository,
    http_client: Client,
    sumsub_app_token: Option<String>,
    sumsub_secret_key: Option<String>,
    chainalysis_api_key: Option<String>,
    jurisdiction_service: Option<JurisdictionService>,
    sanctions_service: Option<SanctionsService>,
}

/// Request to initiate KYC verification
#[derive(Debug, Serialize, Deserialize)]
pub struct InitiateKycRequest {
    pub user_id: Uuid,
    pub level_name: Option<String>, // KYC level (e.g., "basic-kyc-level")
}

/// Response from KYC initiation
#[derive(Debug, Serialize, Deserialize)]
pub struct InitiateKycResponse {
    pub applicant_id: String,
    pub access_token: String,
    pub sdk_url: String,
}

/// Sumsub applicant creation request
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SumsubCreateApplicantRequest {
    external_user_id: String,
    level_name: Option<String>,
    email: Option<String>,
}

/// Sumsub applicant response
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SumsubApplicantResponse {
    id: String,
    created_at: String,
    external_user_id: String,
}

/// Sumsub access token response
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SumsubAccessTokenResponse {
    token: String,
    user_id: String,
}

/// Sumsub webhook payload
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SumsubWebhookPayload {
    pub applicant_id: String,
    pub inspection_id: String,
    pub correlation_id: String,
    pub external_user_id: String,
    pub r#type: String,
    pub review_status: String,
    pub created_at: String,
}

/// Sumsub applicant status
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SumsubApplicantStatus {
    id: String,
    review_status: String,
    review_result: Option<SumsubReviewResult>,
}

/// Sumsub review result
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SumsubReviewResult {
    review_answer: String,
    reject_labels: Option<Vec<String>>,
    review_reject_type: Option<String>,
}

/// Chainalysis register address request
#[derive(Debug, Serialize, Deserialize)]
struct ChainalysisRegisterAddressRequest {
    address: String,
}

/// Chainalysis register address response
#[derive(Debug, Serialize, Deserialize)]
struct ChainalysisRegisterAddressResponse {
    address: String,
}

/// Chainalysis screening response
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ChainalysisScreeningResponse {
    address: String,
    risk: String,
    risk_reason: Option<String>,
    cluster: Option<ChainalysisCluster>,
    exposures: Vec<ChainalysisExposure>,
}

/// Chainalysis cluster information
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ChainalysisCluster {
    name: Option<String>,
    category: Option<String>,
}

/// Chainalysis exposure information
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ChainalysisExposure {
    category: String,
    value: f64,
}

/// AML screening request
#[derive(Debug, Serialize, Deserialize)]
pub struct AmlScreeningRequest {
    pub user_id: Uuid,
    pub wallet_address: String,
    pub chain: String, // "solana", "ethereum", "bitcoin"
}

/// AML screening response
#[derive(Debug, Serialize, Deserialize)]
pub struct AmlScreeningResponse {
    pub user_id: Uuid,
    pub wallet_address: String,
    pub risk_level: String,
    pub risk_reason: Option<String>,
    pub flags: Vec<String>,
    pub screened_at: String,
    pub is_blocked: bool,
}

impl ComplianceService {
    /// Create a new compliance service
    pub fn new(
        compliance_repo: ComplianceRepository,
        user_repo: UserRepository,
    ) -> Result<Self, AppError> {
        let sumsub_app_token = std::env::var("SUMSUB_APP_TOKEN").ok();
        let sumsub_secret_key = std::env::var("SUMSUB_SECRET_KEY").ok();
        let chainalysis_api_key = std::env::var("CHAINALYSIS_API_KEY").ok();

        // Initialize jurisdiction service
        let jurisdiction_service = JurisdictionService::new(
            compliance_repo.clone(),
            user_repo.clone(),
        ).ok();

        // Initialize sanctions service
        let sanctions_service = Some(SanctionsService::new(compliance_repo.clone()));

        Ok(Self {
            compliance_repo,
            user_repo,
            http_client: Client::new(),
            sumsub_app_token,
            sumsub_secret_key,
            chainalysis_api_key,
            jurisdiction_service,
            sanctions_service,
        })
    }

    /// Initiate KYC verification for a user
    /// 
    /// This function:
    /// 1. Verifies user exists
    /// 2. Creates applicant in Sumsub
    /// 3. Generates SDK access token
    /// 4. Stores KYC initiation record
    pub async fn initiate_kyc(
        &self,
        request: InitiateKycRequest,
    ) -> Result<InitiateKycResponse, AppError> {
        // Check if Sumsub credentials are configured
        if self.sumsub_app_token.is_none() || self.sumsub_secret_key.is_none() {
            return Err(AppError::InternalError(
                "KYC service not configured. Please set SUMSUB_APP_TOKEN and SUMSUB_SECRET_KEY environment variables.".to_string()
            ));
        }

        // Verify user exists
        let user = self
            .user_repo
            .find_by_id(request.user_id)
            .await?
            .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

        // Check if user already has a pending or approved KYC
        let existing_kyc = self
            .compliance_repo
            .get_latest_by_user_and_type(user.id, ComplianceRecordType::KycVerification)
            .await?;

        if let Some(kyc_record) = existing_kyc {
            let kyc_data: serde_json::Value = kyc_record.data;
            if let Some(status) = kyc_data.get("status").and_then(|s| s.as_str()) {
                if status == KYC_STATUS_APPROVED {
                    return Err(AppError::ValidationError(
                        "User already has approved KYC".to_string(),
                    ));
                }
                if status == KYC_STATUS_PENDING {
                    // Return existing applicant info if available
                    if let Some(applicant_id) = kyc_data.get("applicant_id").and_then(|s| s.as_str()) {
                        let access_token = self.generate_sdk_access_token(applicant_id).await?;
                        return Ok(InitiateKycResponse {
                            applicant_id: applicant_id.to_string(),
                            access_token,
                            sdk_url: format!("{}/websdk", SUMSUB_API_URL),
                        });
                    }
                }
            }
        }

        // Create applicant in Sumsub
        let applicant_id = self
            .create_sumsub_applicant(
                &user.id.to_string(),
                request.level_name.as_deref(),
                Some(&user.email),
            )
            .await?;

        // Generate SDK access token
        let access_token = self.generate_sdk_access_token(&applicant_id).await?;

        // Store KYC initiation record
        let kyc_data = serde_json::json!({
            "applicant_id": applicant_id,
            "status": KYC_STATUS_PENDING,
            "initiated_at": Utc::now().to_rfc3339(),
        });

        self.compliance_repo
            .create(
                user.id,
                ComplianceRecordType::KycVerification,
                &kyc_data,
                None,
            )
            .await?;

        Ok(InitiateKycResponse {
            applicant_id,
            access_token,
            sdk_url: format!("{}/websdk", SUMSUB_API_URL),
        })
    }

    /// Handle Sumsub webhook callback
    /// 
    /// This function:
    /// 1. Validates webhook payload
    /// 2. Gets applicant status from Sumsub
    /// 3. Updates user KYC status
    /// 4. Stores verification record
    pub async fn handle_kyc_webhook(
        &self,
        payload: SumsubWebhookPayload,
    ) -> Result<(), AppError> {
        // Parse external user ID as UUID
        let user_id = Uuid::parse_str(&payload.external_user_id).map_err(|e| {
            AppError::ValidationError(format!("Invalid external user ID: {}", e))
        })?;

        // Verify user exists
        let user = self
            .user_repo
            .find_by_id(user_id)
            .await?
            .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

        // Get detailed applicant status from Sumsub
        let applicant_status = self.get_applicant_status(&payload.applicant_id).await?;

        // Determine KYC status based on review status
        let kyc_status = match applicant_status.review_status.as_str() {
            "completed" => {
                if let Some(result) = &applicant_status.review_result {
                    match result.review_answer.as_str() {
                        "GREEN" => KYC_STATUS_APPROVED,
                        "RED" => KYC_STATUS_REJECTED,
                        _ => KYC_STATUS_PENDING,
                    }
                } else {
                    KYC_STATUS_PENDING
                }
            }
            "pending" | "init" => KYC_STATUS_PENDING,
            _ => KYC_STATUS_REJECTED,
        };

        // Update user KYC status
        self.user_repo
            .update_kyc_status(user.id, kyc_status)
            .await?;

        // Store KYC verification record
        let kyc_data = serde_json::json!({
            "applicant_id": payload.applicant_id,
            "inspection_id": payload.inspection_id,
            "status": kyc_status,
            "review_status": applicant_status.review_status,
            "review_result": applicant_status.review_result,
            "webhook_type": payload.r#type,
            "verified_at": Utc::now().to_rfc3339(),
        });

        // Set expiration for approved KYC (e.g., 2 years)
        let expires_at = if kyc_status == KYC_STATUS_APPROVED {
            Some(Utc::now() + chrono::Duration::days(730))
        } else {
            None
        };

        self.compliance_repo
            .create(
                user.id,
                ComplianceRecordType::KycVerification,
                &kyc_data,
                expires_at,
            )
            .await?;

        Ok(())
    }

    /// Get user's KYC status
    pub async fn get_kyc_status(&self, user_id: Uuid) -> Result<String, AppError> {
        let user = self
            .user_repo
            .find_by_id(user_id)
            .await?
            .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

        Ok(user.kyc_status)
    }

    /// Check if user has approved KYC
    pub async fn has_approved_kyc(&self, user_id: Uuid) -> Result<bool, AppError> {
        let kyc_status = self.get_kyc_status(user_id).await?;
        Ok(kyc_status == KYC_STATUS_APPROVED)
    }

    /// Get user's KYC verification records
    pub async fn get_kyc_records(&self, user_id: Uuid) -> Result<Vec<ComplianceRecord>, AppError> {
        self.compliance_repo
            .get_by_user_and_type(user_id, ComplianceRecordType::KycVerification)
            .await
    }

    /// Perform AML screening on a wallet address
    /// 
    /// This function:
    /// 1. Registers the address with Chainalysis
    /// 2. Screens the address for risk
    /// 3. Assesses risk level (LOW, MEDIUM, HIGH, SEVERE)
    /// 4. Blocks HIGH and SEVERE risk users
    /// 5. Stores AML screening results
    pub async fn screen_aml(
        &self,
        request: AmlScreeningRequest,
    ) -> Result<AmlScreeningResponse, AppError> {
        // Verify user exists
        let user = self
            .user_repo
            .find_by_id(request.user_id)
            .await?
            .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

        // Register address with Chainalysis
        self.register_address_with_chainalysis(&request.wallet_address, &request.chain)
            .await?;

        // Screen address for risk
        let screening_result = self
            .screen_address_with_chainalysis(&request.wallet_address, &request.chain)
            .await?;

        // Assess risk level
        let risk_level = self.assess_risk_level(&screening_result);
        
        // Determine if user should be blocked (HIGH or SEVERE risk)
        let is_blocked = matches!(
            risk_level.as_str(),
            RISK_LEVEL_HIGH | RISK_LEVEL_SEVERE
        );

        // Extract flags from exposures
        let flags: Vec<String> = screening_result
            .exposures
            .iter()
            .map(|e| format!("{}: {:.2}%", e.category, e.value * 100.0))
            .collect();

        // Store AML screening result
        let aml_data = serde_json::json!({
            "wallet_address": request.wallet_address,
            "chain": request.chain,
            "risk_level": risk_level,
            "risk_reason": screening_result.risk_reason,
            "cluster": screening_result.cluster,
            "exposures": screening_result.exposures,
            "flags": flags,
            "is_blocked": is_blocked,
            "screened_at": Utc::now().to_rfc3339(),
        });

        self.compliance_repo
            .create(
                user.id,
                ComplianceRecordType::AmlScreening,
                &aml_data,
                None,
            )
            .await?;

        // If user is high risk, block them from the platform
        if is_blocked {
            // Note: In a real implementation, you would update user status to blocked
            // For now, we just return the blocked status
            tracing::warn!(
                "User {} blocked due to {} risk level for wallet {}",
                user.id,
                risk_level,
                request.wallet_address
            );
        }

        Ok(AmlScreeningResponse {
            user_id: user.id,
            wallet_address: request.wallet_address,
            risk_level,
            risk_reason: screening_result.risk_reason,
            flags,
            screened_at: Utc::now().to_rfc3339(),
            is_blocked,
        })
    }

    /// Check if user has passed AML screening (not blocked)
    pub async fn has_passed_aml(&self, user_id: Uuid) -> Result<bool, AppError> {
        let latest_aml = self
            .compliance_repo
            .get_latest_by_user_and_type(user_id, ComplianceRecordType::AmlScreening)
            .await?;

        if let Some(aml_record) = latest_aml {
            let aml_data: serde_json::Value = aml_record.data;
            if let Some(is_blocked) = aml_data.get("is_blocked").and_then(|b| b.as_bool()) {
                return Ok(!is_blocked);
            }
        }

        // If no AML screening exists, user has not passed
        Ok(false)
    }

    /// Get user's AML screening records
    pub async fn get_aml_records(&self, user_id: Uuid) -> Result<Vec<ComplianceRecord>, AppError> {
        self.compliance_repo
            .get_by_user_and_type(user_id, ComplianceRecordType::AmlScreening)
            .await
    }

    /// Check if user is eligible for transactions (KYC approved and AML passed)
    pub async fn is_eligible_for_transactions(&self, user_id: Uuid) -> Result<bool, AppError> {
        let has_kyc = self.has_approved_kyc(user_id).await?;
        let has_aml = self.has_passed_aml(user_id).await?;
        
        Ok(has_kyc && has_aml)
    }

    /// Initialize sanctions screening service
    /// This should be called on application startup
    pub async fn initialize_sanctions(&self) -> Result<(), AppError> {
        if let Some(sanctions_service) = &self.sanctions_service {
            sanctions_service.initialize().await?;
        }
        Ok(())
    }

    /// Screen user for sanctions during registration
    /// Checks: name (from KYC), country (from IP/KYC), wallet address
    pub async fn screen_sanctions_registration(
        &self,
        request: SanctionsScreeningRequest,
    ) -> Result<crate::services::sanctions::SanctionsScreeningResponse, AppError> {
        let sanctions_service = self.sanctions_service.as_ref().ok_or_else(|| {
            AppError::InternalError("Sanctions service not available".to_string())
        })?;

        sanctions_service.screen_registration(request).await
    }

    /// Screen transaction for sanctions
    pub async fn screen_sanctions_transaction(
        &self,
        user_id: Uuid,
        wallet_address: &str,
        country: Option<&str>,
    ) -> Result<crate::services::sanctions::SanctionsScreeningResponse, AppError> {
        let sanctions_service = self.sanctions_service.as_ref().ok_or_else(|| {
            AppError::InternalError("Sanctions service not available".to_string())
        })?;

        sanctions_service.screen_transaction(user_id, wallet_address, country).await
    }

    /// Check if a country is sanctioned
    pub async fn is_country_sanctioned(&self, country_code: &str) -> Result<bool, AppError> {
        let sanctions_service = self.sanctions_service.as_ref().ok_or_else(|| {
            AppError::InternalError("Sanctions service not available".to_string())
        })?;

        Ok(sanctions_service.is_country_sanctioned(country_code).await)
    }

    /// Check if a wallet address is sanctioned
    pub async fn is_address_sanctioned(&self, wallet_address: &str) -> Result<bool, AppError> {
        let sanctions_service = self.sanctions_service.as_ref().ok_or_else(|| {
            AppError::InternalError("Sanctions service not available".to_string())
        })?;

        Ok(sanctions_service.is_address_sanctioned(wallet_address).await)
    }

    /// Get sanctions screening statistics
    pub async fn get_sanctions_statistics(
        &self,
    ) -> Result<crate::services::sanctions::SanctionsStatistics, AppError> {
        let sanctions_service = self.sanctions_service.as_ref().ok_or_else(|| {
            AppError::InternalError("Sanctions service not available".to_string())
        })?;

        Ok(sanctions_service.get_statistics().await)
    }

    /// Get compliance repository (for internal use)
    pub fn get_compliance_repo(&self) -> &ComplianceRepository {
        &self.compliance_repo
    }

    /// Determine jurisdiction for a user based on IP address and KYC data
    /// 
    /// This function:
    /// 1. Uses IP address to determine country/region
    /// 2. Falls back to KYC data if IP lookup fails
    /// 3. Returns jurisdiction information with applicable rules
    pub async fn determine_jurisdiction(
        &self,
        user_id: Uuid,
        ip_address: Option<String>,
    ) -> Result<crate::services::jurisdiction::DetermineJurisdictionResponse, AppError> {
        let jurisdiction_service = self.jurisdiction_service.as_ref().ok_or_else(|| {
            AppError::InternalError("Jurisdiction service not available".to_string())
        })?;

        let request = DetermineJurisdictionRequest {
            user_id,
            ip_address,
        };

        jurisdiction_service.determine_jurisdiction(request).await
    }

    /// Get user's current jurisdiction
    pub async fn get_user_jurisdiction(
        &self,
        user_id: Uuid,
    ) -> Result<Option<crate::services::jurisdiction::Jurisdiction>, AppError> {
        let jurisdiction_service = self.jurisdiction_service.as_ref().ok_or_else(|| {
            AppError::InternalError("Jurisdiction service not available".to_string())
        })?;

        jurisdiction_service.get_user_jurisdiction(user_id).await
    }

    /// Check if user is eligible for a specific action based on jurisdiction rules
    pub async fn check_jurisdiction_eligibility(
        &self,
        user_id: Uuid,
        action: &str,
        parameters: &serde_json::Value,
    ) -> Result<crate::services::jurisdiction::EligibilityResult, AppError> {
        let jurisdiction_service = self.jurisdiction_service.as_ref().ok_or_else(|| {
            AppError::InternalError("Jurisdiction service not available".to_string())
        })?;

        jurisdiction_service.check_jurisdiction_eligibility(user_id, action, parameters).await
    }

    /// Register address with Chainalysis
    async fn register_address_with_chainalysis(
        &self,
        address: &str,
        chain: &str,
    ) -> Result<(), AppError> {
        let endpoint = format!("/v2/entities/{}/addresses", self.normalize_chain_name(chain));
        let url = format!("{}{}", CHAINALYSIS_API_URL, endpoint);

        let request_body = ChainalysisRegisterAddressRequest {
            address: address.to_string(),
        };

        let response = self
            .http_client
            .post(&url)
            .header("Content-Type", "application/json")
            .header("Token", self.chainalysis_api_key.as_ref().unwrap())
            .json(&request_body)
            .send()
            .await
            .map_err(|e| AppError::InternalError(format!("Chainalysis API request failed: {}", e)))?;

        if !response.status().is_success() {
            let status = response.status();
            let error_text = response
                .text()
                .await
                .unwrap_or_else(|_| "Unknown error".to_string());
            
            // 409 Conflict means address already registered, which is fine
            if status == reqwest::StatusCode::CONFLICT {
                return Ok(());
            }
            
            return Err(AppError::InternalError(format!(
                "Chainalysis API error ({}): {}",
                status, error_text
            )));
        }

        Ok(())
    }

    /// Screen address with Chainalysis
    async fn screen_address_with_chainalysis(
        &self,
        address: &str,
        chain: &str,
    ) -> Result<ChainalysisScreeningResponse, AppError> {
        let endpoint = format!(
            "/v2/entities/{}/addresses/{}",
            self.normalize_chain_name(chain),
            address
        );
        let url = format!("{}{}", CHAINALYSIS_API_URL, endpoint);

        let response = self
            .http_client
            .get(&url)
            .header("Token", self.chainalysis_api_key.as_ref().unwrap())
            .send()
            .await
            .map_err(|e| AppError::InternalError(format!("Chainalysis API request failed: {}", e)))?;

        if !response.status().is_success() {
            let error_text = response
                .text()
                .await
                .unwrap_or_else(|_| "Unknown error".to_string());
            return Err(AppError::InternalError(format!(
                "Chainalysis API error: {}",
                error_text
            )));
        }

        let screening_result: ChainalysisScreeningResponse = response
            .json()
            .await
            .map_err(|e| AppError::InternalError(format!("Failed to parse response: {}", e)))?;

        Ok(screening_result)
    }

    /// Assess risk level based on Chainalysis screening result
    fn assess_risk_level(&self, screening: &ChainalysisScreeningResponse) -> String {
        // Chainalysis returns risk as "low", "medium", "high", "severe"
        match screening.risk.to_lowercase().as_str() {
            "low" => RISK_LEVEL_LOW.to_string(),
            "medium" => RISK_LEVEL_MEDIUM.to_string(),
            "high" => RISK_LEVEL_HIGH.to_string(),
            "severe" => RISK_LEVEL_SEVERE.to_string(),
            _ => {
                // Check exposures for high-risk categories
                let has_high_risk_exposure = screening.exposures.iter().any(|e| {
                    matches!(
                        e.category.to_lowercase().as_str(),
                        "sanctions" | "stolen funds" | "ransomware" | "terrorism financing"
                    ) && e.value > 0.0
                });

                if has_high_risk_exposure {
                    RISK_LEVEL_SEVERE.to_string()
                } else {
                    // Default to medium if we can't determine
                    RISK_LEVEL_MEDIUM.to_string()
                }
            }
        }
    }

    /// Normalize chain name for Chainalysis API
    fn normalize_chain_name(&self, chain: &str) -> String {
        match chain.to_lowercase().as_str() {
            "solana" | "sol" => "solana".to_string(),
            "ethereum" | "eth" => "ethereum".to_string(),
            "bitcoin" | "btc" => "bitcoin".to_string(),
            _ => chain.to_lowercase(),
        }
    }

    /// Create applicant in Sumsub
    async fn create_sumsub_applicant(
        &self,
        external_user_id: &str,
        level_name: Option<&str>,
        email: Option<&str>,
    ) -> Result<String, AppError> {
        let endpoint = "/resources/applicants";
        let method = "POST";

        let request_body = SumsubCreateApplicantRequest {
            external_user_id: external_user_id.to_string(),
            level_name: level_name.map(|s| s.to_string()).or_else(|| Some("basic-kyc-level".to_string())),
            email: email.map(|s| s.to_string()),
        };

        let body_json = serde_json::to_string(&request_body)
            .map_err(|e| AppError::InternalError(format!("Failed to serialize request: {}", e)))?;

        let signature = self.generate_signature(method, endpoint, &body_json);

        let url = format!("{}{}", SUMSUB_API_URL, endpoint);

        let response = self
            .http_client
            .post(&url)
            .header("Content-Type", "application/json")
            .header("X-App-Token", self.sumsub_app_token.as_ref().unwrap())
            .header("X-App-Access-Sig", &signature)
            .header("X-App-Access-Ts", Utc::now().timestamp().to_string())
            .body(body_json)
            .send()
            .await
            .map_err(|e| AppError::InternalError(format!("Sumsub API request failed: {}", e)))?;

        if !response.status().is_success() {
            let error_text = response
                .text()
                .await
                .unwrap_or_else(|_| "Unknown error".to_string());
            return Err(AppError::InternalError(format!(
                "Sumsub API error: {}",
                error_text
            )));
        }

        let applicant: SumsubApplicantResponse = response
            .json()
            .await
            .map_err(|e| AppError::InternalError(format!("Failed to parse response: {}", e)))?;

        Ok(applicant.id)
    }

    /// Generate SDK access token for applicant
    async fn generate_sdk_access_token(&self, applicant_id: &str) -> Result<String, AppError> {
        let endpoint = format!("/resources/accessTokens?userId={}", applicant_id);
        let method = "POST";
        let body = "";

        let signature = self.generate_signature(method, &endpoint, body);

        let url = format!("{}{}", SUMSUB_API_URL, endpoint);

        let response = self
            .http_client
            .post(&url)
            .header("Content-Type", "application/json")
            .header("X-App-Token", self.sumsub_app_token.as_ref().unwrap())
            .header("X-App-Access-Sig", &signature)
            .header("X-App-Access-Ts", Utc::now().timestamp().to_string())
            .send()
            .await
            .map_err(|e| AppError::InternalError(format!("Sumsub API request failed: {}", e)))?;

        if !response.status().is_success() {
            let error_text = response
                .text()
                .await
                .unwrap_or_else(|_| "Unknown error".to_string());
            return Err(AppError::InternalError(format!(
                "Sumsub API error: {}",
                error_text
            )));
        }

        let token_response: SumsubAccessTokenResponse = response
            .json()
            .await
            .map_err(|e| AppError::InternalError(format!("Failed to parse response: {}", e)))?;

        Ok(token_response.token)
    }

    /// Get applicant status from Sumsub
    async fn get_applicant_status(&self, applicant_id: &str) -> Result<SumsubApplicantStatus, AppError> {
        let endpoint = format!("/resources/applicants/{}/status", applicant_id);
        let method = "GET";
        let body = "";

        let signature = self.generate_signature(method, &endpoint, body);

        let url = format!("{}{}", SUMSUB_API_URL, endpoint);

        let response = self
            .http_client
            .get(&url)
            .header("X-App-Token", self.sumsub_app_token.as_ref().unwrap())
            .header("X-App-Access-Sig", &signature)
            .header("X-App-Access-Ts", Utc::now().timestamp().to_string())
            .send()
            .await
            .map_err(|e| AppError::InternalError(format!("Sumsub API request failed: {}", e)))?;

        if !response.status().is_success() {
            let error_text = response
                .text()
                .await
                .unwrap_or_else(|_| "Unknown error".to_string());
            return Err(AppError::InternalError(format!(
                "Sumsub API error: {}",
                error_text
            )));
        }

        let status: SumsubApplicantStatus = response
            .json()
            .await
            .map_err(|e| AppError::InternalError(format!("Failed to parse response: {}", e)))?;

        Ok(status)
    }

    /// Generate HMAC signature for Sumsub API request
    fn generate_signature(&self, method: &str, endpoint: &str, body: &str) -> String {
        let timestamp = Utc::now().timestamp();
        let message = format!("{}{}{}", timestamp, method, endpoint);
        let message_with_body = if !body.is_empty() {
            format!("{}{}", message, body)
        } else {
            message
        };

        type HmacSha256 = Hmac<Sha256>;
        let secret_key = self.sumsub_secret_key.as_ref().unwrap();
        let mut mac = HmacSha256::new_from_slice(secret_key.as_bytes())
            .expect("HMAC can take key of any size");
        mac.update(message_with_body.as_bytes());
        let result = mac.finalize();
        hex::encode(result.into_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_kyc_status_constants() {
        assert_eq!(KYC_STATUS_PENDING, "PENDING");
        assert_eq!(KYC_STATUS_APPROVED, "APPROVED");
        assert_eq!(KYC_STATUS_REJECTED, "REJECTED");
    }
}

#[cfg(test)]
#[path = "compliance_test.rs"]
mod compliance_test;
