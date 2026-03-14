use crate::error::AppError;
use crate::models::risk_profile::*;
use crate::repositories::risk_profile::RiskProfileRepository;
use crate::repositories::user::UserRepository;
use crate::repositories::payment::PaymentRepository;
use chrono::{Duration, Utc};
use rust_decimal::Decimal;
use uuid::Uuid;

#[derive(Clone)]
pub struct RiskScoringService {
    risk_repo: RiskProfileRepository,
    user_repo: UserRepository,
    payment_repo: PaymentRepository,
}

impl RiskScoringService {
    pub fn new(
        risk_repo: RiskProfileRepository,
        user_repo: UserRepository,
        payment_repo: PaymentRepository,
    ) -> Self {
        Self {
            risk_repo,
            user_repo,
            payment_repo,
        }
    }

    /// Calculate comprehensive risk score for a user
    pub async fn calculate_risk_score(&self, user_id: Uuid) -> Result<UserRiskProfile, AppError> {
        // Get or create risk profile
        let mut profile = match self.risk_repo.get_by_user_id(user_id).await? {
            Some(p) => p,
            None => {
                // Create initial profile
                let create = CreateRiskProfile {
                    user_id,
                    risk_score: 50, // Start with medium risk
                    risk_level: RiskLevel::Medium,
                };
                self.risk_repo.create_risk_profile(create).await?
            }
        };

        // Calculate individual risk factors
        let account_age_score = self.calculate_account_age_score(user_id).await?;
        let login_frequency_score = self.calculate_login_frequency_score(user_id).await?;
        let device_consistency_score = self.calculate_device_consistency_score(user_id).await?;
        let location_consistency_score = self.calculate_location_consistency_score(user_id).await?;
        let transaction_velocity_score = self.calculate_transaction_velocity_score(user_id).await?;
        let dispute_score = self.calculate_dispute_score(user_id).await?;

        // Weighted risk score calculation
        let risk_score = self.calculate_weighted_risk_score(
            account_age_score,
            login_frequency_score,
            device_consistency_score,
            location_consistency_score,
            transaction_velocity_score,
            dispute_score,
        );

        // Determine risk level
        let risk_level = self.determine_risk_level(risk_score);

        // Update profile
        let update = UpdateRiskProfile {
            risk_score: Some(risk_score),
            risk_level: Some(risk_level.clone()),
            account_age_days: Some(account_age_score.0),
            login_frequency: Some(login_frequency_score.0),
            device_consistency_score: Some(device_consistency_score.0),
            location_consistency_score: Some(location_consistency_score.0),
            transaction_velocity: Some(transaction_velocity_score.0),
            dispute_count: Some(dispute_score.0),
            fraud_flags: None,
        };

        let updated_profile = self.risk_repo.update_risk_profile(user_id, update).await?;

        Ok(updated_profile)
    }

    /// Calculate account age score (newer accounts = higher risk)
    async fn calculate_account_age_score(&self, user_id: Uuid) -> Result<(i32, i32), AppError> {
        let user = self.user_repo.find_by_id(user_id).await?
            .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

        let account_age_days = (Utc::now() - user.created_at).num_days() as i32;

        // Score: 0-30 days = 30 risk, 30-90 days = 20 risk, 90+ days = 10 risk
        let score = if account_age_days < 30 {
            30
        } else if account_age_days < 90 {
            20
        } else {
            10
        };

        Ok((account_age_days, score))
    }

    /// Calculate login frequency score (irregular patterns = higher risk)
    async fn calculate_login_frequency_score(&self, _user_id: Uuid) -> Result<(Decimal, i32), AppError> {
        // TODO: Implement actual login tracking
        // For now, return neutral score
        Ok((Decimal::from(1), 10))
    }

