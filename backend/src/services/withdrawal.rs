use crate::error::AppError;
use crate::models::risk_profile::*;
use crate::repositories::risk_profile::RiskProfileRepository;
use crate::services::risk_scoring::RiskScoringService;
use chrono::{Duration, Utc, Local};
use rust_decimal::Decimal;
use uuid::Uuid;

pub struct WithdrawalService {
    risk_repo: RiskProfileRepository,
    risk_scoring: RiskScoringService,
}

impl WithdrawalService {
    pub fn new(
        risk_repo: RiskProfileRepository,
        risk_scoring: RiskScoringService,
    ) -> Self {
        Self {
            risk_repo,
            risk_scoring,
        }
    }

    /// Create a withdrawal request
    pub async fn create_withdrawal_request(
        &self,
        user_id: Uuid,
        amount: Decimal,
        currency: &str,
        destination_wallet: &str,
        chain: &str,
    ) -> Result<WithdrawalRequest, AppError> {
        // Verify destination wallet is whitelisted
        self.verify_wallet_whitelisted(user_id, destination_wallet, chain).await?;

        // Check withdrawal limits
        self.check_withdrawal_limits(user_id, amount, currency).await?;

        // Get user's risk profile
        let risk_profile = self.risk_scoring.get_user_risk_profile(user_id).await?;

        // Create withdrawal request
        let create = CreateWithdrawalRequest {
            user_id,
            amount,
            currency: currency.to_string(),
            destination_wallet: destination_wallet.to_string(),
            chain: chain.to_string(),
        };

        let mut request = self.risk_repo.create_withdrawal_request(create).await?;

        // Apply cooling period based on risk level
        if let Some(profile) = risk_profile {
            let cooling_hours = self.calculate_cooling_period(&profile.risk_level);
            
            if cooling_hours > 0 {
                let cooling_until = Utc::now() + Duration::hours(cooling_hours);
                request = self.risk_repo.update_withdrawal_status(
                    request.id,
                    WithdrawalStatus::Cooling,
                    Some(cooling_until),
                    None,
                ).await?;
            }
        }

        Ok(request)
    }

    /// Calculate cooling period based on risk level
    fn calculate_cooling_period(&self, risk_level: &RiskLevel) -> i64 {
        match risk_level {
            RiskLevel::Low => 0,        // No cooling period
            RiskLevel::Medium => 1,     // 1 hour
            RiskLevel::High => 24,      // 24 hours
            RiskLevel::Critical => 72,  // 72 hours
        }
    }

    /// Verify wallet is whitelisted and active
    async fn verify_wallet_whitelisted(
        &self,
        user_id: Uuid,
        wallet_address: &str,
        chain: &str,
    ) -> Result<(), AppError> {
        let wallets = self.risk_repo.get_user_whitelisted_wallets(user_id).await?;

        let is_whitelisted = wallets.iter().any(|w| {
            w.wallet_address == wallet_address 
            && w.chain == chain 
            && w.status == WalletStatus::Active
        });

        if !is_whitelisted {
            return Err(AppError::ValidationError(
                "Destination wallet is not whitelisted or not yet active".to_string()
            ));
        }

        Ok(())
    }

