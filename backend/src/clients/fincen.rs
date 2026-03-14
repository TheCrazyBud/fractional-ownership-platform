// FinCEN BSA E-Filing Client
// Integration with Financial Crimes Enforcement Network Bank Secrecy Act E-Filing System
// For Beneficial Ownership Information (BOI) reporting

use crate::error::AppError;
use crate::models::boi::BOIReportData;
use chrono::{DateTime, Utc};
use reqwest::{Client, StatusCode};
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// FinCEN BSA E-Filing Client
/// Handles communication with FinCEN for BOI report submissions
pub struct FinCENClient {
    api_key: String,
    base_url: String,
    http_client: Client,
}

impl FinCENClient {
    /// Create new FinCEN client
    pub fn new(api_key: String, base_url: String) -> Result<Self, AppError> {
        let http_client = Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(|e| AppError::InternalError(format!("Failed to create HTTP client: {}", e)))?;

        Ok(Self {
            api_key,
            base_url,
            http_client,
        })
    }

    /// Submit BOI report to FinCEN
    /// Returns confirmation number on success
    pub async fn submit_boi_report(
        &self,
        report_data: BOIReportData,
    ) -> Result<SubmissionResponse, AppError> {
        let url = format!("{}/api/v1/boi/submit", self.base_url);

        // Convert report data to FinCEN submission format
        let submission = BOISubmission {
            report_type: report_data.report_metadata.report_type.clone(),
            reporting_company: report_data.reporting_company,
            beneficial_owners: report_data.beneficial_owners,
            filer_information: FilerInformation {
                filer_name: report_data.report_metadata.filer_name,
                filer_contact: report_data.report_metadata.filer_contact,
                submission_date: Utc::now(),
            },
        };

        tracing::info!("Submitting BOI report to FinCEN: {}", url);

        let response = self
            .http_client
            .post(&url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&submission)
            .send()
            .await
            .map_err(|e| {
                tracing::error!("FinCEN API request failed: {}", e);
                AppError::ExternalServiceError(format!("FinCEN API request failed: {}", e))
            })?;

        let status = response.status();
        let body = response.text().await.map_err(|e| {
            AppError::ExternalServiceError(format!("Failed to read FinCEN response: {}", e))
        })?;

        match status {
            StatusCode::OK | StatusCode::CREATED => {
                let submission_response: SubmissionResponse =
                    serde_json::from_str(&body).map_err(|e| {
                        tracing::error!("Failed to parse FinCEN response: {}", e);
                        AppError::ExternalServiceError(format!(
                            "Failed to parse FinCEN response: {}",
                            e
                        ))
                    })?;

                tracing::info!(
                    "BOI report submitted successfully. Confirmation: {}",
                    submission_response.confirmation_number
                );

                Ok(submission_response)
            }
            StatusCode::BAD_REQUEST => {
                tracing::error!("FinCEN rejected submission (400): {}", body);
                Err(AppError::ValidationError(format!(
                    "FinCEN rejected submission: {}",
                    body
                )))
            }
            StatusCode::UNAUTHORIZED => {
                tracing::error!("FinCEN authentication failed (401)");
                Err(AppError::ExternalServiceError(
                    "FinCEN authentication failed".to_string(),
                ))
            }
            StatusCode::TOO_MANY_REQUESTS => {
                tracing::warn!("FinCEN rate limit exceeded (429)");
                Err(AppError::ExternalServiceError(
                    "FinCEN rate limit exceeded, please retry later".to_string(),
                ))
            }
            StatusCode::INTERNAL_SERVER_ERROR | StatusCode::SERVICE_UNAVAILABLE => {
                tracing::error!("FinCEN service error ({}): {}", status, body);
                Err(AppError::ExternalServiceError(format!(
                    "FinCEN service temporarily unavailable: {}",
                    status
                )))
            }
            _ => {
                tracing::error!("Unexpected FinCEN response ({}): {}", status, body);
                Err(AppError::ExternalServiceError(format!(
                    "Unexpected FinCEN response: {}",
                    status
                )))
            }
        }
    }

