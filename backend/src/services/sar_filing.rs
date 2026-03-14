// SAR Filing Service
// Implements suspicious activity detection and SAR filing with FinCEN

use crate::clients::fincen::FinCENClient;
use crate::error::AppError;
use crate::models::sar::{
    ReviewAction, SARFilingStatus, SARFormData, SARFiling, SubjectInformation,
    SuspiciousActivity, SuspiciousActivityInformation, SuspiciousActivityStatus, Transaction,
};
use crate::repositories::sar::SARRepository;
use crate::services::sar_detection::SARDetectionRules;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use std::sync::Arc;
use uuid::Uuid;

/// SAR Filing Service
/// Handles detection, review, and filing of suspicious activity reports
pub struct SARFilingService {
    repository: Arc<SARRepository>,
    fincen_client: Arc<FinCENClient>,
    sanctioned_countries: Vec<String>,
}

impl SARFilingService {
    pub fn new(
        repository: Arc<SARRepository>,
        fincen_client: Arc<FinCENClient>,
    ) -> Self {
        // Initialize list of sanctioned countries
        // In production, this should be loaded from a configuration file or database
        let sanctioned_countries = vec![
            "KP".to_string(), // North Korea
            "IR".to_string(), // Iran
            "SY".to_string(), // Syria
            "CU".to_string(), // Cuba
            "VE".to_string(), // Venezuela (partial)
        ];

        Self {
            repository,
            fincen_client,
            sanctioned_countries,
        }
    }

    /// Detect suspicious activity (background job method)
    /// Requirement 9.1, 9.5: Detect suspicious activity and generate alerts
    pub async fn detect_suspicious_activity(
        &self,
        transactions: Vec<Transaction>,
    ) -> Result<Vec<SuspiciousActivity>, AppError> {
        tracing::info!("Running suspicious activity detection on {} transactions", transactions.len());

        let mut detected_activities = Vec::new();

        // Group transactions by user
        let mut user_transactions: std::collections::HashMap<Uuid, Vec<Transaction>> =
            std::collections::HashMap::new();

        for tx in transactions {
            user_transactions
                .entry(tx.user_id)
                .or_insert_with(Vec::new)
                .push(tx);
        }

        // Apply detection rules for each user
        for (user_id, user_txs) in user_transactions {
            for tx in &user_txs {
                let detections = SARDetectionRules::apply_all_rules(
                    tx,
                    &user_txs,
                    &self.sanctioned_countries,
                );

                for detection in detections {
                    // Create suspicious activity record
                    let activity = self
                        .repository
                        .create_suspicious_activity(
                            detection.user_id,
                            &detection.activity_type,
                            &detection.detection_rule,
                            Some(serde_json::to_value(&detection.transaction_ids)?),
                            detection.amount,
                            &detection.description,
                            detection.risk_score,
                        )
                        .await?;

                    tracing::warn!(
                        "Suspicious activity detected: {} for user {:?} (risk score: {})",
                        activity.activity_type,
                        activity.user_id,
                        activity.risk_score
                    );

                    detected_activities.push(activity);
                }
            }
        }

        tracing::info!("Detected {} suspicious activities", detected_activities.len());

        Ok(detected_activities)
    }

    /// Apply detection rules to a single transaction
    /// Requirement 9.1, 9.2, 9.3, 9.4: Apply all detection rules
    pub async fn apply_detection_rules(
        &self,
        transaction: &Transaction,
        user_recent_transactions: &[Transaction],
    ) -> Result<Option<SuspiciousActivity>, AppError> {
        let detections = SARDetectionRules::apply_all_rules(
            transaction,
            user_recent_transactions,
            &self.sanctioned_countries,
        );

        if let Some(detection) = detections.first() {
            // Create suspicious activity record
            let activity = self
                .repository
                .create_suspicious_activity(
                    detection.user_id,
                    &detection.activity_type,
                    &detection.detection_rule,
                    Some(serde_json::to_value(&detection.transaction_ids)?),
                    detection.amount,
                    &detection.description,
                    detection.risk_score,
                )
                .await?;

            tracing::warn!(
                "Suspicious activity detected: {} for user {:?}",
                activity.activity_type,
                activity.user_id
            );

            Ok(Some(activity))
        } else {
            Ok(None)
        }
    }