    /// Check withdrawal limits
    async fn check_withdrawal_limits(
        &self,
        user_id: Uuid,
        amount: Decimal,
        currency: &str,
    ) -> Result<(), AppError> {
        // Get user's recent withdrawals
        let recent_withdrawals = self.risk_repo.get_user_withdrawal_requests(user_id, 100).await?;

        // Calculate daily limit
        let daily_limit = self.get_daily_limit(user_id).await?;
        let daily_total = self.calculate_period_total(&recent_withdrawals, 24);
        
        if daily_total + amount > daily_limit {
            return Err(AppError::ValidationError(
                format!("Daily withdrawal limit exceeded. Limit: {}, Current: {}, Requested: {}", 
                    daily_limit, daily_total, amount)
            ));
        }

        // Calculate weekly limit
        let weekly_limit = self.get_weekly_limit(user_id).await?;
        let weekly_total = self.calculate_period_total(&recent_withdrawals, 168); // 7 days
        
        if weekly_total + amount > weekly_limit {
            return Err(AppError::ValidationError(
                format!("Weekly withdrawal limit exceeded. Limit: {}, Current: {}, Requested: {}", 
                    weekly_limit, weekly_total, amount)
            ));
        }

        // Calculate monthly limit
        let monthly_limit = self.get_monthly_limit(user_id).await?;
        let monthly_total = self.calculate_period_total(&recent_withdrawals, 720); // 30 days
        
        if monthly_total + amount > monthly_limit {
            return Err(AppError::ValidationError(
                format!("Monthly withdrawal limit exceeded. Limit: {}, Current: {}, Requested: {}", 
                    monthly_limit, monthly_total, amount)
            ));
        }

        Ok(())
    }

    /// Calculate total withdrawals in a time period (hours)
    fn calculate_period_total(&self, withdrawals: &[WithdrawalRequest], hours: i64) -> Decimal {
        let cutoff = Local::now().naive_local() - Duration::hours(hours);
        
        withdrawals.iter()
            .filter(|w| {
                w.created_at > cutoff 
                && (w.status == WithdrawalStatus::Completed || w.status == WithdrawalStatus::Approved)
            })
            .map(|w| w.amount)
            .sum()
    }

    /// Get daily withdrawal limit for user
    async fn get_daily_limit(&self, user_id: Uuid) -> Result<Decimal, AppError> {
        // Base limit: $10,000
        let mut limit = Decimal::from(10000);

        // Adjust based on risk level
        if let Some(profile) = self.risk_scoring.get_user_risk_profile(user_id).await? {
            limit = match profile.risk_level {
                RiskLevel::Low => Decimal::from(50000),      // $50,000
                RiskLevel::Medium => Decimal::from(10000),   // $10,000
                RiskLevel::High => Decimal::from(5000),      // $5,000
                RiskLevel::Critical => Decimal::from(1000),  // $1,000
            };
        }

        Ok(limit)
    }

    /// Get weekly withdrawal limit for user
    async fn get_weekly_limit(&self, user_id: Uuid) -> Result<Decimal, AppError> {
        let daily_limit = self.get_daily_limit(user_id).await?;
        Ok(daily_limit * Decimal::from(5)) // 5x daily limit
    }

    /// Get monthly withdrawal limit for user
    async fn get_monthly_limit(&self, user_id: Uuid) -> Result<Decimal, AppError> {
        let daily_limit = self.get_daily_limit(user_id).await?;
        Ok(daily_limit * Decimal::from(20)) // 20x daily limit
    }

    /// Approve a withdrawal request
    pub async fn approve_withdrawal(
        &self,
        withdrawal_id: Uuid,
    ) -> Result<WithdrawalRequest, AppError> {
        let request = self.risk_repo.get_withdrawal_request(withdrawal_id).await?
            .ok_or_else(|| AppError::NotFound("Withdrawal request not found".to_string()))?;

        // Check if cooling period has passed
        if request.status == WithdrawalStatus::Cooling {
            if let Some(cooling_until) = request.cooling_until {
                if Local::now().naive_local() < cooling_until {
                    return Err(AppError::ValidationError(
                        format!("Cooling period not yet complete. Available at: {}", cooling_until)
                    ));
                }
            }
        }

        // Approve withdrawal
        self.risk_repo.update_withdrawal_status(
            withdrawal_id,
            WithdrawalStatus::Approved,
            None,
            None,
        ).await
    }

    /// Reject a withdrawal request
    pub async fn reject_withdrawal(
        &self,
        withdrawal_id: Uuid,
        reason: &str,
    ) -> Result<WithdrawalRequest, AppError> {
        self.risk_repo.update_withdrawal_status(
            withdrawal_id,
            WithdrawalStatus::Rejected,
            None,
            Some(reason.to_string()),
        ).await
    }

