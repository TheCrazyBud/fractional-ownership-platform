use crate::clients::irs_fire::IRSFIREClient;
use crate::error::AppError;
use crate::models::tax::{
    Form1099B, Form1099Div, ScheduleK1, SecuritiesSaleDetail, TaxCorrections, TaxDocument,
    TaxDocumentStatus, TaxDocumentType,
};
use crate::models::user::User;
use crate::repositories::tax::TaxRepository;
use crate::repositories::user::UserRepository;
use chrono::Utc;
use rust_decimal::Decimal;
use std::sync::Arc;
use uuid::Uuid;

pub struct TaxReportingService {
    tax_repository: Arc<TaxRepository>,
    user_repository: Arc<UserRepository>,
    irs_fire_client: Arc<IRSFIREClient>,
    platform_tin: String,
    platform_name: String,
}

impl TaxReportingService {
    pub fn new(
        tax_repository: Arc<TaxRepository>,
        user_repository: Arc<UserRepository>,
        irs_fire_client: Arc<IRSFIREClient>,
        platform_tin: String,
        platform_name: String,
    ) -> Self {
        Self {
            tax_repository,
            user_repository,
            irs_fire_client,
            platform_tin,
            platform_name,
        }
    }

    /// Generate Form 1099-DIV for dividend distributions
    pub async fn generate_1099_div(
        &self,
        user_id: Uuid,
        tax_year: i32,
    ) -> Result<TaxDocument, AppError> {
        // Get user information
        let user = self.user_repository.get_user(user_id).await?;

        // Get dividend distributions for the year
        let distributions = self
            .tax_repository
            .get_user_dividends(user_id, tax_year)
            .await?;

        if distributions.is_empty() {
            return Err(AppError::BadRequest(
                "No dividend distributions found for this user and tax year".to_string(),
            ));
        }

        // Calculate totals by distribution type
        let mut ordinary_dividends = Decimal::ZERO;
        let mut qualified_dividends = Decimal::ZERO;
        let mut capital_gains = Decimal::ZERO;

        for dist in &distributions {
            match dist.distribution_type.as_str() {
                "ORDINARY" => ordinary_dividends += dist.amount,
                "QUALIFIED" => qualified_dividends += dist.amount,
                "CAPITAL_GAIN" => capital_gains += dist.amount,
                _ => {}
            }
        }

        // Create Form 1099-DIV
        let form = Form1099Div {
            payer_tin: self.platform_tin.clone(),
            payer_name: self.platform_name.clone(),
            recipient_tin: user.tax_id.clone().unwrap_or_default(),
            recipient_name: format!("{} {}", 
                user.first_name.as_deref().unwrap_or(""), 
                user.last_name.as_deref().unwrap_or("")
            ),
            recipient_address: self.format_user_address(&user),
            ordinary_dividends,
            qualified_dividends,
            total_capital_gain: capital_gains,
            tax_year,
        };

        // Store in database
        let document_data = serde_json::to_value(&form)
            .map_err(|e| AppError::InternalServerError(format!("Failed to serialize form: {}", e)))?;

        let tax_doc = self
            .tax_repository
            .create_tax_document(
                user_id,
                tax_year,
                TaxDocumentType::Form1099Div.as_str(),
                document_data,
            )
            .await?;

        Ok(tax_doc)
    }

    /// Generate Schedule K-1 for pass-through income
    pub async fn generate_k1(
        &self,
        user_id: Uuid,
        spv_id: Uuid,
        tax_year: i32,
    ) -> Result<TaxDocument, AppError> {
        // Get user information
        let user = self.user_repository.get_user(user_id).await?;

        // TODO: Get SPV information and partner share
        // For now, using placeholder values
        let partner_share_percentage = Decimal::new(10, 2); // 10%

        // TODO: Calculate income allocations from SPV
        let ordinary_income = Decimal::ZERO;
        let rental_income = Decimal::ZERO;
        let interest_income = Decimal::ZERO;

        // Create Schedule K-1
        let form = ScheduleK1 {
            partnership_tin: self.platform_tin.clone(),
            partnership_name: format!("SPV {}", spv_id),
            partner_tin: user.tax_id.clone().unwrap_or_default(),
            partner_name: format!("{} {}", 
                user.first_name.as_deref().unwrap_or(""), 
                user.last_name.as_deref().unwrap_or("")
            ),
            partner_address: self.format_user_address(&user),
            partner_share_percentage,
            ordinary_income,
            rental_income,
            interest_income,
            tax_year,
        };

        // Store in database
        let document_data = serde_json::to_value(&form)
            .map_err(|e| AppError::InternalServerError(format!("Failed to serialize form: {}", e)))?;

        let tax_doc = self
            .tax_repository
            .create_tax_document(
                user_id,
                tax_year,
                TaxDocumentType::ScheduleK1.as_str(),
                document_data,
            )
            .await?;

        Ok(tax_doc)
    }

