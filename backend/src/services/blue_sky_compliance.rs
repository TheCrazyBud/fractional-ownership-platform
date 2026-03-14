use crate::error::AppError;
use crate::models::blue_sky::{
    RegistrationStatus, RegistrationType, StateFilingDocument, StateRegistration,
    StateRegistrationRequirement,
};
use crate::models::securities_exemption::ExemptionType;
use crate::repositories::blue_sky::BlueSkyRepository;
use crate::repositories::securities_exemption::SecuritiesExemptionRepository;
use crate::repositories::user::UserRepository;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use std::sync::Arc;
use uuid::Uuid;

pub struct BlueSkyComplianceService {
    blue_sky_repository: Arc<BlueSkyRepository>,
    exemption_repository: Arc<SecuritiesExemptionRepository>,
    user_repository: Arc<UserRepository>,
}

impl BlueSkyComplianceService {
    pub fn new(
        blue_sky_repository: Arc<BlueSkyRepository>,
        exemption_repository: Arc<SecuritiesExemptionRepository>,
        user_repository: Arc<UserRepository>,
    ) -> Self {
        Self {
            blue_sky_repository,
            exemption_repository,
            user_repository,
        }
    }

    /// Determine required state registrations for an offering
    pub async fn determine_required_registrations(
        &self,
        asset_id: Uuid,
        exemption_id: Uuid,
        target_states: Vec<String>,
    ) -> Result<Vec<StateRegistrationRequirement>, AppError> {
        // Get exemption details
        let exemption = self.exemption_repository.get_exemption(exemption_id).await?;

        let mut requirements = Vec::new();

        for state_code in target_states {
            // Get state rules for this exemption type
            if let Some(rule) = self
                .blue_sky_repository
                .get_state_rule(&state_code, &exemption.exemption_type)
                .await?
            {
                if rule.requires_filing {
                    // Determine registration type based on exemption
                    let registration_type = match exemption.exemption_type.as_str() {
                        "REG_D_506B" | "REG_D_506C" => RegistrationType::Exemption,
                        "REG_A_TIER_1" | "REG_A_TIER_2" | "REG_CF" => {
                            RegistrationType::NoticeFiling
                        }
                        _ => RegistrationType::Registration,
                    };

                    // Extract required documents from filing requirements
                    let required_documents = if let Some(reqs) = &rule.filing_requirements {
                        self.extract_required_documents(reqs)
                    } else {
                        vec!["Notice Filing Form".to_string()]
                    };

                    // Calculate deadline (typically 15 days after first sale)
                    let deadline = Some(Utc::now() + chrono::Duration::days(15));

                    requirements.push(StateRegistrationRequirement {
                        state_code: state_code.clone(),
                        registration_type: registration_type.as_str().to_string(),
                        filing_fee: rule.filing_fee.unwrap_or(Decimal::ZERO),
                        required_documents,
                        deadline,
                    });

                    // Create registration record if it doesn't exist
                    let existing = self
                        .blue_sky_repository
                        .get_asset_registrations(asset_id)
                        .await?;

                    if !existing
                        .iter()
                        .any(|r| r.state_code == state_code && r.exemption_id == exemption_id)
                    {
                        self.blue_sky_repository
                            .create_state_registration(
                                asset_id,
                                exemption_id,
                                &state_code,
                                registration_type.as_str(),
                            )
                            .await?;
                    }
                }
            }
        }

        Ok(requirements)
    }

    /// Check if state exemption is available
    pub async fn check_state_exemption(
        &self,
        state_code: &str,
        exemption_type: ExemptionType,
    ) -> Result<bool, AppError> {
        let exemption_type_str = exemption_type.as_str();

        if let Some(rule) = self
            .blue_sky_repository
            .get_state_rule(state_code, exemption_type_str)
            .await?
        {
            // Exemption is available if rule exists
            Ok(true)
        } else {
            // No rule means exemption may not be available in this state
            Ok(false)
        }
    }

    /// Generate state filing documents
    pub async fn generate_state_filing(
        &self,
        registration_id: Uuid,
    ) -> Result<StateFilingDocument, AppError> {
        let registration = self
            .blue_sky_repository
            .get_state_registration(registration_id)
            .await?;

        // Get exemption details
        let exemption = self
            .exemption_repository
            .get_exemption(registration.exemption_id)
            .await?;

        // Generate filing document based on registration type
        let document_data = match registration.registration_type.as_str() {
            "NOTICE_FILING" => self.generate_notice_filing(&registration, &exemption).await?,
            "REGISTRATION" => self.generate_registration_form(&registration, &exemption).await?,
            "EXEMPTION" => self.generate_exemption_claim(&registration, &exemption).await?,
            _ => {
                return Err(AppError::BadRequest(format!(
                    "Unknown registration type: {}",
                    registration.registration_type
                )))
            }
        };

        Ok(StateFilingDocument {
            registration_id,
            state_code: registration.state_code.clone(),
            document_type: registration.registration_type.clone(),
            document_data,
            generated_at: Utc::now(),
        })
    }