    /// Check submission status
    /// Used to verify if a previously submitted report was accepted
    pub async fn check_submission_status(
        &self,
        confirmation_number: &str,
    ) -> Result<SubmissionStatus, AppError> {
        let url = format!(
            "{}/api/v1/boi/status/{}",
            self.base_url, confirmation_number
        );

        tracing::info!("Checking BOI submission status: {}", confirmation_number);

        let response = self
            .http_client
            .get(&url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .send()
            .await
            .map_err(|e| {
                tracing::error!("FinCEN status check failed: {}", e);
                AppError::ExternalServiceError(format!("FinCEN status check failed: {}", e))
            })?;

        let status = response.status();
        let body = response.text().await.map_err(|e| {
            AppError::ExternalServiceError(format!("Failed to read FinCEN response: {}", e))
        })?;

        match status {
            StatusCode::OK => {
                let submission_status: SubmissionStatus =
                    serde_json::from_str(&body).map_err(|e| {
                        tracing::error!("Failed to parse FinCEN status response: {}", e);
                        AppError::ExternalServiceError(format!(
                            "Failed to parse FinCEN status response: {}",
                            e
                        ))
                    })?;

                tracing::info!(
                    "BOI submission status: {} - {}",
                    confirmation_number,
                    submission_status.status
                );

                Ok(submission_status)
            }
            StatusCode::NOT_FOUND => {
                tracing::warn!("FinCEN submission not found: {}", confirmation_number);
                Err(AppError::NotFound(format!(
                    "Submission not found: {}",
                    confirmation_number
                )))
            }
            _ => {
                tracing::error!("Unexpected FinCEN status response ({}): {}", status, body);
                Err(AppError::ExternalServiceError(format!(
                    "Unexpected FinCEN status response: {}",
                    status
                )))
            }
        }
    }

    /// Validate BOI report data before submission
    /// Performs client-side validation to catch errors early
    pub fn validate_report_data(&self, report_data: &BOIReportData) -> Result<(), AppError> {
        // Validate reporting company
        if report_data.reporting_company.legal_name.is_empty() {
            return Err(AppError::ValidationError(
                "Reporting company legal name is required".to_string(),
            ));
        }

        if report_data.reporting_company.tax_id_number.is_empty() {
            return Err(AppError::ValidationError(
                "Reporting company tax ID is required".to_string(),
            ));
        }

        // Validate beneficial owners
        if report_data.beneficial_owners.is_empty() {
            return Err(AppError::ValidationError(
                "At least one beneficial owner is required".to_string(),
            ));
        }

        for (idx, owner) in report_data.beneficial_owners.iter().enumerate() {
            if owner.full_name.is_empty() {
                return Err(AppError::ValidationError(format!(
                    "Beneficial owner {} full name is required",
                    idx + 1
                )));
            }

            if owner.address.address_line1.is_empty() {
                return Err(AppError::ValidationError(format!(
                    "Beneficial owner {} address is required",
                    idx + 1
                )));
            }

            if owner.identification.id_number.is_empty() {
                return Err(AppError::ValidationError(format!(
                    "Beneficial owner {} identification number is required",
                    idx + 1
                )));
            }

            // Validate ownership or control
            if owner.ownership_percentage.is_none() && !owner.has_substantial_control {
                return Err(AppError::ValidationError(format!(
                    "Beneficial owner {} must have ownership percentage or substantial control",
                    idx + 1
                )));
            }
        }

        Ok(())
    }
}

/// BOI Submission Request
/// Format for submitting BOI reports to FinCEN
#[derive(Debug, Clone, Serialize, Deserialize)]
struct BOISubmission {
    report_type: String,
    reporting_company: crate::models::boi::ReportingCompany,
    beneficial_owners: Vec<crate::models::boi::BeneficialOwnerInfo>,
    filer_information: FilerInformation,
}

/// Filer Information
#[derive(Debug, Clone, Serialize, Deserialize)]
struct FilerInformation {
    filer_name: String,
    filer_contact: String,
    submission_date: DateTime<Utc>,
}

/// Submission Response from FinCEN
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubmissionResponse {
    pub success: bool,
    pub confirmation_number: String,
    pub fincen_id: String,
    pub submission_date: DateTime<Utc>,
    pub message: String,
}

/// Submission Status Response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubmissionStatus {
    pub confirmation_number: String,
    pub status: String, // "PENDING", "ACCEPTED", "REJECTED"
    pub status_date: DateTime<Utc>,
    pub message: Option<String>,
    pub rejection_reason: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::boi::{
        Address, BeneficialOwnerInfo, IdentificationDocument, ReportingCompany, ReportMetadata,
    };
    use chrono::NaiveDate;
    use rust_decimal::Decimal;

