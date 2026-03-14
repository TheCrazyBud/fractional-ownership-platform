use crate::clients::edgar::EdgarClient;
use crate::error::AppError;
use crate::models::securities_exemption::{
    CreateExemptionRequest, ExemptionResponse, ExemptionType, FormDFilingData, SecuritiesExemption,
    StateRegistration,
};
use crate::repositories::securities_exemption::SecuritiesExemptionRepository;
use chrono::Utc;
use rust_decimal::Decimal;
use serde_json::json;
use uuid::Uuid;

/// Service for managing securities exemptions
pub struct SecuritiesExemptionService {
    repository: SecuritiesExemptionRepository,
    edgar_client: Option<EdgarClient>,
}

impl SecuritiesExemptionService {
    pub fn new(repository: SecuritiesExemptionRepository) -> Self {
        Self { 
            repository,
            edgar_client: None,
        }
    }

    /// Create service with EDGAR client integration
    pub fn with_edgar_client(repository: SecuritiesExemptionRepository, edgar_client: EdgarClient) -> Self {
        Self {
            repository,
            edgar_client: Some(edgar_client),
        }
    }

    /// Create service with EDGAR client from environment
    pub fn with_edgar_from_env(repository: SecuritiesExemptionRepository) -> Result<Self, AppError> {
        let edgar_client = EdgarClient::from_env()?;
        Ok(Self {
            repository,
            edgar_client: Some(edgar_client),
        })
    }

    /// Create a new securities exemption for an asset
    /// 
    /// Requirements: 1.1, 1.2, 1.3, 1.4, 1.5, 1.6, 1.7
    pub async fn create_exemption(
        &self,
        request: CreateExemptionRequest,
    ) -> Result<ExemptionResponse, AppError> {
        // Validate exemption type and get configuration
        let exemption_type_str = request.exemption_type.to_string();
        let max_offering_amount = request.max_offering_amount;
        let accredited_only = request.exemption_type.requires_accredited_only();

        // Validate offering amount against exemption limits
        let exemption_limit = request.exemption_type.max_offering_amount();
        if max_offering_amount > exemption_limit && exemption_limit != Decimal::MAX {
            return Err(AppError::ValidationError(format!(
                "Offering amount ${} exceeds {} limit of ${}",
                max_offering_amount, exemption_type_str, exemption_limit
            )));
        }

        // Build exemption rules
        let exemption_rules = json!({
            "exemption_type": exemption_type_str,
            "max_offering_amount": max_offering_amount,
            "accredited_only": accredited_only,
            "non_accredited_limit": request.exemption_type.non_accredited_limit(),
            "requires_form_d": matches!(
                request.exemption_type,
                ExemptionType::RegD506B | ExemptionType::RegD506C
            ),
            "requires_offering_circular": matches!(
                request.exemption_type,
                ExemptionType::RegATier1 | ExemptionType::RegATier2
            ),
            "requires_form_c": matches!(request.exemption_type, ExemptionType::RegCF),
        });

        // Build state registrations JSON
        let state_registrations = if !request.state_registrations.is_empty() {
            let mut state_map = serde_json::Map::new();
            for state_code in &request.state_registrations {
                state_map.insert(
                    state_code.clone(),
                    json!({
                        "status": "REQUIRED",
                        "required_at": Utc::now(),
                    }),
                );
            }
            Some(serde_json::Value::Object(state_map))
        } else {
            None
        };

        // Create exemption in database
        let exemption = self
            .repository
            .create(
                request.asset_id,
                &exemption_type_str,
                max_offering_amount,
                state_registrations,
                accredited_only,
                Some(exemption_rules),
            )
            .await?;

        // Return response
        Ok(ExemptionResponse {
            exemption_id: exemption.id,
            asset_id: exemption.asset_id,
            exemption_type: exemption.exemption_type,
            status: exemption.status,
            max_offering_amount: exemption.max_offering_amount,
            current_offering_amount: exemption.current_offering_amount,
        })
    }