    /// Complete a withdrawal (after blockchain transaction)
    pub async fn complete_withdrawal(
        &self,
        withdrawal_id: Uuid,
        transaction_hash: &str,
    ) -> Result<WithdrawalRequest, AppError> {
        self.risk_repo.complete_withdrawal(
            withdrawal_id,
            transaction_hash.to_string(),
        ).await
    }

    /// Get user's withdrawal requests
    pub async fn get_user_withdrawals(
        &self,
        user_id: Uuid,
        limit: i64,
    ) -> Result<Vec<WithdrawalRequest>, AppError> {
        self.risk_repo.get_user_withdrawal_requests(user_id, limit).await
    }

    /// Process cooling period expirations (background job)
    pub async fn process_cooling_expirations(&self) -> Result<usize, AppError> {
        let expired = self.risk_repo.get_cooling_withdrawals().await?;
        let mut processed = 0;

        for request in expired {
            // Auto-approve after cooling period
            match self.approve_withdrawal(request.id).await {
                Ok(_) => processed += 1,
                Err(e) => {
                    eprintln!("Error auto-approving withdrawal {}: {:?}", request.id, e);
                }
            }
        }

        Ok(processed)
    }

    /// Get withdrawal statistics for user
    pub async fn get_withdrawal_stats(
        &self,
        user_id: Uuid,
    ) -> Result<WithdrawalStatistics, AppError> {
        let withdrawals = self.risk_repo.get_user_withdrawal_requests(user_id, 1000).await?;

        let daily_total = self.calculate_period_total(&withdrawals, 24);
        let weekly_total = self.calculate_period_total(&withdrawals, 168);
        let monthly_total = self.calculate_period_total(&withdrawals, 720);

        let daily_limit = self.get_daily_limit(user_id).await?;
        let weekly_limit = self.get_weekly_limit(user_id).await?;
        let monthly_limit = self.get_monthly_limit(user_id).await?;

        Ok(WithdrawalStatistics {
            daily_used: daily_total,
            daily_limit,
            daily_remaining: daily_limit - daily_total,
            weekly_used: weekly_total,
            weekly_limit,
            weekly_remaining: weekly_limit - weekly_total,
            monthly_used: monthly_total,
            monthly_limit,
            monthly_remaining: monthly_limit - monthly_total,
        })
    }
}

/// Withdrawal statistics
#[derive(Debug, Clone, serde::Serialize)]
pub struct WithdrawalStatistics {
    pub daily_used: Decimal,
    pub daily_limit: Decimal,
    pub daily_remaining: Decimal,
    pub weekly_used: Decimal,
    pub weekly_limit: Decimal,
    pub weekly_remaining: Decimal,
    pub monthly_used: Decimal,
    pub monthly_limit: Decimal,
    pub monthly_remaining: Decimal,
}

#[cfg(test)]
#[cfg(test)]
mod tests {
    use super::*;
    use crate::repositories::user::UserRepository;
    use crate::repositories::payment::PaymentRepository;

    #[test]
    fn test_cooling_period_calculation() {
        let pool = sqlx::PgPool::connect_lazy("postgresql://localhost/test").unwrap();
        let service = WithdrawalService {
            risk_repo: RiskProfileRepository::new(pool.clone()),
            risk_scoring: RiskScoringService::new(
                RiskProfileRepository::new(pool.clone()),
                UserRepository::new(pool.clone()),
                PaymentRepository::new(pool.clone()),
            ),
        };

        assert_eq!(service.calculate_cooling_period(&RiskLevel::Low), 0);
        assert_eq!(service.calculate_cooling_period(&RiskLevel::Medium), 1);
        assert_eq!(service.calculate_cooling_period(&RiskLevel::High), 24);
        assert_eq!(service.calculate_cooling_period(&RiskLevel::Critical), 72);
    }
}