    /// Generate Form 1099-B for securities sales
    pub async fn generate_1099_b(
        &self,
        user_id: Uuid,
        tax_year: i32,
    ) -> Result<TaxDocument, AppError> {
        // Get user information
        let user = self.user_repository.get_user(user_id).await?;

        // Get securities sales for the year
        let sales = self.tax_repository.get_user_sales(user_id, tax_year).await?;

        if sales.is_empty() {
            return Err(AppError::BadRequest(
                "No securities sales found for this user and tax year".to_string(),
            ));
        }

        // Convert sales to detail format
        let sale_details: Vec<SecuritiesSaleDetail> = sales
            .into_iter()
            .map(|sale| SecuritiesSaleDetail {
                description: format!("Asset {}", sale.asset_id),
                date_acquired: sale.sale_date, // TODO: Get actual acquisition date
                date_sold: sale.sale_date,
                proceeds: sale.sale_price,
                cost_basis: sale.cost_basis,
                gain_loss: sale.gain_loss,
                short_term: sale.holding_period == "SHORT_TERM",
            })
            .collect();

        // Create Form 1099-B
        let form = Form1099B {
            payer_tin: self.platform_tin.clone(),
            payer_name: self.platform_name.clone(),
            recipient_tin: user.tax_id.clone().unwrap_or_default(),
            recipient_name: format!("{} {}", 
                user.first_name.as_deref().unwrap_or(""), 
                user.last_name.as_deref().unwrap_or("")
            ),
            recipient_address: self.format_user_address(&user),
            sales: sale_details,
            tax_year,
        };

        // Store in database
        let document_data = serde_json::to_value(&form)
            .map_err(|e| AppError::InternalServerError(format!("Failed to serialize form: {}", e)))?;

        let tax_doc = self
            .tax_repository
            .create_tax_document(
                user_id,
                tax_year,
                TaxDocumentType::Form1099B.as_str(),
                document_data,
            )
            .await?;

        Ok(tax_doc)
    }

    /// File tax documents with IRS
    pub async fn file_with_irs(
        &self,
        document_ids: Vec<Uuid>,
    ) -> Result<Vec<String>, AppError> {
        let mut filing_ids = Vec::new();

        // Group documents by type
        let mut div_forms = Vec::new();
        let mut k1_forms = Vec::new();
        let mut b_forms = Vec::new();

        // Clone document_ids for later use
        let doc_ids_clone = document_ids.clone();

        for doc_id in document_ids {
            let doc = self.tax_repository.get_tax_document(doc_id).await?;

            match doc.document_type.as_str() {
                "1099_DIV" => {
                    let form: Form1099Div = serde_json::from_value(doc.document_data)
                        .map_err(|e| AppError::InternalServerError(format!("Failed to parse form: {}", e)))?;
                    div_forms.push(form);
                }
                "K1" => {
                    let form: ScheduleK1 = serde_json::from_value(doc.document_data)
                        .map_err(|e| AppError::InternalServerError(format!("Failed to parse form: {}", e)))?;
                    k1_forms.push(form);
                }
                "1099_B" => {
                    let form: Form1099B = serde_json::from_value(doc.document_data)
                        .map_err(|e| AppError::InternalServerError(format!("Failed to parse form: {}", e)))?;
                    b_forms.push(form);
                }
                _ => {}
            }
        }

        // Submit batches to IRS
        if !div_forms.is_empty() {
            let response = self.irs_fire_client.submit_1099_div_batch(div_forms).await?;
            filing_ids.push(response.submission_id.clone());

            // Update document status
            for doc_id in &doc_ids_clone {
                let doc = self.tax_repository.get_tax_document(*doc_id).await?;
                if doc.document_type == "1099_DIV" {
                    self.tax_repository
                        .update_tax_document_filed(*doc_id, &response.submission_id)
                        .await?;
                }
            }
        }

        if !k1_forms.is_empty() {
            let response = self.irs_fire_client.submit_k1_batch(k1_forms).await?;
            filing_ids.push(response.submission_id.clone());

            for doc_id in &doc_ids_clone {
                let doc = self.tax_repository.get_tax_document(*doc_id).await?;
                if doc.document_type == "K1" {
                    self.tax_repository
                        .update_tax_document_filed(*doc_id, &response.submission_id)
                        .await?;
                }
            }
        }

        if !b_forms.is_empty() {
            let response = self.irs_fire_client.submit_1099_b_batch(b_forms).await?;
            filing_ids.push(response.submission_id.clone());

            for doc_id in &doc_ids_clone {
                let doc = self.tax_repository.get_tax_document(*doc_id).await?;
                if doc.document_type == "1099_B" {
                    self.tax_repository
                        .update_tax_document_filed(*doc_id, &response.submission_id)
                        .await?;
                }
            }
        }

        Ok(filing_ids)
    }