    /// Calculate device consistency score (many devices = higher risk)
    async fn calculate_device_consistency_score(&self, user_id: Uuid) -> Result<(Decimal, i32), AppError> {
        let devices = self.risk_repo.get_user_devices(user_id).await?;
        let device_count = devices.len() as i32;

        // Score: 1 device = 5 risk, 2-3 devices = 10 risk, 4+ devices = 20 risk
        let score = if device_count == 1 {
            5
        } else if device_count <= 3 {
            10
        } else {
            20
        };

        let consistency = Decimal::from(100) / Decimal::from(device_count.max(1));

        Ok((consistency, score))
    }

    /// Calculate location consistency score (frequent location changes = higher risk)
    async fn calculate_location_consistency_score(&self, _user_id: Uuid) -> Result<(Decimal, i32), AppError> {
        // TODO: Implement actual location tracking
        // For now, return neutral score
        Ok((Decimal::from(80), 10))
    }

    /// Calculate transaction velocity score (rapid transactions = higher risk)
    async fn calculate_transaction_velocity_score(&self, user_id: Uuid) -> Result<(Decimal, i32), AppError> {
        // Get recent payments (last 24 hours)
        let payments = self.payment_repo.get_by_user(user_id).await?;
        
        let recent_payments = payments.iter()
            .filter(|p| {
                let hours_ago = (Utc::now() - p.created_at).num_hours();
                hours_ago <= 24
            })
            .count();

        // Score: 0-2 txns = 5 risk, 3-5 txns = 15 risk, 6+ txns = 30 risk
        let score = if recent_payments <= 2 {
            5
        } else if recent_payments <= 5 {
            15
        } else {
            30
        };

        let velocity = Decimal::from(recent_payments);

        Ok((velocity, score))
    }

    /// Calculate dispute score (more disputes = higher risk)
    async fn calculate_dispute_score(&self, user_id: Uuid) -> Result<(i32, i32), AppError> {
        // Get user's anomalies
        let anomalies = self.risk_repo.get_user_anomalies(user_id, 100).await?;
        
        let confirmed_fraud_count = anomalies.iter()
            .filter(|a| a.status == AnomalyStatus::ConfirmedFraud)
            .count() as i32;

        // Score: 0 disputes = 0 risk, 1-2 disputes = 20 risk, 3+ disputes = 40 risk
        let score = if confirmed_fraud_count == 0 {
            0
        } else if confirmed_fraud_count <= 2 {
            20
        } else {
            40
        };

        Ok((confirmed_fraud_count, score))
    }

    /// Calculate weighted risk score from individual factors
    fn calculate_weighted_risk_score(
        &self,
        account_age: (i32, i32),
        login_frequency: (Decimal, i32),
        device_consistency: (Decimal, i32),
        location_consistency: (Decimal, i32),
        transaction_velocity: (Decimal, i32),
        disputes: (i32, i32),
    ) -> i32 {
        // Weights: account_age=15%, login=10%, device=20%, location=15%, velocity=20%, disputes=20%
        let weighted_score = 
            (account_age.1 as f64 * 0.15) +
            (login_frequency.1 as f64 * 0.10) +
            (device_consistency.1 as f64 * 0.20) +
            (location_consistency.1 as f64 * 0.15) +
            (transaction_velocity.1 as f64 * 0.20) +
            (disputes.1 as f64 * 0.20);

        weighted_score.round() as i32
    }

    /// Determine risk level from risk score
    fn determine_risk_level(&self, risk_score: i32) -> RiskLevel {
        if risk_score < 20 {
            RiskLevel::Low
        } else if risk_score < 40 {
            RiskLevel::Medium
        } else if risk_score < 70 {
            RiskLevel::High
        } else {
            RiskLevel::Critical
        }
    }

    /// Get user's current risk profile
    pub async fn get_user_risk_profile(&self, user_id: Uuid) -> Result<Option<UserRiskProfile>, AppError> {
        self.risk_repo.get_by_user_id(user_id).await
    }

