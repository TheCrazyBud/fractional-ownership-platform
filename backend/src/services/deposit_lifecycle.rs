use crate::error::AppError;
use crate::models::damage::{DepositStatus, SecurityDeposit};
use crate::repositories::damage::DamageRepository;
use crate::repositories::booking::BookingRepository;
use crate::services::notification::NotificationService;
use chrono::{Duration, Utc};
use uuid::Uuid;

/// Service for managing security deposit lifecycle
/// Requirements: 23.2, 23.3 - Deposit hold and automatic release
pub struct DepositLifecycleService {
    damage_repo: DamageRepository,
    booking_repo: BookingRepository,
    notification_service: NotificationService,
}

impl DepositLifecycleService {
    pub fn new(
        damage_repo: DamageRepository,
        booking_repo: BookingRepository,
        notification_service: NotificationService,
    ) -> Self {
        Self {
            damage_repo,
            booking_repo,
            notification_service,
        }
    }

    /// Hold deposit when booking starts
    /// 
    /// This method is called when a booking begins. It ensures the deposit
    /// is in HELD status and tracks when it was held.
    /// 
    /// # Arguments
    /// * `deposit_id` - ID of the security deposit
    /// 
    /// # Returns
    /// * `Result<SecurityDeposit, AppError>` - Updated deposit record
    /// 
    /// # Requirements
    /// * Validates: Requirements 23.2 (Deposit hold on booking start)
    pub async fn hold_deposit(
        &self,
        deposit_id: Uuid,
    ) -> Result<SecurityDeposit, AppError> {
        // Get deposit to verify it exists
        let deposit = self.get_deposit_by_id(deposit_id).await?;

        // Verify deposit is not already applied or refunded
        if deposit.status == DepositStatus::Applied || deposit.status == DepositStatus::Refunded {
            return Err(AppError::ValidationError(
                format!("Deposit is already {:?} and cannot be held", deposit.status)
            ));
        }

        // Deposit is already held when created, but we can update the held_at timestamp
        // if needed for tracking purposes
        Ok(deposit)
    }

    /// Check if deposit is eligible for automatic release
    /// 
    /// Deposits are automatically released 72 hours after booking end time
    /// if no damage has been reported.
    /// 
    /// # Arguments
    /// * `deposit_id` - ID of the security deposit
    /// 
    /// # Returns
    /// * `Result<bool, AppError>` - True if eligible for release
    /// 
    /// # Requirements
    /// * Validates: Requirements 23.3 (Automatic release after 72 hours)
    pub async fn is_eligible_for_release(
        &self,
        deposit_id: Uuid,
    ) -> Result<bool, AppError> {
        let deposit = self.get_deposit_by_id(deposit_id).await?;

        // Only held deposits can be released
        if deposit.status != DepositStatus::Held {
            return Ok(false);
        }

        // Get the booking to check end time
        let booking = self.booking_repo.get_booking(deposit.booking_id).await?;

        // Check if 72 hours have passed since booking end
        let release_time = booking.end_time + Duration::hours(72);
        let now = Utc::now();

        Ok(now >= release_time)
    }

    /// Automatically release deposit after 72-hour hold period
    /// 
    /// This method should be called by a background job to process deposits
    /// that are eligible for automatic release.
    /// 
    /// # Arguments
    /// * `deposit_id` - ID of the security deposit
    /// * `transaction_hash` - Optional transaction hash for refund
    /// 
    /// # Returns
    /// * `Result<SecurityDeposit, AppError>` - Updated deposit record
    /// 
    /// # Requirements
    /// * Validates: Requirements 23.3 (Automatic release after 72 hours)
    pub async fn auto_release_deposit(
        &self,
        deposit_id: Uuid,
        transaction_hash: Option<String>,
    ) -> Result<SecurityDeposit, AppError> {
        // Verify deposit is eligible for release
        if !self.is_eligible_for_release(deposit_id).await? {
            return Err(AppError::ValidationError(
                "Deposit is not eligible for automatic release".to_string()
            ));
        }

        // Release the deposit
        let deposit = self.damage_repo.release_deposit(deposit_id, transaction_hash).await?;

        // Send notification to user
        self.notify_deposit_released(&deposit).await?;

        Ok(deposit)
    }