    /// Deliver tax documents to investors
    pub async fn deliver_tax_documents(&self, tax_year: i32) -> Result<u64, AppError> {
        let documents = self
            .tax_repository
            .get_documents_by_status(TaxDocumentStatus::Filed.as_str(), tax_year)
            .await?;

        let mut delivered_count = 0u64;

        for doc in documents {
            // TODO: Send email notification with PDF attachment
            // For now, just update status
            self.tax_repository
                .update_tax_document_delivered(doc.id)
                .await?;

            delivered_count += 1;
        }

        Ok(delivered_count)
    }

    /// Generate corrected form
    pub async fn generate_corrected_form(
        &self,
        original_document_id: Uuid,
        corrections: TaxCorrections,
    ) -> Result<TaxDocument, AppError> {
        let original = self
            .tax_repository
            .get_tax_document(original_document_id)
            .await?;

        // Apply corrections to document data
        let mut corrected_data = original.document_data.clone();
        if let Some(obj) = corrected_data.as_object_mut() {
            if let Some(fields) = corrections.corrected_fields.as_object() {
                for (key, value) in fields {
                    obj.insert(key.clone(), value.clone());
                }
            }
            obj.insert("corrected".to_string(), serde_json::json!(true));
            obj.insert(
                "correction_reason".to_string(),
                serde_json::json!(corrections.reason),
            );
        }

        // Create new corrected document
        let corrected_doc = self
            .tax_repository
            .create_tax_document(
                original.user_id,
                original.tax_year,
                &original.document_type,
                corrected_data,
            )
            .await?;

        Ok(corrected_doc)
    }

    /// Bulk generate all tax documents for year
    pub async fn generate_all_tax_documents(
        &self,
        tax_year: i32,
    ) -> Result<Vec<TaxDocument>, AppError> {
        let mut generated_docs = Vec::new();

        // Get all users with tax activity
        let user_ids = self
            .tax_repository
            .get_all_users_with_tax_activity(tax_year)
            .await?;

        for user_id in user_ids {
            // Try to generate 1099-DIV
            if let Ok(doc) = self.generate_1099_div(user_id, tax_year).await {
                generated_docs.push(doc);
            }

            // Try to generate 1099-B
            if let Ok(doc) = self.generate_1099_b(user_id, tax_year).await {
                generated_docs.push(doc);
            }

            // TODO: Generate K-1 forms for SPV members
        }

        Ok(generated_docs)
    }

    // Helper methods
    fn format_user_address(&self, user: &User) -> String {
        format!(
            "{}, {}, {} {}",
            user.address_line1.clone().unwrap_or_default(),
            user.city.clone().unwrap_or_default(),
            user.state.clone().unwrap_or_default(),
            user.postal_code.clone().unwrap_or_default()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_user_address() {
        // Test will be implemented with mock data
    }
}
