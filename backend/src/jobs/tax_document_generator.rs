use crate::error::AppError;
use crate::services::tax_reporting::TaxReportingService;
use chrono::{Datelike, Utc};
use std::sync::Arc;
use tracing::{error, info, warn};

/// Background job to generate tax documents for all investors
/// Scheduled to run on January 1st of each year
pub struct TaxDocumentGeneratorJob {
    tax_reporting_service: Arc<TaxReportingService>,
}

impl TaxDocumentGeneratorJob {
    pub fn new(tax_reporting_service: Arc<TaxReportingService>) -> Self {
        Self {
            tax_reporting_service,
        }
    }

    /// Execute the tax document generation job
    pub async fn execute(&self) -> Result<(), AppError> {
        info!("Starting tax document generation job");

        let current_year = Utc::now().year();
        let tax_year = current_year - 1; // Generate documents for previous year

        info!("Generating tax documents for tax year {}", tax_year);

        match self
            .tax_reporting_service
            .generate_all_tax_documents(tax_year)
            .await
        {
            Ok(documents) => {
                info!(
                    "Successfully generated {} tax documents for tax year {}",
                    documents.len(),
                    tax_year
                );

                // Collect document IDs for filing
                let document_ids: Vec<_> = documents.iter().map(|d| d.id).collect();

                // File documents with IRS
                info!("Filing {} documents with IRS", document_ids.len());
                match self
                    .tax_reporting_service
                    .file_with_irs(document_ids)
                    .await
                {
                    Ok(filing_ids) => {
                        info!(
                            "Successfully filed documents with IRS. Filing IDs: {:?}",
                            filing_ids
                        );

                        // Deliver documents to investors
                        info!("Delivering tax documents to investors");
                        match self
                            .tax_reporting_service
                            .deliver_tax_documents(tax_year)
                            .await
                        {
                            Ok(delivered_count) => {
                                info!(
                                    "Successfully delivered {} tax documents to investors",
                                    delivered_count
                                );
                            }
                            Err(e) => {
                                error!("Failed to deliver tax documents: {}", e);
                                return Err(e);
                            }
                        }
                    }
                    Err(e) => {
                        error!("Failed to file documents with IRS: {}", e);
                        return Err(e);
                    }
                }
            }
            Err(e) => {
                error!("Failed to generate tax documents: {}", e);
                return Err(e);
            }
        }

        info!("Tax document generation job completed successfully");
        Ok(())
    }

    /// Check if job should run (only on January 1st)
    pub fn should_run(&self) -> bool {
        let now = Utc::now();
        now.month() == 1 && now.day() == 1
    }

    /// Run the job with scheduling check
    pub async fn run_if_scheduled(&self) -> Result<(), AppError> {
        if self.should_run() {
            info!("Tax document generation job is scheduled to run today");
            self.execute().await
        } else {
            info!("Tax document generation job is not scheduled to run today");
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_should_run_logic() {
        // Test will verify the scheduling logic
        // This is a placeholder for actual test implementation
    }
}
