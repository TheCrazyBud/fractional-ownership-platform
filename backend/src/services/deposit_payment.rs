use crate::error::AppError;
use crate::models::damage::{CreateSecurityDeposit, SecurityDeposit};
use crate::models::payment::{PaymentChain, PaymentStatus};
use crate::repositories::damage::DamageRepository;
use crate::services::payment::PaymentService;
use crate::services::deposit_calculation::DepositCalculationService;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Service for handling multi-chain security deposit payments
/// Requirements: 23.7 - Multi-chain deposit payment support
pub struct DepositPaymentService {
    damage_repo: DamageRepository,
    payment_service: PaymentService,
    deposit_calc_service: DepositCalculationService,
}

impl DepositPaymentService {
    pub fn new(
        damage_repo: DamageRepository,
        payment_service: PaymentService,
        deposit_calc_service: DepositCalculationService,
    ) -> Self {
        Self {
            damage_repo,
            payment_service,
            deposit_calc_service,
        }
    }

    /// Initiate deposit payment on a specific chain
    /// 
    /// This method:
    /// 1. Calculates the required deposit amount
    /// 2. Generates a unique payment address for the selected chain
    /// 3. Returns payment instructions to the user
    /// 
    /// # Arguments
    /// * `booking_id` - ID of the booking requiring deposit
    /// * `chain` - Payment chain (BTC, ETH, SOL, USDC)
    /// 
    /// # Returns
    /// * `Result<DepositPaymentInstructions, AppError>` - Payment instructions
    /// 
    /// # Requirements
    /// * Validates: Requirements 23.7 (Multi-chain deposit payment support)
    pub async fn initiate_deposit_payment(
        &self,
        booking_id: Uuid,
        chain: PaymentChain,
    ) -> Result<DepositPaymentInstructions, AppError> {
        // Calculate deposit amount for this booking
        let deposit_calc = self.deposit_calc_service
            .calculate_deposit_for_booking(booking_id)
            .await?;

        let deposit_amount = deposit_calc.deposit_amount;

        // Get payment amounts for all chains
        let payment_amounts = self.payment_service
            .calculate_payment_amounts(deposit_amount)
            .await?;

        // Generate unique payment address for selected chain
        // TODO: Implement actual payment address generation
        // For now, return a placeholder
        let payment_address = format!("deposit_{}_{:?}", booking_id, chain);

        // Get the specific amount for the selected chain (clone chain to avoid move)
        let chain_amount = self.payment_service
            .get_chain_payment_amount(deposit_amount, chain.clone())
            .await?;

        Ok(DepositPaymentInstructions {
            booking_id,
            deposit_calculation: deposit_calc,
            selected_chain: chain,
            payment_address,
            amount_required: chain_amount.amount,
            usd_value: deposit_amount,
            all_chain_amounts: payment_amounts,
            expiration_time: chrono::Utc::now() + chrono::Duration::hours(24),
        })
    }

    /// Monitor deposit payment status
    /// 
    /// This method checks if a deposit payment has been received and confirmed
    /// on the blockchain.
    /// 
    /// # Arguments
    /// * `booking_id` - ID of the booking
    /// * `chain` - Payment chain being monitored
    /// 
    /// # Returns
    /// * `Result<DepositPaymentStatus, AppError>` - Current payment status
    /// 
    /// # Requirements
    /// * Validates: Requirements 23.7 (Monitor deposit transactions)
    pub async fn check_deposit_payment_status(
        &self,
        booking_id: Uuid,
        chain: PaymentChain,
    ) -> Result<DepositPaymentStatus, AppError> {
        // TODO: Query payment service for transaction status
        // For now, return a placeholder status
        
        // Check if deposit record exists
        let deposit = self.damage_repo
            .get_deposit_by_booking(booking_id)
            .await?;

        Ok(DepositPaymentStatus {
            booking_id,
            chain,
            payment_received: deposit.is_some(),
            confirmations: 0,
            finality_reached: false,
            transaction_hash: None,
            deposit_created: deposit.is_some(),
            deposit_id: deposit.map(|d| d.id),
        })
    }