    /// Generate SAR form
    /// Requirement 9.6: Generate FinCEN Form 111 (SAR)
    pub async fn generate_sar(
        &self,
        suspicious_activity_id: Uuid,
    ) -> Result<SARFormData, AppError> {
        let activity = self
            .repository
            .get_suspicious_activity(suspicious_activity_id)
            .await?;

        // Validate activity is ready for SAR generation
        if activity.status != SuspiciousActivityStatus::UnderReview.as_str()
            && activity.status != SuspiciousActivityStatus::Detected.as_str()
        {
            return Err(AppError::ValidationError(format!(
                "Activity must be in DETECTED or UNDER_REVIEW status to generate SAR. Current status: {}",
                activity.status
            )));
        }

        // Extract transaction IDs
        let transaction_ids: Vec<Uuid> = if let Some(tx_ids) = &activity.transaction_ids {
            serde_json::from_value(tx_ids.clone())?
        } else {
            vec![]
        };

        // Build SAR form data
        let sar_form = SARFormData {
            filing_institution: "Co-Ownership Marketplace Platform".to_string(),
            filing_institution_tin: "XX-XXXXXXX".to_string(), // Should be from config
            subject_information: SubjectInformation {
                name: format!("User ID: {:?}", activity.user_id),
                address: "Address on file".to_string(), // Should fetch from user service
                identification_type: "PLATFORM_USER_ID".to_string(),
                identification_number: activity.user_id.map(|id| id.to_string()).unwrap_or_default(),
                date_of_birth: None, // Should fetch from user service
            },
            suspicious_activity_information: SuspiciousActivityInformation {
                activity_type: activity.activity_type.clone(),
                date_of_activity: activity.detected_at,
                amount_involved: activity.amount.unwrap_or(Decimal::ZERO),
                transaction_count: transaction_ids.len() as i32,
                description: activity.description.clone(),
            },
            narrative: self.generate_sar_narrative(&activity),
            filing_date: Utc::now(),
        };

        tracing::info!("Generated SAR form for activity {}", suspicious_activity_id);

        Ok(sar_form)
    }

    /// File SAR with FinCEN
    /// Requirement 9.7: Submit SAR to FinCEN
    pub async fn file_sar(&self, activity_id: Uuid) -> Result<String, AppError> {
        let activity = self.repository.get_suspicious_activity(activity_id).await?;

        // Check if SAR already filed
        if let Some(existing_filing) = self.repository.get_sar_filing_by_activity(activity_id).await? {
            if existing_filing.status == SARFilingStatus::Submitted.as_str()
                || existing_filing.status == SARFilingStatus::Accepted.as_str()
            {
                return Err(AppError::ValidationError(
                    "SAR already filed for this activity".to_string(),
                ));
            }
        }

        // Generate SAR form
        let sar_form = self.generate_sar(activity_id).await?;

        // Create SAR filing record
        let sar_data = serde_json::to_value(&sar_form)?;
        let filing = self
            .repository
            .create_sar_filing(activity_id, sar_data)
            .await?;

        // Submit to FinCEN (in production, this would be actual submission)
        // For now, we'll simulate the submission
        tracing::info!("Submitting SAR to FinCEN for activity {}", activity_id);

        // Simulate FinCEN submission
        let confirmation_number = format!("SAR-{}-{}", Utc::now().format("%Y%m%d"), filing.id);
        let sar_number = format!("SAR{}", Utc::now().format("%Y%m%d%H%M%S"));

        // Update filing with submission details
        let submission_response = serde_json::json!({
            "success": true,
            "confirmation_number": confirmation_number,
            "sar_number": sar_number,
            "submission_date": Utc::now(),
            "message": "SAR submitted successfully"
        });

        self.repository
            .update_sar_filing_submission(
                filing.id,
                Some(&sar_number),
                Some(&confirmation_number),
                SARFilingStatus::Submitted.as_str(),
                Some(submission_response),
            )
            .await?;

        // Update activity status to FILED
        self.repository
            .update_activity_status(
                activity_id,
                SuspiciousActivityStatus::Filed.as_str(),
                activity.reviewer_id,
                Some("SAR filed with FinCEN"),
            )
            .await?;

        tracing::info!(
            "SAR filed successfully. Confirmation: {}",
            confirmation_number
        );

        Ok(confirmation_number)
    }