    /// Submit state filing (placeholder - actual implementation would integrate with state portals)
    pub async fn submit_state_filing(
        &self,
        registration_id: Uuid,
    ) -> Result<String, AppError> {
        let registration = self
            .blue_sky_repository
            .get_state_registration(registration_id)
            .await?;

        // Generate filing document
        let filing_doc = self.generate_state_filing(registration_id).await?;

        // TODO: Integrate with state-specific filing portals
        // For now, generate a mock confirmation number
        let confirmation_number = format!(
            "{}-{}-{}",
            registration.state_code,
            Utc::now().timestamp(),
            registration_id.to_string()[..8].to_string()
        );

        // Update registration status
        self.blue_sky_repository
            .update_registration_filed(
                registration_id,
                &confirmation_number,
                filing_doc.document_data,
            )
            .await?;

        Ok(confirmation_number)
    }

    /// Check if investor can participate from their state
    pub async fn check_investor_eligibility(
        &self,
        user_id: Uuid,
        asset_id: Uuid,
    ) -> Result<bool, AppError> {
        // Get user's state
        let user = self.user_repository.get_user(user_id).await?;
        let user_state = user.state.ok_or_else(|| {
            AppError::BadRequest("User state information is required".to_string())
        })?;

        // Get asset's registrations
        let registrations = self
            .blue_sky_repository
            .get_asset_registrations(asset_id)
            .await?;

        // Check if there's an approved registration for user's state
        let has_registration = registrations.iter().any(|r| {
            r.state_code == user_state
                && (r.status == RegistrationStatus::Approved.as_str()
                    || r.status == RegistrationStatus::Filed.as_str())
        });

        if !has_registration {
            // Check if state requires filing
            // If no registration exists and state requires filing, investor is not eligible
            // This is a simplified check - actual implementation would be more nuanced
            return Ok(false);
        }

        Ok(true)
    }

    /// Track state filing deadlines
    pub async fn check_filing_deadlines(
        &self,
        days_ahead: i64,
    ) -> Result<Vec<StateRegistration>, AppError> {
        let expiring = self
            .blue_sky_repository
            .get_expiring_registrations(days_ahead)
            .await?;

        Ok(expiring)
    }

    /// Update state exemption rules
    pub async fn update_state_rules(
        &self,
        state_code: &str,
        exemption_type: ExemptionType,
        requires_filing: bool,
        filing_fee: Option<Decimal>,
        filing_requirements: Option<serde_json::Value>,
        investor_limits: Option<serde_json::Value>,
    ) -> Result<(), AppError> {
        self.blue_sky_repository
            .upsert_state_rule(
                state_code,
                exemption_type.as_str(),
                requires_filing,
                filing_fee,
                filing_requirements,
                investor_limits,
            )
            .await?;

        Ok(())
    }

    // Helper methods
    fn extract_required_documents(&self, requirements: &serde_json::Value) -> Vec<String> {
        let mut documents = Vec::new();

        if let Some(obj) = requirements.as_object() {
            if obj.get("notice_filing").and_then(|v| v.as_bool()) == Some(true) {
                documents.push("Notice Filing Form".to_string());
            }
            if obj.get("consent_to_service").and_then(|v| v.as_bool()) == Some(true) {
                documents.push("Consent to Service of Process".to_string());
            }
            if obj.get("offering_circular").and_then(|v| v.as_bool()) == Some(true) {
                documents.push("Offering Circular".to_string());
            }
        }

        if documents.is_empty() {
            documents.push("Standard Filing Form".to_string());
        }

        documents
    }

    async fn generate_notice_filing(
        &self,
        registration: &StateRegistration,
        exemption: &crate::models::securities_exemption::SecuritiesExemption,
    ) -> Result<serde_json::Value, AppError> {
        Ok(serde_json::json!({
            "form_type": "NOTICE_FILING",
            "state": registration.state_code,
            "issuer_name": "Platform Issuer", // TODO: Get from asset
            "exemption_type": exemption.exemption_type,
            "offering_amount": exemption.max_offering_amount,
            "filing_date": Utc::now().to_rfc3339(),
        }))
    }

    async fn generate_registration_form(
        &self,
        registration: &StateRegistration,
        exemption: &crate::models::securities_exemption::SecuritiesExemption,
    ) -> Result<serde_json::Value, AppError> {
        Ok(serde_json::json!({
            "form_type": "REGISTRATION",
            "state": registration.state_code,
            "issuer_name": "Platform Issuer",
            "exemption_type": exemption.exemption_type,
            "offering_amount": exemption.max_offering_amount,
            "filing_date": Utc::now().to_rfc3339(),
        }))
    }

    async fn generate_exemption_claim(
        &self,
        registration: &StateRegistration,
        exemption: &crate::models::securities_exemption::SecuritiesExemption,
    ) -> Result<serde_json::Value, AppError> {
        Ok(serde_json::json!({
            "form_type": "EXEMPTION_CLAIM",
            "state": registration.state_code,
            "issuer_name": "Platform Issuer",
            "exemption_type": exemption.exemption_type,
            "exemption_basis": "Federal covered security",
            "filing_date": Utc::now().to_rfc3339(),
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_required_documents() {
        // Test will be implemented with mock data
    }
}