    /// Generate Form D filing data for Reg D exemptions
    /// 
    /// Requirements: 1.7
    pub async fn generate_form_d(
        &self,
        exemption_id: Uuid,
        issuer_name: String,
        issuer_address: String,
        issuer_phone: String,
        issuer_jurisdiction: String,
        issuer_ein: String,
        industry_group: String,
        revenue_range: Option<String>,
    ) -> Result<FormDFilingData, AppError> {
        // Get exemption
        let exemption = self
            .repository
            .get_by_id(exemption_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Exemption not found".to_string()))?;

        // Validate this is a Reg D exemption
        if !exemption.exemption_type.starts_with("REG_D") {
            return Err(AppError::ValidationError(
                "Form D is only required for Regulation D exemptions".to_string(),
            ));
        }

        // Get total offering amount
        let total_amount_sold = self
            .repository
            .get_total_offering_amount(exemption_id)
            .await?;

        let total_remaining = exemption.max_offering_amount - total_amount_sold;

        // Determine federal exemptions
        let federal_exemptions = match exemption.exemption_type.as_str() {
            "REG_D_506B" => vec!["Rule 506(b)".to_string()],
            "REG_D_506C" => vec!["Rule 506(c)".to_string()],
            _ => vec![],
        };

        // Get state exemptions from state_filing_status
        let state_exemptions = if let Some(state_status) = &exemption.state_filing_status {
            state_status
                .as_object()
                .map(|obj| {
                    obj.keys()
                        .map(|state| format!("{} - Notice Filing", state))
                        .collect()
                })
                .unwrap_or_default()
        } else {
            vec![]
        };

        Ok(FormDFilingData {
            issuer_name,
            issuer_address,
            issuer_phone,
            issuer_jurisdiction,
            issuer_ein,
            offering_type: exemption.exemption_type.clone(),
            total_offering_amount: exemption.max_offering_amount,
            total_amount_sold,
            total_remaining,
            industry_group,
            revenue_range,
            federal_exemptions,
            state_exemptions,
        })
    }

    /// Record an offering amount for an investment
    /// 
    /// Requirements: 1.9
    pub async fn record_offering_amount(
        &self,
        exemption_id: Uuid,
        investor_id: Uuid,
        amount: Decimal,
        transaction_id: Option<Uuid>,
    ) -> Result<(), AppError> {
        // Validate amount is positive
        if amount <= Decimal::ZERO {
            return Err(AppError::ValidationError(
                "Investment amount must be positive".to_string(),
            ));
        }

        // Check if exemption can accept this investment
        let can_accept = self
            .repository
            .can_accept_investment(exemption_id, amount)
            .await?;

        if !can_accept {
            return Err(AppError::ValidationError(
                "Investment would exceed offering limit or exemption is not active".to_string(),
            ));
        }

        // Record the offering amount
        self.repository
            .record_offering_amount(exemption_id, investor_id, amount, Utc::now(), transaction_id)
            .await?;

        Ok(())
    }

    /// Check if an exemption can accept an investment amount
    /// 
    /// Requirements: 1.9
    pub async fn can_accept_investment(
        &self,
        exemption_id: Uuid,
        amount: Decimal,
    ) -> Result<bool, AppError> {
        // Get exemption
        let exemption = self
            .repository
            .get_by_id(exemption_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Exemption not found".to_string()))?;

        // Check if exemption is active
        if !exemption.is_active() {
            return Ok(false);
        }

        // Check if amount would exceed limit
        let can_accept = exemption.can_accept_investment(amount);

        Ok(can_accept)
    }

    /// Get required state registrations for an exemption
    /// 
    /// Requirements: 1.10, 1.11
    pub async fn get_required_state_registrations(
        &self,
        exemption_id: Uuid,
    ) -> Result<Vec<StateRegistration>, AppError> {
        // Get exemption
        let exemption = self
            .repository
            .get_by_id(exemption_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Exemption not found".to_string()))?;

        let mut registrations = Vec::new();

        // Parse state_registrations if present
        if let Some(state_status) = &exemption.state_registrations {
            if let Some(state_obj) = state_status.as_object() {
                for (state_code, _) in state_obj {
                    // Determine registration requirements based on exemption type
                    let (registration_type, filing_fee, required_docs) =
                        self.get_state_requirements(&exemption.exemption_type, state_code);

                    registrations.push(StateRegistration {
                        state_code: state_code.clone(),
                        registration_type,
                        filing_fee,
                        required_documents: required_docs,
                        deadline: None, // Would be calculated based on offering start date
                        status: "REQUIRED".to_string(),
                    });
                }
            }
        }

        Ok(registrations)
    }

    /// File Form D with SEC EDGAR
    /// 
    /// Requirements: 1.8
    /// 
    /// This method submits the Form D filing data to SEC EDGAR and updates
    /// the exemption record with the filing ID and confirmation.
    pub async fn file_form_d(
        &self,
        exemption_id: Uuid,
        filing_data: FormDFilingData,
    ) -> Result<String, AppError> {
        // Ensure EDGAR client is configured
        let edgar_client = self.edgar_client.as_ref().ok_or_else(|| {
            AppError::InternalError("EDGAR client not configured".to_string())
        })?;

        // Validate this is a Reg D exemption
        let exemption = self.get_exemption(exemption_id).await?;
        if !exemption.exemption_type.starts_with("REG_D") {
            return Err(AppError::ValidationError(
                "Form D filing is only required for Regulation D exemptions".to_string(),
            ));
        }

        // Submit Form D to SEC EDGAR
        let accession_number = edgar_client.file_form_d(filing_data).await?;

        // Update exemption with filing information
        let filing_confirmation = json!({
            "accession_number": accession_number,
            "filed_at": Utc::now(),
            "status": "SUBMITTED",
        });

        self.repository
            .update_form_d_filing(
                exemption_id,
                accession_number.as_str(),
                Some(filing_confirmation),
            )
            .await?;

        // Update exemption status to FILED
        self.repository.update_status(exemption_id, "FILED").await?;

        Ok(accession_number)
    }

    /// Check Form D filing status with SEC EDGAR
    /// 
    /// Requirements: 1.8
    /// 
    /// This method checks the status of a previously submitted Form D filing
    /// and updates the exemption record if the status has changed.
    pub async fn check_filing_status(
        &self,
        exemption_id: Uuid,
    ) -> Result<String, AppError> {
        // Ensure EDGAR client is configured
        let edgar_client = self.edgar_client.as_ref().ok_or_else(|| {
            AppError::InternalError("EDGAR client not configured".to_string())
        })?;

        // Get exemption
        let exemption = self.get_exemption(exemption_id).await?;

        // Get EDGAR filing ID
        let accession_number = exemption.edgar_filing_id.ok_or_else(|| {
            AppError::ValidationError("No Form D filing found for this exemption".to_string())
        })?;

        // Check status with SEC EDGAR
        let status = edgar_client.check_filing_status(&accession_number).await?;

        // Update filing confirmation with latest status
        let filing_confirmation = json!({
            "accession_number": status.accession_number,
            "status": status.status,
            "filing_date": status.filing_date,
            "acceptance_datetime": status.acceptance_datetime,
            "errors": status.errors,
            "checked_at": Utc::now(),
        });

        self.repository
            .update_form_d_filing(
                exemption_id,
                accession_number.as_str(),
                Some(filing_confirmation),
            )
            .await?;

        // Update exemption status based on EDGAR status
        let new_status = match status.status.as_str() {
            "ACCEPTED" => "ACTIVE",
            "REJECTED" => "SUSPENDED",
            _ => "FILED", // Keep as FILED for PENDING
        };

        if new_status != exemption.status {
            self.repository.update_status(exemption_id, new_status).await?;
        }

        Ok(status.status)
    }

    /// Get exemption by ID
    pub async fn get_exemption(&self, exemption_id: Uuid) -> Result<SecuritiesExemption, AppError> {
        self.repository
            .get_by_id(exemption_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Exemption not found".to_string()))
    }

    /// Get exemption by asset ID
    pub async fn get_exemption_by_asset(
        &self,
        asset_id: Uuid,
    ) -> Result<Option<SecuritiesExemption>, AppError> {
        self.repository.get_by_asset_id(asset_id).await
    }

    /// Update exemption status
    pub async fn update_status(
        &self,
        exemption_id: Uuid,
        status: &str,
    ) -> Result<SecuritiesExemption, AppError> {
        // Validate status
        let valid_statuses = ["DRAFT", "FILED", "ACTIVE", "CLOSED", "SUSPENDED"];
        if !valid_statuses.contains(&status) {
            return Err(AppError::ValidationError(format!(
                "Invalid status: {}. Must be one of: {}",
                status,
                valid_statuses.join(", ")
            )));
        }

        self.repository.update_status(exemption_id, status).await
    }

    /// Get total offering amount for an exemption
    pub async fn get_total_offering_amount(
        &self,
        exemption_id: Uuid,
    ) -> Result<Decimal, AppError> {
        self.repository
            .get_total_offering_amount(exemption_id)
            .await
    }

    /// Get remaining offering capacity
    pub async fn get_remaining_capacity(&self, exemption_id: Uuid) -> Result<Decimal, AppError> {
        let exemption = self.get_exemption(exemption_id).await?;
        Ok(exemption.remaining_offering_amount())
    }

    /// Get exemptions approaching their limit
    pub async fn get_exemptions_approaching_limit(
        &self,
        threshold_percentage: Decimal,
    ) -> Result<Vec<SecuritiesExemption>, AppError> {
        self.repository
            .get_exemptions_approaching_limit(threshold_percentage)
            .await
    }

    /// Helper: Get state-specific requirements
    fn get_state_requirements(
        &self,
        exemption_type: &str,
        _state_code: &str,
    ) -> (String, Option<Decimal>, Vec<String>) {
        // This is a simplified version. In production, this would query a database
        // of state-specific requirements or use a third-party service.
        
        match exemption_type {
            "REG_D_506B" | "REG_D_506C" => {
                // Most states require notice filing for Reg D
                (
                    "NOTICE_FILING".to_string(),
                    Some(Decimal::from(500)), // Typical notice filing fee
                    vec![
                        "Form D".to_string(),
                        "State Notice Filing Form".to_string(),
                        "Consent to Service of Process".to_string(),
                    ],
                )
            }
            "REG_A_TIER_1" | "REG_A_TIER_2" => {
                // Reg A Tier 2 is federally covered, but Tier 1 may require state registration
                if exemption_type == "REG_A_TIER_1" {
                    (
                        "REGISTRATION".to_string(),
                        Some(Decimal::from(1000)),
                        vec![
                            "Offering Circular".to_string(),
                            "State Registration Form".to_string(),
                            "Financial Statements".to_string(),
                        ],
                    )
                } else {
                    (
                        "NOTICE_FILING".to_string(),
                        Some(Decimal::from(500)),
                        vec!["Offering Circular".to_string(), "Notice Filing Form".to_string()],
                    )
                }
            }
            "REG_CF" => {
                // Reg CF is federally covered, minimal state requirements
                (
                    "EXEMPTION".to_string(),
                    None,
                    vec!["Form C".to_string()],
                )
            }
            _ => (
                "UNKNOWN".to_string(),
                None,
                vec![],
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    // Unit tests will be added in a separate test file
    // These tests require database mocking or integration testing
}