    fn create_test_report_data() -> BOIReportData {
        BOIReportData {
            reporting_company: ReportingCompany {
                legal_name: "Test SPV LLC".to_string(),
                alternate_names: vec![],
                tax_id_type: "EIN".to_string(),
                tax_id_number: "12-3456789".to_string(),
                jurisdiction_of_formation: "Delaware".to_string(),
                formation_date: NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
                address: Address {
                    address_line1: "123 Test St".to_string(),
                    address_line2: None,
                    city: "Wilmington".to_string(),
                    state: "DE".to_string(),
                    postal_code: "19801".to_string(),
                    country: "US".to_string(),
                },
            },
            beneficial_owners: vec![BeneficialOwnerInfo {
                full_name: "John Doe".to_string(),
                date_of_birth: NaiveDate::from_ymd_opt(1980, 1, 1).unwrap(),
                address: Address {
                    address_line1: "456 Owner St".to_string(),
                    address_line2: None,
                    city: "New York".to_string(),
                    state: "NY".to_string(),
                    postal_code: "10001".to_string(),
                    country: "US".to_string(),
                },
                identification: IdentificationDocument {
                    id_type: "DRIVERS_LICENSE".to_string(),
                    id_number: "D1234567".to_string(),
                    issuing_jurisdiction: "New York".to_string(),
                    document_image_url: None,
                },
                ownership_percentage: Some(Decimal::from(30)),
                has_substantial_control: false,
                control_description: None,
            }],
            report_metadata: ReportMetadata {
                report_type: "INITIAL".to_string(),
                filing_date: Utc::now(),
                filer_name: "Platform Admin".to_string(),
                filer_contact: "admin@platform.com".to_string(),
            },
        }
    }

    #[test]
    fn test_validate_report_data_success() {
        let client = FinCENClient::new(
            "test_key".to_string(),
            "https://test.fincen.gov".to_string(),
        )
        .unwrap();

        let report_data = create_test_report_data();
        let result = client.validate_report_data(&report_data);

        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_report_data_missing_company_name() {
        let client = FinCENClient::new(
            "test_key".to_string(),
            "https://test.fincen.gov".to_string(),
        )
        .unwrap();

        let mut report_data = create_test_report_data();
        report_data.reporting_company.legal_name = String::new();

        let result = client.validate_report_data(&report_data);

        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("legal name is required"));
    }

    #[test]
    fn test_validate_report_data_no_beneficial_owners() {
        let client = FinCENClient::new(
            "test_key".to_string(),
            "https://test.fincen.gov".to_string(),
        )
        .unwrap();

        let mut report_data = create_test_report_data();
        report_data.beneficial_owners.clear();

        let result = client.validate_report_data(&report_data);

        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("At least one beneficial owner"));
    }

    #[test]
    fn test_validate_report_data_missing_owner_name() {
        let client = FinCENClient::new(
            "test_key".to_string(),
            "https://test.fincen.gov".to_string(),
        )
        .unwrap();

        let mut report_data = create_test_report_data();
        report_data.beneficial_owners[0].full_name = String::new();

        let result = client.validate_report_data(&report_data);

        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("full name"));
    }

    #[tokio::test]
    #[ignore] // Requires mock server or actual FinCEN credentials
    async fn test_submit_boi_report() {
        // Test implementation would go here with mock server
    }

    #[tokio::test]
    #[ignore] // Requires mock server or actual FinCEN credentials
    async fn test_check_submission_status() {
        // Test implementation would go here with mock server
    }
}