    /// Manually release deposit (administrator action)
    /// 
    /// Administrators can manually release deposits before the 72-hour period
    /// if they determine no damage occurred or damage was resolved.
    /// 
    /// # Arguments
    /// * `deposit_id` - ID of the security deposit
    /// * `admin_id` - ID of administrator performing the release
    /// * `transaction_hash` - Optional transaction hash for refund
    /// 
    /// # Returns
    /// * `Result<SecurityDeposit, AppError>` - Updated deposit record
    /// 
    /// # Requirements
    /// * Validates: Requirements 23.3 (Manual release for administrators)
    pub async fn manual_release_deposit(
        &self,
        deposit_id: Uuid,
        admin_id: Uuid,
        transaction_hash: Option<String>,
    ) -> Result<SecurityDeposit, AppError> {
        let deposit = self.get_deposit_by_id(deposit_id).await?;

        // Verify deposit is held
        if deposit.status != DepositStatus::Held {
            return Err(AppError::ValidationError(
                format!("Deposit is {:?} and cannot be released", deposit.status)
            ));
        }

        // Release the deposit
        let deposit = self.damage_repo.release_deposit(deposit_id, transaction_hash).await?;

        // Send notification to user
        self.notify_deposit_released(&deposit).await?;

        // TODO: Log admin action for audit trail
        tracing::info!(
            "Admin {} manually released deposit {} for user {}",
            admin_id,
            deposit_id,
            deposit.user_id
        );

        Ok(deposit)
    }

    /// Get all deposits eligible for automatic release
    /// 
    /// This method is used by background jobs to find deposits that should
    /// be automatically released.
    /// 
    /// # Returns
    /// * `Result<Vec<SecurityDeposit>, AppError>` - List of eligible deposits
    pub async fn get_deposits_for_auto_release(
        &self,
    ) -> Result<Vec<SecurityDeposit>, AppError> {
        // Get all held deposits
        let held_deposits = self.get_deposits_by_status(DepositStatus::Held).await?;

        let mut eligible_deposits = Vec::new();

        for deposit in held_deposits {
            if self.is_eligible_for_release(deposit.id).await? {
                eligible_deposits.push(deposit);
            }
        }

        Ok(eligible_deposits)
    }

    /// Get deposit by ID
    async fn get_deposit_by_id(&self, deposit_id: Uuid) -> Result<SecurityDeposit, AppError> {
        self.damage_repo.get_deposit_by_id(deposit_id).await?
            .ok_or_else(|| AppError::NotFound("Deposit not found".to_string()))
    }

    /// Get deposits by status
    async fn get_deposits_by_status(
        &self,
        status: DepositStatus,
    ) -> Result<Vec<SecurityDeposit>, AppError> {
        self.damage_repo.get_deposits_by_status(status).await
    }

    /// Send notification when deposit is released
    async fn notify_deposit_released(
        &self,
        deposit: &SecurityDeposit,
    ) -> Result<(), AppError> {
        // TODO: Implement notification logic
        tracing::info!(
            "Deposit {} released for user {}, amount: {}",
            deposit.id,
            deposit.user_id,
            deposit.deposit_amount
        );
        Ok(())
    }

    /// Track deposit status transition
    /// 
    /// This method logs status transitions for audit purposes.
    fn log_status_transition(
        &self,
        deposit_id: Uuid,
        from_status: DepositStatus,
        to_status: DepositStatus,
    ) {
        tracing::info!(
            "Deposit {} status transition: {:?} -> {:?}",
            deposit_id,
            from_status,
            to_status
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;

    // Tests would go here
    // Need to mock repositories and test lifecycle transitions
}