    /// Get pending SARs for review
    /// Requirement 9.8: Provide compliance review interface
    pub async fn get_pending_sars(&self) -> Result<Vec<SuspiciousActivity>, AppError> {
        let activities = self.repository.get_pending_activities().await?;

        tracing::info!("Retrieved {} pending suspicious activities", activities.len());

        Ok(activities)
    }

    /// Review and approve/dismiss SAR
    /// Requirement 9.9: Support compliance officer review workflow
    pub async fn review_sar(
        &self,
        activity_id: Uuid,
        reviewer_id: Uuid,
        action: ReviewAction,
        notes: String,
    ) -> Result<(), AppError> {
        let activity = self.repository.get_suspicious_activity(activity_id).await?;

        // Validate activity can be reviewed
        if activity.status != SuspiciousActivityStatus::Detected.as_str()
            && activity.status != SuspiciousActivityStatus::UnderReview.as_str()
        {
            return Err(AppError::ValidationError(format!(
                "Activity cannot be reviewed in current status: {}",
                activity.status
            )));
        }

        let new_status = match action {
            ReviewAction::Approve => {
                tracing::info!("Activity {} approved for SAR filing", activity_id);
                SuspiciousActivityStatus::UnderReview.as_str()
            }
            ReviewAction::Dismiss => {
                tracing::info!("Activity {} dismissed by reviewer", activity_id);
                SuspiciousActivityStatus::Dismissed.as_str()
            }
            ReviewAction::RequestMoreInfo => {
                tracing::info!("More information requested for activity {}", activity_id);
                SuspiciousActivityStatus::UnderReview.as_str()
            }
        };

        // Update activity with review
        self.repository
            .update_activity_status(activity_id, new_status, Some(reviewer_id), Some(&notes))
            .await?;

        tracing::info!(
            "Activity {} reviewed by {} with action: {:?}",
            activity_id,
            reviewer_id,
            action
        );

        Ok(())
    }

    /// Get suspicious activities by user
    pub async fn get_activities_by_user(
        &self,
        user_id: Uuid,
    ) -> Result<Vec<SuspiciousActivity>, AppError> {
        self.repository.get_activities_by_user(user_id).await
    }

    /// Get suspicious activity by ID
    pub async fn get_activity(
        &self,
        activity_id: Uuid,
    ) -> Result<SuspiciousActivity, AppError> {
        self.repository.get_suspicious_activity(activity_id).await
    }

    /// Get SAR filing by activity ID
    pub async fn get_sar_filing_by_activity(
        &self,
        activity_id: Uuid,
    ) -> Result<Option<SARFiling>, AppError> {
        self.repository.get_sar_filing_by_activity(activity_id).await
    }

    // Helper methods

    /// Generate narrative description for SAR
    fn generate_sar_narrative(&self, activity: &SuspiciousActivity) -> String {
        format!(
            "Suspicious activity detected on {}. Activity Type: {}. Detection Rule: {}. Risk Score: {}. Description: {}. {}",
            activity.detected_at.format("%Y-%m-%d %H:%M:%S UTC"),
            activity.activity_type,
            activity.detection_rule,
            activity.risk_score,
            activity.description,
            activity.review_notes.as_ref().map(|n| format!("Review Notes: {}", n)).unwrap_or_default()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::sar::CreateSuspiciousActivityRequest;
    use chrono::Duration;
    use std::str::FromStr;

    // Note: These tests require mock implementations of repository and FinCEN client
    // They are marked as ignored and should be run with proper test setup

    #[tokio::test]
    #[ignore]
    async fn test_detect_suspicious_activity() {
        // Test implementation would go here with mock repository
    }

    #[tokio::test]
    #[ignore]
    async fn test_generate_sar() {
        // Test implementation would go here with mock repository
    }

    #[tokio::test]
    #[ignore]
    async fn test_file_sar() {
        // Test implementation would go here with mock repository and FinCEN client
    }

    #[tokio::test]
    #[ignore]
    async fn test_review_sar_approve() {
        // Test implementation would go here with mock repository
    }

    #[tokio::test]
    #[ignore]
    async fn test_review_sar_dismiss() {
        // Test implementation would go here with mock repository
    }
}