    /// Complete deposit payment and create deposit record
    /// 
    /// This method is called after payment is confirmed to create the
    /// security deposit record in the database.
    /// 
    /// # Arguments
    /// * `booking_id` - ID of the booking
    /// * `user_id` - ID of the user making payment
    /// * `asset_id` - ID of the asset
    /// * `amount_paid` - Amount paid in USD
    /// * `transaction_hash` - Blockchain transaction hash
    /// 
    /// # Returns
    /// * `Result<SecurityDeposit, AppError>` - Created deposit record
    pub async fn complete_deposit_payment(
        &self,
        booking_id: Uuid,
        user_id: Uuid,
        asset_id: Uuid,
        amount_paid: Decimal,
        transaction_hash: String,
    ) -> Result<SecurityDeposit, AppError> {
        // Check if deposit already exists
        if let Some(existing) = self.damage_repo.get_deposit_by_booking(booking_id).await? {
            return Err(AppError::ValidationError(
                format!("Deposit already exists for booking {}", booking_id)
            ));
        }

        // Create deposit record
        let create = CreateSecurityDeposit {
            booking_id,
            user_id,
            asset_id,
            deposit_amount: amount_paid,
        };

        let deposit = self.damage_repo.create_security_deposit(create).await?;

        tracing::info!(
            "Deposit payment completed: booking={}, user={}, amount={}, tx={}",
            booking_id,
            user_id,
            amount_paid,
            transaction_hash
        );

        Ok(deposit)
    }

    /// Process deposit refund on original payment chain
    /// 
    /// This method initiates a refund transaction on the same chain where
    /// the deposit was originally paid.
    /// 
    /// # Arguments
    /// * `deposit_id` - ID of the security deposit
    /// * `refund_address` - Address to send refund to
    /// 
    /// # Returns
    /// * `Result<DepositRefund, AppError>` - Refund transaction details
    /// 
    /// # Requirements
    /// * Validates: Requirements 23.3, 23.5 (Deposit refund processing)
    pub async fn process_deposit_refund(
        &self,
        deposit_id: Uuid,
        refund_address: String,
    ) -> Result<DepositRefund, AppError> {
        // Get deposit
        let deposit = self.damage_repo.get_deposit_by_id(deposit_id).await?
            .ok_or_else(|| AppError::NotFound("Deposit not found".to_string()))?;

        // Verify deposit is eligible for refund
        if deposit.status != crate::models::damage::DepositStatus::Held {
            return Err(AppError::ValidationError(
                format!("Deposit is {:?} and cannot be refunded", deposit.status)
            ));
        }

        // TODO: Determine original payment chain from payment records
        // For now, we'll assume SOL as default
        let chain = PaymentChain::Solana;

        // TODO: Initiate refund transaction on the blockchain
        // This would call the payment service to send funds back to user
        let transaction_hash = format!("refund_tx_{}", deposit_id);

        // Update deposit status
        let updated_deposit = self.damage_repo
            .release_deposit(deposit_id, Some(transaction_hash.clone()))
            .await?;

        Ok(DepositRefund {
            deposit_id,
            refund_amount: deposit.deposit_amount,
            refund_address,
            chain,
            transaction_hash,
            refunded_at: chrono::Utc::now(),
        })
    }
}

/// Payment instructions for security deposit
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DepositPaymentInstructions {
    /// Booking ID requiring deposit
    pub booking_id: Uuid,
    /// Deposit calculation breakdown
    pub deposit_calculation: crate::services::deposit_calculation::DepositCalculation,
    /// Selected payment chain
    pub selected_chain: PaymentChain,
    /// Payment address to send funds to
    pub payment_address: String,
    /// Amount required in selected chain's currency
    pub amount_required: Decimal,
    /// USD value of deposit
    pub usd_value: Decimal,
    /// Payment amounts for all supported chains
    pub all_chain_amounts: crate::services::payment::PaymentAmounts,
    /// Payment expiration time
    pub expiration_time: chrono::DateTime<chrono::Utc>,
}

/// Status of deposit payment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DepositPaymentStatus {
    /// Booking ID
    pub booking_id: Uuid,
    /// Payment chain
    pub chain: PaymentChain,
    /// Whether payment has been received
    pub payment_received: bool,
    /// Number of confirmations
    pub confirmations: u32,
    /// Whether finality has been reached
    pub finality_reached: bool,
    /// Transaction hash (if payment received)
    pub transaction_hash: Option<String>,
    /// Whether deposit record has been created
    pub deposit_created: bool,
    /// Deposit ID (if created)
    pub deposit_id: Option<Uuid>,
}

/// Deposit refund details
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DepositRefund {
    /// Deposit ID
    pub deposit_id: Uuid,
    /// Amount refunded
    pub refund_amount: Decimal,
    /// Address refund was sent to
    pub refund_address: String,
    /// Chain refund was sent on
    pub chain: PaymentChain,
    /// Refund transaction hash
    pub transaction_hash: String,
    /// Timestamp of refund
    pub refunded_at: chrono::DateTime<chrono::Utc>,
}
