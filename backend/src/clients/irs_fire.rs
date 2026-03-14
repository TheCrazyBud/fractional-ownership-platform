use crate::error::AppError;
use crate::models::tax::{Form1099B, Form1099Div, ScheduleK1};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub struct IRSFIREClient {
    tin: String,
    transmitter_control_code: String,
    base_url: String,
    http_client: reqwest::Client,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SubmissionResponse {
    pub submission_id: String,
    pub status: String,
    pub message: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SubmissionStatus {
    pub submission_id: String,
    pub status: String,
    pub accepted_count: u32,
    pub rejected_count: u32,
    pub errors: Vec<String>,
}

#[derive(Debug, Serialize)]
struct Form1099Batch {
    transmitter_tin: String,
    transmitter_control_code: String,
    tax_year: i32,
    forms: Vec<serde_json::Value>,
}

impl IRSFIREClient {
    pub fn new(tin: String, transmitter_control_code: String, base_url: String) -> Self {
        Self {
            tin,
            transmitter_control_code,
            base_url,
            http_client: reqwest::Client::new(),
        }
    }

    pub async fn submit_1099_div_batch(
        &self,
        forms: Vec<Form1099Div>,
    ) -> Result<SubmissionResponse, AppError> {
        if forms.is_empty() {
            return Err(AppError::BadRequest("No forms to submit".to_string()));
        }

        let tax_year = forms[0].tax_year;
        let forms_json: Vec<serde_json::Value> = forms
            .into_iter()
            .map(|f| serde_json::to_value(f).unwrap())
            .collect();

        let batch = Form1099Batch {
            transmitter_tin: self.tin.clone(),
            transmitter_control_code: self.transmitter_control_code.clone(),
            tax_year,
            forms: forms_json,
        };

        let response = self
            .http_client
            .post(&format!("{}/submit/1099-div", self.base_url))
            .json(&batch)
            .send()
            .await
            .map_err(|e| AppError::ExternalServiceError(format!("IRS FIRE request failed: {}", e)))?;

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            return Err(AppError::ExternalServiceError(format!(
                "IRS FIRE submission failed: {}",
                error_text
            )));
        }

        let submission = response
            .json::<SubmissionResponse>()
            .await
            .map_err(|e| AppError::ExternalServiceError(format!("Failed to parse IRS response: {}", e)))?;

        Ok(submission)
    }

    pub async fn submit_k1_batch(
        &self,
        forms: Vec<ScheduleK1>,
    ) -> Result<SubmissionResponse, AppError> {
        if forms.is_empty() {
            return Err(AppError::BadRequest("No forms to submit".to_string()));
        }

        let tax_year = forms[0].tax_year;
        let forms_json: Vec<serde_json::Value> = forms
            .into_iter()
            .map(|f| serde_json::to_value(f).unwrap())
            .collect();

        let batch = Form1099Batch {
            transmitter_tin: self.tin.clone(),
            transmitter_control_code: self.transmitter_control_code.clone(),
            tax_year,
            forms: forms_json,
        };

        let response = self
            .http_client
            .post(&format!("{}/submit/k1", self.base_url))
            .json(&batch)
            .send()
            .await
            .map_err(|e| AppError::ExternalServiceError(format!("IRS FIRE request failed: {}", e)))?;

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            return Err(AppError::ExternalServiceError(format!(
                "IRS FIRE submission failed: {}",
                error_text
            )));
        }

        let submission = response
            .json::<SubmissionResponse>()
            .await
            .map_err(|e| AppError::ExternalServiceError(format!("Failed to parse IRS response: {}", e)))?;

        Ok(submission)
    }

    pub async fn submit_1099_b_batch(
        &self,
        forms: Vec<Form1099B>,
    ) -> Result<SubmissionResponse, AppError> {
        if forms.is_empty() {
            return Err(AppError::BadRequest("No forms to submit".to_string()));
        }

        let tax_year = forms[0].tax_year;
        let forms_json: Vec<serde_json::Value> = forms
            .into_iter()
            .map(|f| serde_json::to_value(f).unwrap())
            .collect();

        let batch = Form1099Batch {
            transmitter_tin: self.tin.clone(),
            transmitter_control_code: self.transmitter_control_code.clone(),
            tax_year,
            forms: forms_json,
        };

        let response = self
            .http_client
            .post(&format!("{}/submit/1099-b", self.base_url))
            .json(&batch)
            .send()
            .await
            .map_err(|e| AppError::ExternalServiceError(format!("IRS FIRE request failed: {}", e)))?;

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            return Err(AppError::ExternalServiceError(format!(
                "IRS FIRE submission failed: {}",
                error_text
            )));
        }

        let submission = response
            .json::<SubmissionResponse>()
            .await
            .map_err(|e| AppError::ExternalServiceError(format!("Failed to parse IRS response: {}", e)))?;

        Ok(submission)
    }

    pub async fn check_submission_status(
        &self,
        submission_id: &str,
    ) -> Result<SubmissionStatus, AppError> {
        let response = self
            .http_client
            .get(&format!("{}/status/{}", self.base_url, submission_id))
            .send()
            .await
            .map_err(|e| AppError::ExternalServiceError(format!("IRS FIRE request failed: {}", e)))?;

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            return Err(AppError::ExternalServiceError(format!(
                "IRS FIRE status check failed: {}",
                error_text
            )));
        }

        let status = response
            .json::<SubmissionStatus>()
            .await
            .map_err(|e| AppError::ExternalServiceError(format!("Failed to parse IRS response: {}", e)))?;

        Ok(status)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_irs_fire_client_creation() {
        let client = IRSFIREClient::new(
            "123456789".to_string(),
            "TCC12345".to_string(),
            "https://fire.irs.gov/api".to_string(),
        );

        assert_eq!(client.tin, "123456789");
        assert_eq!(client.transmitter_control_code, "TCC12345");
    }
}