    /// Check if user should be blocked based on risk level
    pub async fn should_block_user(&self, user_id: Uuid) -> Result<bool, AppError> {
        let profile = self.get_user_risk_profile(user_id).await?;
        
        match profile {
            Some(p) => Ok(p.risk_level == RiskLevel::Critical),
            None => Ok(false), // No profile = not blocked
        }
    }

    /// Add fraud flag to user's risk profile
    pub async fn add_fraud_flag(
        &self,
        user_id: Uuid,
        flag_type: &str,
        details: serde_json::Value,
    ) -> Result<UserRiskProfile, AppError> {
        let profile = self.get_user_risk_profile(user_id).await?
            .ok_or_else(|| AppError::NotFound("Risk profile not found".to_string()))?;

        let mut fraud_flags = profile.fraud_flags.as_array()
            .cloned()
            .unwrap_or_default();

        fraud_flags.push(serde_json::json!({
            "type": flag_type,
            "details": details,
            "timestamp": Utc::now().to_rfc3339(),
        }));

        let update = UpdateRiskProfile {
            fraud_flags: Some(serde_json::Value::Array(fraud_flags)),
            ..Default::default()
        };

        let updated_profile = self.risk_repo.update_risk_profile(user_id, update).await?;

        // Recalculate risk score after adding flag
        self.calculate_risk_score(user_id).await
    }

    /// Get high-risk users for review
    pub async fn get_high_risk_users(&self, limit: i64) -> Result<Vec<UserRiskProfile>, AppError> {
        self.risk_repo.get_high_risk_users(limit).await
    }

    /// Batch update risk scores for all users (background job)
    pub async fn batch_update_risk_scores(&self, batch_size: i64) -> Result<usize, AppError> {
        // TODO: Implement batch processing
        // This would be called by a background job to update all user risk scores periodically
        Ok(0)
    }
}

impl Default for UpdateRiskProfile {
    fn default() -> Self {
        Self {
            risk_score: None,
            risk_level: None,
            account_age_days: None,
            login_frequency: None,
            device_consistency_score: None,
            location_consistency_score: None,
            transaction_velocity: None,
            dispute_count: None,
            fraud_flags: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_risk_level_determination() {
        let service = RiskScoringService {
            risk_repo: RiskProfileRepository::new(sqlx::PgPool::connect_lazy("postgresql://localhost/test").unwrap()),
            user_repo: UserRepository::new(sqlx::PgPool::connect_lazy("postgresql://localhost/test").unwrap()),
            payment_repo: PaymentRepository::new(sqlx::PgPool::connect_lazy("postgresql://localhost/test").unwrap()),
        };

        assert_eq!(service.determine_risk_level(10), RiskLevel::Low);
        assert_eq!(service.determine_risk_level(30), RiskLevel::Medium);
        assert_eq!(service.determine_risk_level(50), RiskLevel::High);
        assert_eq!(service.determine_risk_level(80), RiskLevel::Critical);
    }

    #[test]
    fn test_weighted_risk_score_calculation() {
        let service = RiskScoringService {
            risk_repo: RiskProfileRepository::new(sqlx::PgPool::connect_lazy("postgresql://localhost/test").unwrap()),
            user_repo: UserRepository::new(sqlx::PgPool::connect_lazy("postgresql://localhost/test").unwrap()),
            payment_repo: PaymentRepository::new(sqlx::PgPool::connect_lazy("postgresql://localhost/test").unwrap()),
        };

        let score = service.calculate_weighted_risk_score(
            (30, 20),  // account_age
            (Decimal::from(1), 10),  // login_frequency
            (Decimal::from(80), 10),  // device_consistency
            (Decimal::from(90), 5),   // location_consistency
            (Decimal::from(2), 5),    // transaction_velocity
            (0, 0),    // disputes
        );

        // Expected: (20*0.15) + (10*0.10) + (10*0.20) + (5*0.15) + (5*0.20) + (0*0.20) = 8.75 ≈ 9
        assert!(score >= 8 && score <= 10);
    }
}
