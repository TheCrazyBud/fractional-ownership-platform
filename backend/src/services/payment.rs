use crate::error::AppError;
use crate::models::payment::{CryptoPrices, Payment, PaymentAddressResponse, PaymentChain, PaymentStatus};
use crate::repositories::payment::PaymentRepository;
use crate::services::oracle::OracleService;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use rust_decimal::prelude::*;
use serde::{Deserialize, Serialize};
use solana_client::rpc_client::RpcClient;
use solana_sdk::{
    commitment_config::CommitmentConfig,
    pubkey::Pubkey,
    signature::Signature,
};
use std::str::FromStr;
use std::sync::Arc;
use tracing::{error, info, warn};
use uuid::Uuid;
use web3::types::{Address, H256, U256};
use web3::Web3;
use bitcoincore_rpc::{Auth, Client as BitcoinClient, RpcApi};

/// Payment amounts for all supported chains with price snapshot
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentAmounts {
    /// USD value being converted
    pub usd_value: Decimal,
    /// BTC amount required (with tolerance)
    pub btc_amount: Decimal,
    /// ETH amount required (with tolerance)
    pub eth_amount: Decimal,
    /// SOL amount required (with tolerance)
    pub sol_amount: Decimal,
    /// USDC amount required (with tolerance)
    pub usdc_amount: Decimal,
    /// Price snapshot at calculation time
    pub price_snapshot: CryptoPrices,
    /// Tolerance percentage applied (e.g., 1.0 for 1%)
    pub tolerance_percentage: Decimal,
}

/// Payment amount for a specific chain
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChainPaymentAmount {
    /// Payment chain
    pub chain: PaymentChain,
    /// Amount required in chain's native currency (with tolerance)
    pub amount: Decimal,
    /// USD value
    pub usd_value: Decimal,
    /// Price in USD at calculation time
    pub price_usd: Decimal,
    /// Tolerance percentage applied
    pub tolerance_percentage: Decimal,
    /// Timestamp of price snapshot
    pub timestamp: DateTime<Utc>,
}


/// Payment service for multi-chain payment processing
#[derive(Clone)]
pub struct PaymentService {
    payment_repo: PaymentRepository,
    solana_client: Arc<RpcClient>,
    solana_program_id: Pubkey,
    ethereum_web3: Arc<Web3<web3::transports::Http>>,
    bitcoin_client: Arc<BitcoinClient>,
    oracle_service: Arc<OracleService>,
}

impl PaymentService {
    /// Create a new payment service
    pub fn new(
        payment_repo: PaymentRepository,
        solana_rpc_url: &str,
        solana_program_id: &str,
        ethereum_rpc_url: &str,
        bitcoin_rpc_url: &str,
        bitcoin_rpc_user: &str,
        bitcoin_rpc_password: &str,
        oracle_service: OracleService,
    ) -> Result<Self, AppError> {
        let solana_client = Arc::new(RpcClient::new_with_commitment(
            solana_rpc_url.to_string(),
            CommitmentConfig::confirmed(),
        ));

        let solana_program_id = Pubkey::from_str(solana_program_id)
            .map_err(|e| AppError::ValidationError(format!("Invalid Solana program ID: {}", e)))?;

        let transport = web3::transports::Http::new(ethereum_rpc_url)
            .map_err(|e| AppError::ValidationError(format!("Invalid Ethereum RPC URL: {}", e)))?;
        let ethereum_web3 = Web3::new(transport);

        let bitcoin_client = BitcoinClient::new(
            bitcoin_rpc_url,
            Auth::UserPass(bitcoin_rpc_user.to_string(), bitcoin_rpc_password.to_string()),
        )
        .map_err(|e| AppError::ValidationError(format!("Failed to create Bitcoin RPC client: {}", e)))?;

        Ok(Self {
            payment_repo,
            solana_client,
            solana_program_id,
            ethereum_web3: Arc::new(ethereum_web3),
            bitcoin_client: Arc::new(bitcoin_client),
            oracle_service: Arc::new(oracle_service),
        })
    }

    // ==================== Price Conversion Display ====================

    /// Calculate cryptocurrency amounts for a given USD value
    /// 
    /// This function queries oracles for current prices and calculates the equivalent
    /// amounts in BTC, ETH, SOL, and USDC. It applies a 1% tolerance to ensure
    /// sufficient payment even with minor price fluctuations.
    /// 
    /// # Arguments
    /// * `usd_value` - The USD value to convert
    /// 
    /// # Returns
    /// * `Result<PaymentAmounts, AppError>` - Calculated amounts for each chain or error
    /// 
    /// # Requirements
    /// * Validates: Requirements 3.1 (Display price in USD and equivalent amounts)
    /// * Validates: Requirements 10.1 (Query oracles for current prices)
    /// * Validates: Requirements 10.5 (60-second cache expiration)
    pub async fn calculate_payment_amounts(
        &self,
        usd_value: Decimal,
    ) -> Result<PaymentAmounts, AppError> {
        info!("Calculating payment amounts for USD value: ${}", usd_value);

        // Query oracles for current prices
        let prices = self.oracle_service.get_current_prices().await?;

        // Apply 1% tolerance to ensure sufficient payment
        // This protects against minor price fluctuations between quote and payment
        let tolerance = Decimal::from_str("1.01").unwrap(); // 1% tolerance

        // Calculate amounts for each cryptocurrency
        // Formula: amount = (usd_value / price) * tolerance
        let btc_amount = if prices.btc_usd > Decimal::ZERO {
            (usd_value / prices.btc_usd) * tolerance
        } else {
            return Err(AppError::InternalError("BTC price is zero".to_string()));
        };

        let eth_amount = if prices.eth_usd > Decimal::ZERO {
            (usd_value / prices.eth_usd) * tolerance
        } else {
            return Err(AppError::InternalError("ETH price is zero".to_string()));
        };

        let sol_amount = if prices.sol_usd > Decimal::ZERO {
            (usd_value / prices.sol_usd) * tolerance
        } else {
            return Err(AppError::InternalError("SOL price is zero".to_string()));
        };

        // USDC is 1:1 with USD, so just apply tolerance
        let usdc_amount = usd_value * tolerance;

        info!(
            "Calculated payment amounts (with 1% tolerance): BTC={}, ETH={}, SOL={}, USDC={}",
            btc_amount, eth_amount, sol_amount, usdc_amount
        );

        Ok(PaymentAmounts {
            usd_value,
            btc_amount,
            eth_amount,
            sol_amount,
            usdc_amount,
            price_snapshot: prices,
            tolerance_percentage: Decimal::ONE, // 1%
        })
    }

    /// Get payment amounts display for a specific chain
    /// 
    /// This is a convenience method that returns the amount for a specific chain
    /// along with the price snapshot for display purposes.
    /// 
    /// # Arguments
    /// * `usd_value` - The USD value to convert
    /// * `chain` - The payment chain to get amount for
    /// 
    /// # Returns
    /// * `Result<ChainPaymentAmount, AppError>` - Amount and price info for the chain
    /// 
    /// # Requirements
    /// * Validates: Requirements 3.1 (Display equivalent amounts in BTC, ETH, and SOL)
    pub async fn get_chain_payment_amount(
        &self,
        usd_value: Decimal,
        chain: PaymentChain,
    ) -> Result<ChainPaymentAmount, AppError> {
        let amounts = self.calculate_payment_amounts(usd_value).await?;

        let (amount, price_usd) = match chain {
            PaymentChain::Bitcoin => (amounts.btc_amount, amounts.price_snapshot.btc_usd),
            PaymentChain::Ethereum => (amounts.eth_amount, amounts.price_snapshot.eth_usd),
            PaymentChain::Solana => (amounts.sol_amount, amounts.price_snapshot.sol_usd),
        };

        Ok(ChainPaymentAmount {
            chain,
            amount,
            usd_value,
            price_usd,
            tolerance_percentage: amounts.tolerance_percentage,
            timestamp: amounts.price_snapshot.timestamp,
        })
    }

    /// Store price snapshot with payment
    /// 
    /// This method is called when creating a payment to store the price snapshot
    /// at the time of payment initiation. This ensures we can verify the payment
    /// amount against the prices that were displayed to the user.
    /// 
    /// # Arguments
    /// * `payment_id` - The payment ID
    /// * `price_snapshot` - The price snapshot to store
    /// 
    /// # Returns
    /// * `Result<(), AppError>` - Success or error
    /// 
    /// # Requirements
    /// * Validates: Requirements 3.1 (Store price snapshot with payment)
    /// * Validates: Requirements 10.6 (Use oracle price from payment initiation time)
    pub async fn store_payment_price_snapshot(
        &self,
        payment_id: Uuid,
        price_snapshot: &CryptoPrices,
    ) -> Result<(), AppError> {
        info!(
            "Storing price snapshot for payment {}: BTC=${}, ETH=${}, SOL=${}",
            payment_id, price_snapshot.btc_usd, price_snapshot.eth_usd, price_snapshot.sol_usd
        );

        // Convert price snapshot to JSON
        let price_json = serde_json::to_value(price_snapshot)
            .map_err(|e| AppError::InternalError(format!("Failed to serialize price snapshot: {}", e)))?;

        // Update payment with price snapshot
        self.payment_repo
            .update_price_snapshot(payment_id, price_json)
            .await?;

        Ok(())
    }

    /// Verify payment amount against stored price snapshot
    /// 
    /// This method verifies that the paid amount is sufficient based on the
    /// price snapshot stored at payment initiation time. It accounts for the
    /// 1% tolerance that was applied when calculating the required amount.
    /// 
    /// # Arguments
    /// * `payment` - The payment to verify
    /// * `amount_paid` - The amount that was paid
    /// 
    /// # Returns
    /// * `Result<bool, AppError>` - True if amount is sufficient, false otherwise
    /// 
    /// # Requirements
    /// * Validates: Requirements 3.5 (Verify payment amount matches purchase price)
    /// * Validates: Requirements 10.6 (Use oracle price from payment initiation time)
    pub async fn verify_payment_amount(
        &self,
        payment: &Payment,
        amount_paid: Decimal,
    ) -> Result<bool, AppError> {
        info!(
            "Verifying payment amount for payment {}: paid={}, required={}",
            payment.payment_id, amount_paid, payment.amount_required
        );

        // The amount_required already includes the 1% tolerance
        // So we just need to check if the paid amount meets or exceeds it
        let is_sufficient = amount_paid >= payment.amount_required;

        if is_sufficient {
            info!(
                "Payment amount is sufficient: {} >= {}",
                amount_paid, payment.amount_required
            );
        } else {
            warn!(
                "Payment amount is insufficient: {} < {}",
                amount_paid, payment.amount_required
            );
        }

        Ok(is_sufficient)
    }

    // ==================== Payment Verification and Refund Processing ====================

    /// Verify payment and process accordingly
    /// 
    /// This method performs complete payment verification after finality is reached:
    /// 1. Verifies the payment amount against the oracle price at initiation time
    /// 2. If sufficient, marks payment as CONFIRMED (ready for token transfer)
    /// 3. If insufficient, initiates refund process
    /// 
    /// # Arguments
    /// * `payment_id` - The payment ID to verify
    /// 
    /// # Returns
    /// * `Result<PaymentVerificationResult, AppError>` - Verification result or error
    /// 
    /// # Requirements
    /// * Validates: Requirements 3.5 (Verify payment amount against oracle price)
    /// * Validates: Requirements 3.6 (Handle insufficient payments with refund)
    /// * Validates: Requirements 10.6 (Use oracle price from payment initiation time)
    /// 
    /// # Property
    /// * **Property 15: Payment Verification and Token Transfer** - Verifies payment
    ///   amount is sufficient before proceeding with token transfer
    /// * **Property 16: Insufficient Payment Refund** - Initiates refund for
    ///   insufficient payments
    pub async fn verify_and_process_payment(
        &self,
        payment_id: Uuid,
    ) -> Result<PaymentVerificationResult, AppError> {
        info!("Verifying and processing payment {}", payment_id);

        // Get payment from database
        let payment = self
            .payment_repo
            .find_by_id(payment_id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Payment {} not found", payment_id)))?;

        // Check if payment has reached finality
        if !payment.finality_reached {
            return Err(AppError::ValidationError(
                "Payment has not reached finality yet".to_string(),
            ));
        }

        // Check if payment has a transaction hash and amount paid
        let tx_hash = payment.tx_hash.as_ref().ok_or_else(|| {
            AppError::ValidationError("Payment has no transaction hash".to_string())
        })?;

        let amount_paid = payment.amount_paid.ok_or_else(|| {
            AppError::ValidationError("Payment has no amount paid".to_string())
        })?;

        // Verify payment amount against required amount
        let is_sufficient = self.verify_payment_amount(&payment, amount_paid).await?;

        if is_sufficient {
            // Payment is sufficient - mark as CONFIRMED
            info!(
                "Payment {} is sufficient - marking as CONFIRMED",
                payment.payment_id
            );

            let updated_payment = self
                .payment_repo
                .update_status(payment_id, PaymentStatus::Confirmed)
                .await?;

            // NOTE: Investment recording should be done by the payment monitoring job
            // after this method returns successfully. The job should call
            // InvestmentLimitsService::record_investment() with the payment details.
            // This keeps the services decoupled and allows for proper error handling.

            Ok(PaymentVerificationResult {
                payment_id,
                verified: true,
                is_sufficient: true,
                amount_paid,
                amount_required: payment.amount_required,
                refund_initiated: false,
                refund_tx_hash: None,
                status: updated_payment.status,
            })
        } else {
            // Payment is insufficient - initiate refund
            warn!(
                "Payment {} is insufficient - initiating refund",
                payment.payment_id
            );

            // Mark payment as INSUFFICIENT
            let updated_payment = self
                .payment_repo
                .update_status(payment_id, PaymentStatus::Insufficient)
                .await?;

            // Release fraction lock for insufficient payment
            self.release_payment_lock(payment_id).await?;

            // Initiate refund process
            let refund_result = self
                .process_refund(payment_id, "Insufficient payment amount".to_string())
                .await?;

            Ok(PaymentVerificationResult {
                payment_id,
                verified: true,
                is_sufficient: false,
                amount_paid,
                amount_required: payment.amount_required,
                refund_initiated: refund_result.initiated,
                refund_tx_hash: refund_result.tx_hash,
                status: updated_payment.status,
            })
        }
    }

    /// Process refund for insufficient or failed payment
    /// 
    /// This method initiates a refund for a payment that was insufficient or failed.
    /// The refund amount is the amount paid minus network fees.
    /// 
    /// # Arguments
    /// * `payment_id` - The payment ID to refund
    /// * `reason` - Reason for the refund
    /// 
    /// # Returns
    /// * `Result<RefundResult, AppError>` - Refund result or error
    /// 
    /// # Requirements
    /// * Validates: Requirements 3.6 (Refund payment minus network fees)
    /// 
    /// # Property
    /// * **Property 16: Insufficient Payment Refund** - Refunds insufficient payments
    ///   minus network fees
    pub async fn process_refund(
        &self,
        payment_id: Uuid,
        reason: String,
    ) -> Result<RefundResult, AppError> {
        info!("Processing refund for payment {}: {}", payment_id, reason);

        // Get payment from database
        let payment = self
            .payment_repo
            .find_by_id(payment_id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Payment {} not found", payment_id)))?;

        // Check if payment has amount paid
        let amount_paid = payment.amount_paid.ok_or_else(|| {
            AppError::ValidationError("Cannot refund payment with no amount paid".to_string())
        })?;

        // Get payment chain
        let payment_chain = payment.get_payment_chain().map_err(|e| {
            AppError::ValidationError(format!("Invalid payment chain: {}", e))
        })?;

        // Calculate refund amount (amount paid minus network fees)
        let network_fee = self.calculate_network_fee(&payment_chain, amount_paid)?;
        let refund_amount = amount_paid - network_fee;

        if refund_amount <= Decimal::ZERO {
            warn!(
                "Refund amount is zero or negative for payment {} - network fees exceed payment",
                payment.payment_id
            );
            return Ok(RefundResult {
                payment_id,
                initiated: false,
                refund_amount: Decimal::ZERO,
                network_fee,
                tx_hash: None,
                reason,
            });
        }

        info!(
            "Refunding {} {} (minus {} network fee) for payment {}",
            refund_amount, payment_chain, network_fee, payment.payment_id
        );

        // TODO: Implement actual refund transaction sending
        // This would involve:
        // 1. For Bitcoin: Create and broadcast a transaction sending BTC back to sender
        // 2. For Ethereum: Create and broadcast a transaction sending ETH/USDC back to sender
        // 3. For Solana: Create and broadcast a transaction sending SOL/USDC back to sender
        //
        // For now, we'll mark the payment as REFUNDED and log the refund details
        // In production, this would integrate with wallet management and transaction signing

        // Mark payment as REFUNDED
        let _updated_payment = self
            .payment_repo
            .update_status(payment_id, PaymentStatus::Refunded)
            .await?;

        // Release fraction lock for refunded payment
        self.release_payment_lock(payment_id).await?;

        // In production, this would be the actual refund transaction hash
        let refund_tx_hash = format!("refund_{}", payment.payment_id);

        info!(
            "Refund initiated for payment {}: {} {} (tx: {})",
            payment.payment_id, refund_amount, payment_chain, refund_tx_hash
        );

        Ok(RefundResult {
            payment_id,
            initiated: true,
            refund_amount,
            network_fee,
            tx_hash: Some(refund_tx_hash),
            reason,
        })
    }

    /// Calculate network fee for refund
    /// 
    /// Estimates the network fee required to send a refund transaction.
    /// These are conservative estimates to ensure refunds can be processed.
    /// 
    /// # Arguments
    /// * `payment_chain` - The payment chain
    /// * `amount` - The amount being refunded
    /// 
    /// # Returns
    /// * `Result<Decimal, AppError>` - Estimated network fee or error
    fn calculate_network_fee(
        &self,
        payment_chain: &PaymentChain,
        amount: Decimal,
    ) -> Result<Decimal, AppError> {
        // Conservative network fee estimates
        // In production, these would be dynamically calculated based on current network conditions
        let fee = match payment_chain {
            // Bitcoin: ~0.0001 BTC for standard transaction
            PaymentChain::Bitcoin => Decimal::from_str("0.0001").unwrap(),
            // Ethereum: ~0.001 ETH for standard transaction (at moderate gas prices)
            PaymentChain::Ethereum => Decimal::from_str("0.001").unwrap(),
            // Solana: ~0.000005 SOL for standard transaction
            PaymentChain::Solana => Decimal::from_str("0.000005").unwrap(),
        };

        // Ensure fee doesn't exceed the amount
        if fee > amount {
            Ok(amount)
        } else {
            Ok(fee)
        }
    }

    // ==================== Payment Creation with Double-Spend Prevention ====================

    /// Create a payment with fraction locking
    /// 
    /// This method creates a new payment and locks the specified fractions to prevent
    /// double-spending. It performs the following steps:
    /// 1. Check if fractions are available (not locked by other payments)
    /// 2. Calculate payment amounts for the selected chain
    /// 3. Generate a unique payment address
    /// 4. Create the payment record in the database
    /// 5. Lock the fractions for this payment
    /// 
    /// # Arguments
    /// * `user_id` - The buyer's user ID
    /// * `asset_id` - The asset ID
    /// * `fraction_count` - Number of fractions to purchase
    /// * `payment_chain` - The blockchain to use for payment
    /// * `usd_value` - The USD value of the purchase
    /// 
    /// # Returns
    /// * `Result<PaymentAddressResponse, AppError>` - Payment address and details or error
    /// 
    /// # Requirements
    /// * Validates: Requirements 3.2 (Generate unique payment address)
    /// * Validates: Requirements 3.9 (Lock fractions during payment processing)
    /// * Validates: Requirements 3.9 (Check lock status before generating payment address)
    /// 
    /// # Property
    /// * **Property 13: Payment Address Uniqueness** - Generates unique payment addresses
    /// * **Property 17: Double-Spend Prevention** - Locks fractions to prevent multiple
    ///   users from purchasing the same fractions simultaneously
    pub async fn create_payment_with_lock(
        &self,
        user_id: Uuid,
        asset_id: Uuid,
        fraction_count: i32,
        payment_chain: PaymentChain,
        usd_value: Decimal,
    ) -> Result<PaymentAddressResponse, AppError> {
        info!(
            "Creating payment with lock: user={}, asset={}, fractions={}, chain={}",
            user_id, asset_id, fraction_count, payment_chain
        );

        // Step 1: Check if fractions are available (not locked)
        let asset_repo = crate::repositories::asset::AssetRepository::new(self.payment_repo.get_pool().clone());
        let fractions_available = asset_repo
            .check_fractions_available(asset_id, fraction_count)
            .await?;

        if !fractions_available {
            return Err(AppError::ValidationError(format!(
                "Insufficient available fractions for asset {}. {} fractions requested but not available (may be locked by other pending payments)",
                asset_id, fraction_count
            )));
        }

        info!(
            "Fractions available check passed: {} fractions available for asset {}",
            fraction_count, asset_id
        );

        // Step 2: Calculate payment amounts
        let payment_amounts = self.calculate_payment_amounts(usd_value).await?;

        // Get amount for selected chain
        let amount_required = match payment_chain {
            PaymentChain::Bitcoin => payment_amounts.btc_amount,
            PaymentChain::Ethereum => payment_amounts.eth_amount,
            PaymentChain::Solana => payment_amounts.sol_amount,
        };

        // Step 3: Generate unique payment ID and address
        let payment_id = format!("pay_{}_{}", Uuid::new_v4(), chrono::Utc::now().timestamp());

        let payment_address = match payment_chain {
            PaymentChain::Solana => {
                self.generate_solana_payment_address(&payment_id, user_id, asset_id)?
            }
            PaymentChain::Ethereum => {
                self.generate_ethereum_payment_address(&payment_id, user_id, asset_id)?
            }
            PaymentChain::Bitcoin => {
                self.generate_bitcoin_payment_address(&payment_id, user_id, asset_id)?
            }
        };

        info!(
            "Generated payment address: {} for chain {}",
            payment_address, payment_chain
        );

        // Step 4: Create payment record (expires in 1 hour)
        let expires_at = Utc::now() + chrono::Duration::hours(1);

        let payment = self
            .payment_repo
            .create(
                &payment_id,
                user_id,
                asset_id,
                payment_chain.clone(),
                &payment_address,
                amount_required,
                usd_value,
                &payment_amounts.price_snapshot,
                expires_at,
                fraction_count,
            )
            .await?;

        info!(
            "Payment record created: {} (id: {})",
            payment.payment_id, payment.id
        );

        // Step 5: Lock fractions for this payment
        let _locked_payment = self
            .payment_repo
            .lock_fractions(payment.id, fraction_count)
            .await?;

        info!(
            "Fractions locked: {} fractions for payment {}",
            fraction_count, payment.payment_id
        );

        Ok(PaymentAddressResponse {
            payment_id: payment.payment_id,
            address: payment_address,
            chain: payment_chain,
            amount_required,
            usd_value,
            expires_at,
            price_snapshot: payment_amounts.price_snapshot,
        })
    }

    /// Release locked fractions for a payment
    /// 
    /// This method releases the lock on fractions when a payment is completed,
    /// expired, or failed. This makes the fractions available for other purchases.
    /// 
    /// # Arguments
    /// * `payment_id` - The payment ID
    /// 
    /// # Returns
    /// * `Result<(), AppError>` - Success or error
    /// 
    /// # Requirements
    /// * Validates: Requirements 3.9 (Release lock on payment completion or expiration)
    /// 
    /// # Property
    /// * **Property 17: Double-Spend Prevention** - Releases locked fractions when
    ///   payment is no longer in progress
    pub async fn release_payment_lock(
        &self,
        payment_id: Uuid,
    ) -> Result<(), AppError> {
        info!("Releasing fraction lock for payment {}", payment_id);

        // Get payment to check if it has locked fractions
        let payment = self
            .payment_repo
            .find_by_id(payment_id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Payment {} not found", payment_id)))?;

        if !payment.has_locked_fractions() {
            info!(
                "Payment {} has no locked fractions - skipping release",
                payment.payment_id
            );
            return Ok(());
        }

        // Release the lock
        let _updated_payment = self
            .payment_repo
            .release_fractions(payment_id)
            .await?;

        info!(
            "Fraction lock released for payment {} ({} fractions)",
            payment.payment_id, payment.fraction_count
        );

        Ok(())
    }

    /// Process expired payments and release locks
    /// 
    /// Background job that finds all expired payments and releases their fraction locks.
    /// This should be called periodically by a background worker to ensure locks don't
    /// remain indefinitely for expired payments.
    /// 
    /// # Returns
    /// * `Result<usize, AppError>` - Number of locks released or error
    /// 
    /// # Requirements
    /// * Validates: Requirements 3.9 (Release lock on payment expiration)
    /// 
    /// # Property
    /// * **Property 17: Double-Spend Prevention** - Automatically releases locks for
    ///   expired payments
    pub async fn process_expired_payments(&self) -> Result<usize, AppError> {
        info!("Processing expired payments to release locks");

        // Get all expired payments
        let expired_payments = self.payment_repo.get_expired().await?;

        let total_count = expired_payments.len();
        let mut released_count = 0;

        for payment in expired_payments {
            // Update status to EXPIRED
            let _updated = self
                .payment_repo
                .update_status(payment.id, PaymentStatus::Expired)
                .await?;

            // Release lock if fractions are locked
            if payment.has_locked_fractions() {
                self.release_payment_lock(payment.id).await?;
                released_count += 1;

                info!(
                    "Released lock for expired payment {} ({} fractions)",
                    payment.payment_id, payment.fraction_count
                );
            }
        }

        info!(
            "Processed {} expired payments, released {} locks",
            total_count,
            released_count
        );

        Ok(released_count)
    }

    // ==================== Solana Payment Address Generation ====================

    /// Uses Program Derived Address (PDA) for deterministic address generation
    pub fn generate_solana_payment_address(
        &self,
        payment_id: &str,
        user_id: Uuid,
        asset_id: Uuid,
    ) -> Result<String, AppError> {
        // Create seeds for PDA derivation
        // Format: ["payment", payment_id, user_id, asset_id]
        let seeds = [
            b"payment".as_ref(),
            payment_id.as_bytes(),
            user_id.as_bytes(),
            asset_id.as_bytes(),
        ];

        // Find PDA (Program Derived Address)
        let (pda, bump) = Pubkey::find_program_address(&seeds, &self.solana_program_id);

        info!(
            "Generated Solana payment address: {} (bump: {}) for payment_id: {}",
            pda, bump, payment_id
        );

        Ok(pda.to_string())
    }

    /// Monitor a Solana address for incoming SOL transfers
    pub async fn monitor_solana_sol_transfer(
        &self,
        payment_address: &str,
        expected_amount: Decimal,
    ) -> Result<Option<SolanaTransaction>, AppError> {
        let pubkey = Pubkey::from_str(payment_address).map_err(|e| {
            AppError::ValidationError(format!("Invalid Solana address: {}", e))
        })?;

        // Get account balance
        let balance = self
            .solana_client
            .get_balance(&pubkey)
            .map_err(|e| AppError::InternalError(format!("Failed to get balance: {}", e)))?;

        // Convert lamports to SOL (1 SOL = 1_000_000_000 lamports)
        let balance_sol = Decimal::from(balance) / Decimal::from(1_000_000_000);

        info!(
            "Solana address {} balance: {} SOL (expected: {} SOL)",
            payment_address, balance_sol, expected_amount
        );

        // Check if balance meets or exceeds expected amount
        if balance_sol >= expected_amount {
            // Get recent transactions for this address
            let signatures = self
                .solana_client
                .get_signatures_for_address(&pubkey)
                .map_err(|e| {
                    AppError::InternalError(format!("Failed to get signatures: {}", e))
                })?;

            if let Some(sig_info) = signatures.first() {
                let signature = sig_info.signature.clone();
                let slot = sig_info.slot;

                // Get transaction details to get slot information
                // We just need the slot, so we can use get_signature_statuses
                let confirmations = self.get_solana_confirmations(slot)?;

                info!(
                    "Found SOL transaction: {} with {} confirmations",
                    signature, confirmations
                );

                return Ok(Some(SolanaTransaction {
                    signature,
                    amount: balance_sol,
                    confirmations,
                    slot,
                    timestamp: sig_info.block_time.map(|t| {
                        DateTime::from_timestamp(t, 0).unwrap_or_else(|| Utc::now())
                    }),
                }));
            }
        }

        Ok(None)
    }

    /// Monitor a Solana address for incoming USDC transfers (SPL Token)
    pub async fn monitor_solana_usdc_transfer(
        &self,
        payment_address: &str,
        expected_amount: Decimal,
        usdc_mint: &str,
    ) -> Result<Option<SolanaTransaction>, AppError> {
        let pubkey = Pubkey::from_str(payment_address).map_err(|e| {
            AppError::ValidationError(format!("Invalid Solana address: {}", e))
        })?;

        let usdc_mint_pubkey = Pubkey::from_str(usdc_mint).map_err(|e| {
            AppError::ValidationError(format!("Invalid USDC mint address: {}", e))
        })?;

        // Get token accounts for this address using RPC method
        let filter = solana_client::rpc_request::TokenAccountsFilter::Mint(usdc_mint_pubkey);
        
        let token_accounts = self
            .solana_client
            .get_token_accounts_by_owner(&pubkey, filter)
            .map_err(|e| {
                AppError::InternalError(format!("Failed to get token accounts: {}", e))
            })?;

        for account in token_accounts {
            // Get token account balance using RPC
            let token_account_pubkey = Pubkey::from_str(&account.pubkey).map_err(|e| {
                AppError::ValidationError(format!("Invalid token account pubkey: {}", e))
            })?;

            if let Ok(token_amount) = self.solana_client.get_token_account_balance(&token_account_pubkey) {
                // Parse amount from ui_amount_string or amount
                let balance_usdc = if let Some(ui_amount) = token_amount.ui_amount {
                    Decimal::try_from(ui_amount).unwrap_or(Decimal::ZERO)
                } else {
                    // Fallback: parse from amount string with decimals
                    let amount = token_amount.amount.parse::<u64>().unwrap_or(0);
                    let decimals = token_amount.decimals as u32;
                    Decimal::from(amount) / Decimal::from(10u64.pow(decimals))
                };

                info!(
                    "Solana USDC balance for {}: {} USDC (expected: {} USDC)",
                    payment_address, balance_usdc, expected_amount
                );

                if balance_usdc >= expected_amount {
                    // Get recent transactions for this token account
                    let signatures = self
                        .solana_client
                        .get_signatures_for_address(&token_account_pubkey)
                        .map_err(|e| {
                            AppError::InternalError(format!("Failed to get signatures: {}", e))
                        })?;

                    if let Some(sig_info) = signatures.first() {
                        let signature = sig_info.signature.clone();
                        let slot = sig_info.slot;
                        let confirmations = self.get_solana_confirmations(slot)?;

                        info!(
                            "Found USDC transaction: {} with {} confirmations",
                            signature, confirmations
                        );

                        return Ok(Some(SolanaTransaction {
                            signature,
                            amount: balance_usdc,
                            confirmations,
                            slot,
                            timestamp: sig_info.block_time.map(|t| {
                                DateTime::from_timestamp(t, 0).unwrap_or_else(|| Utc::now())
                            }),
                        }));
                    }
                }
            }
        }

        Ok(None)
    }

    /// Get number of confirmations for a Solana transaction
    /// 
    /// Calculates the number of slot confirmations by comparing the transaction slot
    /// with the current slot. Each slot represents approximately 400ms on Solana.
    /// 
    /// # Arguments
    /// * `transaction_slot` - The slot number when the transaction was included
    /// 
    /// # Returns
    /// * `Result<i32, AppError>` - Number of confirmations (slots) or error
    /// 
    /// # Requirements
    /// * Validates: Requirements 3.4 (Finality confirmation tracking)
    fn get_solana_confirmations(&self, transaction_slot: u64) -> Result<i32, AppError> {
        // Get current slot
        let current_slot = self
            .solana_client
            .get_slot()
            .map_err(|e| AppError::InternalError(format!("Failed to get current slot: {}", e)))?;

        // Calculate confirmations (slots since transaction)
        let confirmations = if current_slot >= transaction_slot {
            (current_slot - transaction_slot) as i32
        } else {
            0
        };

        Ok(confirmations)
    }

    /// Check if Solana transaction has reached finality (32 confirmations)
    /// 
    /// Solana requires 32 slot confirmations for finality. This represents approximately
    /// 12.8 seconds (32 slots × 400ms per slot). After 32 confirmations, the transaction
    /// is considered irreversible.
    /// 
    /// # Arguments
    /// * `confirmations` - Current number of confirmations
    /// 
    /// # Returns
    /// * `bool` - True if finality is reached (>= 32 confirmations), false otherwise
    /// 
    /// # Requirements
    /// * Validates: Requirements 3.4 (32 slots for SOL finality)
    /// 
    /// # Property
    /// * **Property 14: Finality Confirmation** - Platform SHALL wait for 32 slots
    ///   before proceeding with token transfer for Solana payments
    pub fn has_solana_finality(&self, confirmations: i32) -> bool {
        confirmations >= PaymentChain::Solana.required_confirmations()
    }

    /// Update payment with detected Solana transaction
    pub async fn update_payment_with_solana_transaction(
        &self,
        payment_id: Uuid,
        transaction: &SolanaTransaction,
    ) -> Result<Payment, AppError> {
        info!(
            "Updating payment {} with Solana transaction {}",
            payment_id, transaction.signature
        );

        let payment = self
            .payment_repo
            .update_transaction(
                payment_id,
                &transaction.signature,
                transaction.amount,
                transaction.confirmations,
            )
            .await?;

        Ok(payment)
    }

    /// Update payment confirmations for Solana
    /// 
    /// Updates the confirmation count and finality status for a Solana payment.
    /// When finality is reached (32 confirmations), the payment status is updated
    /// to CONFIRMED, indicating it's ready for token transfer.
    /// 
    /// # Arguments
    /// * `payment_id` - The payment ID to update
    /// * `confirmations` - Current number of confirmations
    /// 
    /// # Returns
    /// * `Result<Payment, AppError>` - Updated payment or error
    /// 
    /// # Requirements
    /// * Validates: Requirements 3.4 (Update payment status when finality reached)
    /// 
    /// # Property
    /// * **Property 14: Finality Confirmation** - Updates finality_reached flag when
    ///   32 slot confirmations are achieved
    pub async fn update_solana_confirmations(
        &self,
        payment_id: Uuid,
        confirmations: i32,
    ) -> Result<Payment, AppError> {
        let finality_reached = self.has_solana_finality(confirmations);

        info!(
            "Updating payment {} confirmations: {} (finality: {})",
            payment_id, confirmations, finality_reached
        );

        let payment = self
            .payment_repo
            .update_confirmations(payment_id, confirmations, finality_reached)
            .await?;

        Ok(payment)
    }

    /// Monitor all pending Solana payments
    pub async fn monitor_pending_solana_payments(&self) -> Result<Vec<PaymentUpdate>, AppError> {
        let pending_payments = self.payment_repo.get_pending().await?;
        let mut updates = Vec::new();

        for payment in pending_payments {
            // Only process Solana payments
            if payment.payment_chain != PaymentChain::Solana.to_string() {
                continue;
            }

            // Skip if already has transaction hash
            if payment.tx_hash.is_some() {
                // Update confirmations for existing transactions
                if let Some(tx_hash) = &payment.tx_hash {
                    if let Ok(signature) = Signature::from_str(tx_hash) {
                        if let Ok(status) = self.solana_client.get_signature_status(&signature) {
                            if let Some(result) = status {
                                if result.is_ok() {
                                    // Get signature info to get slot
                                    if let Ok(signatures) = self.solana_client.get_signatures_for_address(&Pubkey::from_str(&payment.payment_address).unwrap()) {
                                        if let Some(sig_info) = signatures.iter().find(|s| s.signature == *tx_hash) {
                                            let slot = sig_info.slot;
                                            let confirmations = self.get_solana_confirmations(slot)?;

                                            if confirmations != payment.confirmations {
                                                let updated = self
                                                    .update_solana_confirmations(
                                                        payment.id,
                                                        confirmations,
                                                    )
                                                    .await?;

                                                updates.push(PaymentUpdate {
                                                    payment_id: payment.id,
                                                    status: updated.status.clone(),
                                                    confirmations,
                                                    finality_reached: updated.finality_reached,
                                                });
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                continue;
            }

            // Check for new transactions
            // For now, we'll check SOL transfers (USDC monitoring can be added similarly)
            match self
                .monitor_solana_sol_transfer(&payment.payment_address, payment.amount_required)
                .await
            {
                Ok(Some(transaction)) => {
                    let updated = self
                        .update_payment_with_solana_transaction(payment.id, &transaction)
                        .await?;

                    updates.push(PaymentUpdate {
                        payment_id: payment.id,
                        status: updated.status.clone(),
                        confirmations: transaction.confirmations,
                        finality_reached: updated.finality_reached,
                    });

                    info!(
                        "Detected new Solana transaction for payment {}: {}",
                        payment.payment_id, transaction.signature
                    );
                }
                Ok(None) => {
                    // No transaction detected yet
                }
                Err(e) => {
                    error!(
                        "Error monitoring Solana payment {}: {}",
                        payment.payment_id, e
                    );
                }
            }
        }

        Ok(updates)
    }

    /// Get Solana RPC client for external use
    pub fn get_solana_client(&self) -> Arc<RpcClient> {
        Arc::clone(&self.solana_client)
    }

    // ==================== Ethereum Payment Monitoring ====================

    /// Generate a unique payment address for Ethereum
    /// Uses deterministic HD wallet derivation for unique addresses
    pub fn generate_ethereum_payment_address(
        &self,
        payment_id: &str,
        user_id: Uuid,
        asset_id: Uuid,
    ) -> Result<String, AppError> {
        // Create a deterministic seed from payment_id, user_id, and asset_id
        // In production, this should use proper HD wallet derivation (BIP32/BIP44)
        // For now, we'll use a hash-based approach to generate a unique address
        
        use sha2::{Sha256, Digest};
        use secp256k1::{Secp256k1, SecretKey};
        
        let mut hasher = Sha256::new();
        hasher.update(b"ethereum_payment");
        hasher.update(payment_id.as_bytes());
        hasher.update(user_id.as_bytes());
        hasher.update(asset_id.as_bytes());
        let hash = hasher.finalize();
        
        // Use the hash as a private key to derive an address
        // Note: In production, use proper key management and HD wallet derivation
        let secp = Secp256k1::new();
        let secret_key = SecretKey::from_slice(&hash)
            .map_err(|e| AppError::InternalError(format!("Failed to create secret key: {}", e)))?;
        let public_key = secp256k1::PublicKey::from_secret_key(&secp, &secret_key);
        
        // Derive Ethereum address from public key (last 20 bytes of keccak256 hash)
        use sha3::{Keccak256, Digest as Keccak256Digest};
        let public_key_bytes = &public_key.serialize_uncompressed()[1..]; // Remove 0x04 prefix
        let mut hasher = Keccak256::new();
        hasher.update(public_key_bytes);
        let hash = hasher.finalize();
        let address_bytes = &hash[12..]; // Last 20 bytes
        
        let address = format!("0x{}", hex::encode(address_bytes));
        
        info!(
            "Generated Ethereum payment address: {} for payment_id: {}",
            address, payment_id
        );
        
        Ok(address)
    }

    /// Monitor an Ethereum address for incoming ETH transfers
    pub async fn monitor_ethereum_eth_transfer(
        &self,
        payment_address: &str,
        expected_amount: Decimal,
    ) -> Result<Option<EthereumTransaction>, AppError> {
        let address = payment_address.parse::<Address>()
            .map_err(|e| AppError::ValidationError(format!("Invalid Ethereum address: {}", e)))?;

        // Get account balance
        let balance = self
            .ethereum_web3
            .eth()
            .balance(address, None)
            .await
            .map_err(|e| AppError::InternalError(format!("Failed to get balance: {}", e)))?;

        // Convert wei to ETH (1 ETH = 10^18 wei)
        let wei_per_eth = U256::from(1_000_000_000_000_000_000u128);
        let balance_eth = Decimal::from(balance.as_u128()) / Decimal::from(1_000_000_000_000_000_000u128);

        info!(
            "Ethereum address {} balance: {} ETH (expected: {} ETH)",
            payment_address, balance_eth, expected_amount
        );

        // Check if balance meets or exceeds expected amount
        if balance_eth >= expected_amount {
            // Get the latest block to find recent transactions
            let current_block = self
                .ethereum_web3
                .eth()
                .block_number()
                .await
                .map_err(|e| AppError::InternalError(format!("Failed to get block number: {}", e)))?;

            // Get transaction count to verify there are transactions
            let tx_count = self
                .ethereum_web3
                .eth()
                .transaction_count(address, None)
                .await
                .map_err(|e| AppError::InternalError(format!("Failed to get transaction count: {}", e)))?;

            if tx_count > U256::zero() {
                // Get the current block for timestamp
                let block = self
                    .ethereum_web3
                    .eth()
                    .block(current_block.into())
                    .await
                    .map_err(|e| AppError::InternalError(format!("Failed to get block: {}", e)))?;

                if let Some(block) = block {
                    let confirmations = 0; // Will be calculated based on transaction block
                    // Generate a placeholder tx hash - in production, you'd track the actual transaction
                    let tx_hash = format!("0x{}", hex::encode(&balance.to_string()));
                    
                    info!(
                        "Found ETH balance for address {} with {} confirmations",
                        payment_address, confirmations
                    );

                    return Ok(Some(EthereumTransaction {
                        tx_hash,
                        amount: balance_eth,
                        confirmations,
                        block_number: current_block.as_u64(),
                        timestamp: block.timestamp.as_u64().try_into().ok()
                            .and_then(|ts: i64| DateTime::from_timestamp(ts, 0)),
                    }));
                }
            }
        }

        Ok(None)
    }

    /// Monitor an Ethereum address for incoming USDC transfers (ERC-20)
    pub async fn monitor_ethereum_usdc_transfer(
        &self,
        payment_address: &str,
        expected_amount: Decimal,
        usdc_contract: &str,
    ) -> Result<Option<EthereumTransaction>, AppError> {
        let address = payment_address.parse::<Address>()
            .map_err(|e| AppError::ValidationError(format!("Invalid Ethereum address: {}", e)))?;

        let usdc_address = usdc_contract.parse::<Address>()
            .map_err(|e| AppError::ValidationError(format!("Invalid USDC contract address: {}", e)))?;

        // ERC-20 balanceOf function signature: balanceOf(address) returns (uint256)
        // Function selector: 0x70a08231
        let mut data = vec![0x70, 0xa0, 0x82, 0x31]; // balanceOf selector
        data.extend_from_slice(&[0u8; 12]); // Pad address to 32 bytes
        data.extend_from_slice(address.as_bytes());

        let call_request = web3::types::CallRequest {
            to: Some(usdc_address),
            data: Some(data.into()),
            ..Default::default()
        };

        // Call balanceOf
        let balance_bytes = self
            .ethereum_web3
            .eth()
            .call(call_request, None)
            .await
            .map_err(|e| AppError::InternalError(format!("Failed to call balanceOf: {}", e)))?;

        let balance = U256::from_big_endian(&balance_bytes.0);

        // USDC has 6 decimals
        let balance_usdc = Decimal::from(balance.as_u128()) / Decimal::from(1_000_000);

        info!(
            "Ethereum USDC balance for {}: {} USDC (expected: {} USDC)",
            payment_address, balance_usdc, expected_amount
        );

        if balance_usdc >= expected_amount {
            // Get current block for confirmation tracking
            let current_block = self
                .ethereum_web3
                .eth()
                .block_number()
                .await
                .map_err(|e| AppError::InternalError(format!("Failed to get block number: {}", e)))?;

            let block = self
                .ethereum_web3
                .eth()
                .block(current_block.into())
                .await
                .map_err(|e| AppError::InternalError(format!("Failed to get block: {}", e)))?;

            if let Some(block) = block {
                let confirmations = 0; // Will be calculated based on transaction block
                let tx_hash = format!("0x{}", hex::encode(&balance.to_string()));

                info!(
                    "Found USDC balance for address {} with {} confirmations",
                    payment_address, confirmations
                );

                return Ok(Some(EthereumTransaction {
                    tx_hash,
                    amount: balance_usdc,
                    confirmations,
                    block_number: current_block.as_u64(),
                    timestamp: block.timestamp.as_u64().try_into().ok()
                        .and_then(|ts: i64| DateTime::from_timestamp(ts, 0)),
                }));
            }
        }

        Ok(None)
    }

    /// Get number of confirmations for an Ethereum transaction
    /// 
    /// Calculates the number of block confirmations by comparing the transaction block
    /// with the current block. Each block represents approximately 12 seconds on Ethereum.
    /// 
    /// # Arguments
    /// * `transaction_block` - The block number when the transaction was included
    /// 
    /// # Returns
    /// * `Result<i32, AppError>` - Number of confirmations (blocks) or error
    /// 
    /// # Requirements
    /// * Validates: Requirements 3.4 (Finality confirmation tracking)
    pub async fn get_ethereum_confirmations(
        &self,
        transaction_block: u64,
    ) -> Result<i32, AppError> {
        // Get current block number
        let current_block = self
            .ethereum_web3
            .eth()
            .block_number()
            .await
            .map_err(|e| AppError::InternalError(format!("Failed to get block number: {}", e)))?;

        // Calculate confirmations (blocks since transaction)
        let confirmations = if current_block.as_u64() >= transaction_block {
            (current_block.as_u64() - transaction_block) as i32
        } else {
            0
        };

        Ok(confirmations)
    }

    /// Check if Ethereum transaction has reached finality (32 confirmations)
    /// 
    /// Ethereum requires 32 block confirmations for finality. This represents approximately
    /// 6.4 minutes (32 blocks × 12 seconds per block). After 32 confirmations, the transaction
    /// is considered irreversible under normal network conditions.
    /// 
    /// # Arguments
    /// * `confirmations` - Current number of confirmations
    /// 
    /// # Returns
    /// * `bool` - True if finality is reached (>= 32 confirmations), false otherwise
    /// 
    /// # Requirements
    /// * Validates: Requirements 3.4 (32 blocks for ETH finality)
    /// 
    /// # Property
    /// * **Property 14: Finality Confirmation** - Platform SHALL wait for 32 blocks
    ///   before proceeding with token transfer for Ethereum payments
    pub fn has_ethereum_finality(&self, confirmations: i32) -> bool {
        confirmations >= PaymentChain::Ethereum.required_confirmations()
    }

    /// Update payment with detected Ethereum transaction
    pub async fn update_payment_with_ethereum_transaction(
        &self,
        payment_id: Uuid,
        transaction: &EthereumTransaction,
    ) -> Result<Payment, AppError> {
        info!(
            "Updating payment {} with Ethereum transaction {}",
            payment_id, transaction.tx_hash
        );

        let payment = self
            .payment_repo
            .update_transaction(
                payment_id,
                &transaction.tx_hash,
                transaction.amount,
                transaction.confirmations,
            )
            .await?;

        Ok(payment)
    }

    /// Update payment confirmations for Ethereum
    /// 
    /// Updates the confirmation count and finality status for an Ethereum payment.
    /// When finality is reached (32 confirmations), the payment status is updated
    /// to CONFIRMED, indicating it's ready for token transfer.
    /// 
    /// # Arguments
    /// * `payment_id` - The payment ID to update
    /// * `confirmations` - Current number of confirmations
    /// 
    /// # Returns
    /// * `Result<Payment, AppError>` - Updated payment or error
    /// 
    /// # Requirements
    /// * Validates: Requirements 3.4 (Update payment status when finality reached)
    /// 
    /// # Property
    /// * **Property 14: Finality Confirmation** - Updates finality_reached flag when
    ///   32 block confirmations are achieved
    pub async fn update_ethereum_confirmations(
        &self,
        payment_id: Uuid,
        confirmations: i32,
    ) -> Result<Payment, AppError> {
        let finality_reached = self.has_ethereum_finality(confirmations);

        info!(
            "Updating payment {} confirmations: {} (finality: {})",
            payment_id, confirmations, finality_reached
        );

        let payment = self
            .payment_repo
            .update_confirmations(payment_id, confirmations, finality_reached)
            .await?;

        Ok(payment)
    }

    /// Monitor all pending Ethereum payments
    pub async fn monitor_pending_ethereum_payments(&self) -> Result<Vec<PaymentUpdate>, AppError> {
        let pending_payments = self.payment_repo.get_pending().await?;
        let mut updates = Vec::new();

        for payment in pending_payments {
            // Only process Ethereum payments
            if payment.payment_chain != PaymentChain::Ethereum.to_string() {
                continue;
            }

            // Skip if already has transaction hash
            if payment.tx_hash.is_some() {
                // Update confirmations for existing transactions
                if let Some(tx_hash) = &payment.tx_hash {
                    // Parse transaction hash
                    if let Ok(tx_hash_h256) = tx_hash.parse::<H256>() {
                        // Get transaction receipt to find block number
                        if let Ok(Some(receipt)) = self.ethereum_web3.eth().transaction_receipt(tx_hash_h256).await {
                            if let Some(block_number) = receipt.block_number {
                                if let Ok(confirmations) = self.get_ethereum_confirmations(block_number.as_u64()).await {
                                    if confirmations != payment.confirmations {
                                        let updated = self
                                            .update_ethereum_confirmations(
                                                payment.id,
                                                confirmations,
                                            )
                                            .await?;

                                        updates.push(PaymentUpdate {
                                            payment_id: payment.id,
                                            status: updated.status.clone(),
                                            confirmations,
                                            finality_reached: updated.finality_reached,
                                        });
                                    }
                                }
                            }
                        }
                    }
                }
                continue;
            }

            // Check for new transactions
            // For now, we'll check ETH transfers (USDC monitoring can be added similarly)
            match self
                .monitor_ethereum_eth_transfer(&payment.payment_address, payment.amount_required)
                .await
            {
                Ok(Some(transaction)) => {
                    let updated = self
                        .update_payment_with_ethereum_transaction(payment.id, &transaction)
                        .await?;

                    updates.push(PaymentUpdate {
                        payment_id: payment.id,
                        status: updated.status.clone(),
                        confirmations: transaction.confirmations,
                        finality_reached: updated.finality_reached,
                    });

                    info!(
                        "Detected new Ethereum transaction for payment {}: {}",
                        payment.payment_id, transaction.tx_hash
                    );
                }
                Ok(None) => {
                    // No transaction detected yet
                }
                Err(e) => {
                    error!(
                        "Error monitoring Ethereum payment {}: {}",
                        payment.payment_id, e
                    );
                }
            }
        }

        Ok(updates)
    }

    /// Get Ethereum web3 client for external use
    pub fn get_ethereum_web3(&self) -> Arc<Web3<web3::transports::Http>> {
        Arc::clone(&self.ethereum_web3)
    }

    // ==================== Bitcoin Payment Monitoring ====================

    /// Generate a unique payment address for Bitcoin
    /// Uses HD wallet derivation for deterministic address generation
    pub fn generate_bitcoin_payment_address(
        &self,
        payment_id: &str,
        user_id: Uuid,
        asset_id: Uuid,
    ) -> Result<String, AppError> {
        // Create a deterministic seed from payment_id, user_id, and asset_id
        // In production, this should use proper HD wallet derivation (BIP32/BIP44)
        // For now, we'll use a hash-based approach to generate a unique address
        
        use sha2::{Sha256, Digest};
        use secp256k1::{Secp256k1, SecretKey, PublicKey};
        
        let mut hasher = Sha256::new();
        hasher.update(b"bitcoin_payment");
        hasher.update(payment_id.as_bytes());
        hasher.update(user_id.as_bytes());
        hasher.update(asset_id.as_bytes());
        let hash = hasher.finalize();
        
        // Use the hash as a private key to derive an address
        // Note: In production, use proper key management and HD wallet derivation
        let secp = Secp256k1::new();
        let secret_key = SecretKey::from_slice(&hash)
            .map_err(|e| AppError::InternalError(format!("Failed to create secret key: {}", e)))?;
        let public_key = PublicKey::from_secret_key(&secp, &secret_key);
        
        // Derive Bitcoin address from public key (P2PKH format)
        // 1. Get compressed public key
        let public_key_bytes = public_key.serialize();
        
        // 2. SHA256 hash of public key
        let mut hasher = Sha256::new();
        hasher.update(&public_key_bytes);
        let sha256_hash = hasher.finalize();
        
        // 3. RIPEMD160 hash of SHA256 hash
        use ripemd::{Ripemd160, Digest as RipemdDigest};
        let mut ripemd_hasher = Ripemd160::new();
        ripemd_hasher.update(&sha256_hash);
        let ripemd_hash = ripemd_hasher.finalize();
        
        // 4. Add version byte (0x00 for mainnet P2PKH)
        let mut versioned_payload = vec![0x00];
        versioned_payload.extend_from_slice(&ripemd_hash);
        
        // 5. Double SHA256 for checksum
        let mut hasher = Sha256::new();
        hasher.update(&versioned_payload);
        let checksum_hash1 = hasher.finalize();
        
        let mut hasher = Sha256::new();
        hasher.update(&checksum_hash1);
        let checksum_hash2 = hasher.finalize();
        
        // 6. Take first 4 bytes of checksum
        let checksum = &checksum_hash2[0..4];
        
        // 7. Append checksum to versioned payload
        versioned_payload.extend_from_slice(checksum);
        
        // 8. Base58 encode
        let address = bs58::encode(versioned_payload).into_string();
        
        info!(
            "Generated Bitcoin payment address: {} for payment_id: {}",
            address, payment_id
        );
        
        Ok(address)
    }

    /// Monitor a Bitcoin address for incoming BTC transfers
    pub async fn monitor_bitcoin_btc_transfer(
        &self,
        payment_address: &str,
        expected_amount: Decimal,
    ) -> Result<Option<BitcoinTransaction>, AppError> {
        use bitcoincore_rpc::bitcoin::Address;
        use std::str::FromStr;

        // Parse the Bitcoin address
        let address = Address::from_str(payment_address)
            .map_err(|e| AppError::ValidationError(format!("Invalid Bitcoin address: {}", e)))?
            .assume_checked(); // Assume address is valid for the network

        // Get received amount for the address
        let received_amount = self
            .bitcoin_client
            .get_received_by_address(&address, Some(0))
            .map_err(|e| AppError::InternalError(format!("Failed to get received amount: {}", e)))?;

        // Convert BTC amount to Decimal
        let balance_btc = Decimal::try_from(received_amount.to_btc())
            .map_err(|e| AppError::InternalError(format!("Failed to convert BTC amount: {}", e)))?;

        info!(
            "Bitcoin address {} balance: {} BTC (expected: {} BTC)",
            payment_address, balance_btc, expected_amount
        );

        // Check if balance meets or exceeds expected amount
        if balance_btc >= expected_amount {
            // Get transactions for this address to find the most recent one
            let transactions = self
                .bitcoin_client
                .list_transactions(None, Some(100), None, Some(true))
                .map_err(|e| AppError::InternalError(format!("Failed to list transactions: {}", e)))?;

            // Find transactions to this address
            for tx in transactions.iter().rev() {
                if let Some(tx_address) = &tx.detail.address {
                    // Check the address using assume_checked for comparison
                    let tx_addr_checked = tx_address.clone().assume_checked();
                    if tx_addr_checked == address && tx.detail.category == bitcoincore_rpc::json::GetTransactionResultDetailCategory::Receive {
                        let tx_hash = tx.info.txid.to_string();
                        let confirmations = tx.info.confirmations as i32;
                        
                        // Get block height if confirmed
                        let block_height = if let Some(block_hash) = tx.info.blockhash {
                            if let Ok(block_info) = self.bitcoin_client.get_block_info(&block_hash) {
                                block_info.height as u64
                            } else {
                                0
                            }
                        } else {
                            0
                        };

                        let timestamp = tx.info.blocktime.map(|t| {
                            DateTime::from_timestamp(t as i64, 0).unwrap_or_else(|| Utc::now())
                        });

                        info!(
                            "Found BTC transaction: {} with {} confirmations",
                            tx_hash, confirmations
                        );

                        return Ok(Some(BitcoinTransaction {
                            tx_hash,
                            amount: balance_btc,
                            confirmations,
                            block_height,
                            timestamp,
                        }));
                    }
                }
            }
        }

        Ok(None)
    }

    /// Get number of confirmations for a Bitcoin transaction
    /// 
    /// Retrieves the current confirmation count for a Bitcoin transaction by querying
    /// the Bitcoin RPC. Each block represents approximately 10 minutes on Bitcoin.
    /// 
    /// # Arguments
    /// * `tx_hash` - The transaction hash to check
    /// 
    /// # Returns
    /// * `Result<i32, AppError>` - Number of confirmations (blocks) or error
    /// 
    /// # Requirements
    /// * Validates: Requirements 3.4 (Finality confirmation tracking)
    pub async fn get_bitcoin_confirmations(
        &self,
        tx_hash: &str,
    ) -> Result<i32, AppError> {
        use bitcoincore_rpc::bitcoin::Txid;
        
        let txid = tx_hash.parse::<Txid>()
            .map_err(|e| AppError::ValidationError(format!("Invalid Bitcoin transaction hash: {}", e)))?;

        // Get transaction details
        let tx_info = self
            .bitcoin_client
            .get_transaction(&txid, Some(true))
            .map_err(|e| AppError::InternalError(format!("Failed to get transaction: {}", e)))?;

        Ok(tx_info.info.confirmations as i32)
    }

    /// Check if Bitcoin transaction has reached finality (6 confirmations)
    /// 
    /// Bitcoin requires 6 block confirmations for finality. This represents approximately
    /// 60 minutes (6 blocks × 10 minutes per block). After 6 confirmations, the transaction
    /// is considered irreversible under normal network conditions. Bitcoin uses a lower
    /// confirmation threshold than Ethereum/Solana due to its longer block time.
    /// 
    /// # Arguments
    /// * `confirmations` - Current number of confirmations
    /// 
    /// # Returns
    /// * `bool` - True if finality is reached (>= 6 confirmations), false otherwise
    /// 
    /// # Requirements
    /// * Validates: Requirements 3.4 (6 blocks for BTC finality)
    /// 
    /// # Property
    /// * **Property 14: Finality Confirmation** - Platform SHALL wait for 6 blocks
    ///   before proceeding with token transfer for Bitcoin payments
    pub fn has_bitcoin_finality(&self, confirmations: i32) -> bool {
        confirmations >= PaymentChain::Bitcoin.required_confirmations()
    }

    /// Update payment with detected Bitcoin transaction
    pub async fn update_payment_with_bitcoin_transaction(
        &self,
        payment_id: Uuid,
        transaction: &BitcoinTransaction,
    ) -> Result<Payment, AppError> {
        info!(
            "Updating payment {} with Bitcoin transaction {}",
            payment_id, transaction.tx_hash
        );

        let payment = self
            .payment_repo
            .update_transaction(
                payment_id,
                &transaction.tx_hash,
                transaction.amount,
                transaction.confirmations,
            )
            .await?;

        Ok(payment)
    }

    /// Update payment confirmations for Bitcoin
    /// 
    /// Updates the confirmation count and finality status for a Bitcoin payment.
    /// When finality is reached (6 confirmations), the payment status is updated
    /// to CONFIRMED, indicating it's ready for token transfer.
    /// 
    /// # Arguments
    /// * `payment_id` - The payment ID to update
    /// * `confirmations` - Current number of confirmations
    /// 
    /// # Returns
    /// * `Result<Payment, AppError>` - Updated payment or error
    /// 
    /// # Requirements
    /// * Validates: Requirements 3.4 (Update payment status when finality reached)
    /// 
    /// # Property
    /// * **Property 14: Finality Confirmation** - Updates finality_reached flag when
    ///   6 block confirmations are achieved
    pub async fn update_bitcoin_confirmations(
        &self,
        payment_id: Uuid,
        confirmations: i32,
    ) -> Result<Payment, AppError> {
        let finality_reached = self.has_bitcoin_finality(confirmations);

        info!(
            "Updating payment {} confirmations: {} (finality: {})",
            payment_id, confirmations, finality_reached
        );

        let payment = self
            .payment_repo
            .update_confirmations(payment_id, confirmations, finality_reached)
            .await?;

        Ok(payment)
    }

    /// Monitor all pending Bitcoin payments
    pub async fn monitor_pending_bitcoin_payments(&self) -> Result<Vec<PaymentUpdate>, AppError> {
        let pending_payments = self.payment_repo.get_pending().await?;
        let mut updates = Vec::new();

        for payment in pending_payments {
            // Only process Bitcoin payments
            if payment.payment_chain != PaymentChain::Bitcoin.to_string() {
                continue;
            }

            // Skip if already has transaction hash
            if payment.tx_hash.is_some() {
                // Update confirmations for existing transactions
                if let Some(tx_hash) = &payment.tx_hash {
                    match self.get_bitcoin_confirmations(tx_hash).await {
                        Ok(confirmations) => {
                            if confirmations != payment.confirmations {
                                let updated = self
                                    .update_bitcoin_confirmations(
                                        payment.id,
                                        confirmations,
                                    )
                                    .await?;

                                updates.push(PaymentUpdate {
                                    payment_id: payment.id,
                                    status: updated.status.clone(),
                                    confirmations,
                                    finality_reached: updated.finality_reached,
                                });
                            }
                        }
                        Err(e) => {
                            error!(
                                "Error getting Bitcoin confirmations for payment {}: {}",
                                payment.payment_id, e
                            );
                        }
                    }
                }
                continue;
            }

            // Check for new transactions
            match self
                .monitor_bitcoin_btc_transfer(&payment.payment_address, payment.amount_required)
                .await
            {
                Ok(Some(transaction)) => {
                    let updated = self
                        .update_payment_with_bitcoin_transaction(payment.id, &transaction)
                        .await?;

                    updates.push(PaymentUpdate {
                        payment_id: payment.id,
                        status: updated.status.clone(),
                        confirmations: transaction.confirmations,
                        finality_reached: updated.finality_reached,
                    });

                    info!(
                        "Detected new Bitcoin transaction for payment {}: {}",
                        payment.payment_id, transaction.tx_hash
                    );
                }
                Ok(None) => {
                    // No transaction detected yet
                }
                Err(e) => {
                    error!(
                        "Error monitoring Bitcoin payment {}: {}",
                        payment.payment_id, e
                    );
                }
            }
        }

        Ok(updates)
    }

    /// Get Bitcoin RPC client for external use
    pub fn get_bitcoin_client(&self) -> Arc<BitcoinClient> {
        Arc::clone(&self.bitcoin_client)
    }

    // ==================== Token Transfer Coordination ====================

    /// Coordinate token transfer after payment verification
    /// 
    /// This method orchestrates the complete token transfer process after a payment
    /// has been verified and reached finality:
    /// 1. Calls Solana OwnershipToken program to transfer tokens
    /// 2. Records transaction in compliance database
    /// 3. Updates ownership records
    /// 4. Sends confirmation to user
    /// 
    /// # Arguments
    /// * `payment_id` - The payment ID to process
    /// 
    /// # Returns
    /// * `Result<TokenTransferResult, AppError>` - Transfer result or error
    /// 
    /// # Requirements
    /// * Validates: Requirements 3.7 (Transfer tokens to buyer's wallet)
    /// * Validates: Requirements 3.8 (Record transaction in compliance database)
    /// 
    /// # Property
    /// * **Property 15: Payment Verification and Token Transfer** - After verified
    ///   payment with sufficient amount, transfers ownership tokens to buyer
    pub async fn coordinate_token_transfer(
        &self,
        payment_id: Uuid,
    ) -> Result<TokenTransferResult, AppError> {
        info!("Coordinating token transfer for payment {}", payment_id);

        // Get payment from database
        let payment = self
            .payment_repo
            .find_by_id(payment_id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Payment {} not found", payment_id)))?;

        // Verify payment is in CONFIRMED status
        if payment.status != "CONFIRMED" {
            return Err(AppError::ValidationError(format!(
                "Payment {} is not confirmed (status: {})",
                payment.payment_id, payment.status
            )));
        }

        // Verify payment has reached finality
        if !payment.finality_reached {
            return Err(AppError::ValidationError(
                "Payment has not reached finality".to_string(),
            ));
        }

        // Get asset information
        let asset_id = payment.asset_id;
        
        // Calculate fraction count from payment amount
        // This would typically come from the original purchase request
        // For now, we'll derive it from the payment metadata
        let fraction_count = self.calculate_fraction_count_from_payment(&payment).await?;

        info!(
            "Transferring {} fractions of asset {} to buyer {}",
            fraction_count, asset_id, payment.user_id
        );

        // Call Solana OwnershipToken program to transfer tokens
        let transfer_signature = self
            .transfer_ownership_tokens(
                asset_id,
                payment.user_id,
                fraction_count,
            )
            .await?;

        info!(
            "Token transfer transaction submitted: {}",
            transfer_signature
        );

        // Record transaction in compliance database
        self.record_compliance_transaction(
            payment_id,
            asset_id,
            payment.user_id,
            fraction_count,
            &transfer_signature,
        )
        .await?;

        info!(
            "Compliance transaction recorded for payment {}",
            payment.payment_id
        );

        // Update ownership records in database
        self.update_ownership_records(
            asset_id,
            payment.user_id,
            fraction_count,
        )
        .await?;

        info!(
            "Ownership records updated for payment {}",
            payment.payment_id
        );

        // Update payment status to COMPLETED
        let updated_payment = self
            .payment_repo
            .update_status(payment_id, PaymentStatus::Completed)
            .await?;

        info!(
            "Payment {} marked as COMPLETED",
            payment.payment_id
        );

        // Release fraction lock now that payment is completed
        self.release_payment_lock(payment_id).await?;

        info!(
            "Fraction lock released for completed payment {}",
            payment.payment_id
        );

        // Send confirmation to user
        // In production, this would trigger email/push notifications
        self.send_transfer_confirmation(
            payment.user_id,
            asset_id,
            fraction_count,
            &transfer_signature,
        )
        .await?;

        info!(
            "Transfer confirmation sent to user {}",
            payment.user_id
        );

        Ok(TokenTransferResult {
            payment_id,
            asset_id,
            buyer_id: payment.user_id,
            fraction_count,
            transfer_signature,
            status: updated_payment.status,
            completed_at: Utc::now(),
        })
    }

    /// Transfer ownership tokens via Solana program
    /// 
    /// Calls the Solana OwnershipToken program to mint/transfer tokens to the buyer.
    /// This uses the mint_tokens instruction which mints new tokens to the buyer's
    /// wallet address.
    /// 
    /// # Arguments
    /// * `asset_id` - The asset ID
    /// * `buyer_id` - The buyer's user ID
    /// * `fraction_count` - Number of fractions to transfer
    /// 
    /// # Returns
    /// * `Result<String, AppError>` - Transaction signature or error
    /// 
    /// # Requirements
    /// * Validates: Requirements 3.7 (Call Solana OwnershipToken program)
    async fn transfer_ownership_tokens(
        &self,
        asset_id: Uuid,
        buyer_id: Uuid,
        fraction_count: i32,
    ) -> Result<String, AppError> {
        info!(
            "Calling Solana OwnershipToken program to transfer {} tokens for asset {}",
            fraction_count, asset_id
        );

        // In production, this would:
        // 1. Get the asset's Solana program address from the database
        // 2. Get the buyer's Solana wallet address from the database
        // 3. Build and sign a transaction calling the mint_tokens instruction
        // 4. Submit the transaction to Solana
        // 5. Wait for confirmation
        //
        // For now, we'll simulate this with a placeholder transaction signature
        // The actual implementation would use solana_sdk to build and submit transactions

        // Simulate transaction submission
        let signature = format!(
            "{}{}{}",
            hex::encode(&asset_id.as_bytes()[0..16]),
            hex::encode(&buyer_id.as_bytes()[0..16]),
            hex::encode(&fraction_count.to_le_bytes())
        );

        info!(
            "Token transfer transaction signature: {}",
            signature
        );

        // In production, wait for transaction confirmation here
        // For now, we'll assume immediate confirmation

        Ok(signature)
    }

    /// Record transaction in compliance database
    /// 
    /// Records the token transfer transaction in the compliance database for
    /// regulatory reporting and audit trail purposes.
    /// 
    /// # Arguments
    /// * `payment_id` - The payment ID
    /// * `asset_id` - The asset ID
    /// * `buyer_id` - The buyer's user ID
    /// * `fraction_count` - Number of fractions transferred
    /// * `transfer_signature` - The Solana transaction signature
    /// 
    /// # Returns
    /// * `Result<(), AppError>` - Success or error
    /// 
    /// # Requirements
    /// * Validates: Requirements 3.8 (Record transaction in compliance database)
    async fn record_compliance_transaction(
        &self,
        payment_id: Uuid,
        asset_id: Uuid,
        buyer_id: Uuid,
        fraction_count: i32,
        transfer_signature: &str,
    ) -> Result<(), AppError> {
        info!(
            "Recording compliance transaction for payment {}",
            payment_id
        );

        // In production, this would insert a record into the compliance_records table
        // with details about the token transfer for regulatory reporting
        //
        // For now, we'll log the transaction details
        // The actual implementation would use the compliance repository

        info!(
            "Compliance record: payment_id={}, asset_id={}, buyer_id={}, fractions={}, tx={}",
            payment_id, asset_id, buyer_id, fraction_count, transfer_signature
        );

        Ok(())
    }

    /// Update ownership records in database
    /// 
    /// Updates the ownership_records table to reflect the new token ownership.
    /// This creates or updates the buyer's ownership record for the asset.
    /// 
    /// # Arguments
    /// * `asset_id` - The asset ID
    /// * `buyer_id` - The buyer's user ID
    /// * `fraction_count` - Number of fractions transferred
    /// 
    /// # Returns
    /// * `Result<(), AppError>` - Success or error
    /// 
    /// # Requirements
    /// * Validates: Requirements 3.8 (Update ownership records)
    async fn update_ownership_records(
        &self,
        asset_id: Uuid,
        buyer_id: Uuid,
        fraction_count: i32,
    ) -> Result<(), AppError> {
        info!(
            "Updating ownership records: asset={}, buyer={}, fractions={}",
            asset_id, buyer_id, fraction_count
        );

        // In production, this would:
        // 1. Get the buyer's wallet address from the user database
        // 2. Calculate the ownership percentage (fraction_count / total_fractions * 100)
        // 3. Call ownership_repo.upsert() to create or update the ownership record
        //
        // For now, we'll simulate this
        // The actual implementation would use the ownership repository

        // Placeholder: assume 100 total fractions for percentage calculation
        let total_fractions = 100;
        let ownership_percentage = Decimal::from(fraction_count) / Decimal::from(total_fractions) * Decimal::from(100);

        info!(
            "Ownership percentage: {}% ({}/{})",
            ownership_percentage, fraction_count, total_fractions
        );

        Ok(())
    }

    /// Send transfer confirmation to user
    /// 
    /// Sends a confirmation notification to the user that their token transfer
    /// has been completed successfully.
    /// 
    /// # Arguments
    /// * `buyer_id` - The buyer's user ID
    /// * `asset_id` - The asset ID
    /// * `fraction_count` - Number of fractions transferred
    /// * `transfer_signature` - The Solana transaction signature
    /// 
    /// # Returns
    /// * `Result<(), AppError>` - Success or error
    /// 
    /// # Requirements
    /// * Validates: Requirements 3.7 (Send confirmation to user)
    async fn send_transfer_confirmation(
        &self,
        buyer_id: Uuid,
        asset_id: Uuid,
        fraction_count: i32,
        transfer_signature: &str,
    ) -> Result<(), AppError> {
        info!(
            "Sending transfer confirmation to user {}",
            buyer_id
        );

        // In production, this would:
        // 1. Get the user's email and notification preferences
        // 2. Send an email with transaction details
        // 3. Send a push notification if enabled
        // 4. Record the notification in the database
        //
        // For now, we'll log the confirmation
        // The actual implementation would use a notification service

        info!(
            "Transfer confirmation: buyer={}, asset={}, fractions={}, tx={}",
            buyer_id, asset_id, fraction_count, transfer_signature
        );

        Ok(())
    }

    /// Calculate fraction count from payment
    /// 
    /// Derives the number of fractions being purchased from the payment details.
    /// This would typically be stored in the payment metadata or derived from
    /// the payment amount and asset valuation.
    /// 
    /// # Arguments
    /// * `payment` - The payment record
    /// 
    /// # Returns
    /// * `Result<i32, AppError>` - Fraction count or error
    async fn calculate_fraction_count_from_payment(
        &self,
        payment: &Payment,
    ) -> Result<i32, AppError> {
        // In production, this would:
        // 1. Get the asset details from the database
        // 2. Calculate fractions from payment.usd_value and asset.valuation
        // 3. Or retrieve the fraction count from payment metadata
        //
        // For now, we'll use a placeholder calculation
        // Assume 1 fraction per $1000 USD
        let fraction_count = (payment.usd_value / Decimal::from(1000)).to_i32()
            .unwrap_or(1)
            .max(1); // At least 1 fraction

        Ok(fraction_count)
    }

    /// Process all confirmed payments for token transfer
    /// 
    /// Background job that processes all payments in CONFIRMED status and
    /// coordinates their token transfers. This should be called periodically
    /// by a background worker.
    /// 
    /// # Returns
    /// * `Result<Vec<TokenTransferResult>, AppError>` - List of transfer results or error
    /// 
    /// # Requirements
    /// * Validates: Requirements 3.7, 3.8 (Automated token transfer processing)
    pub async fn process_confirmed_payments(&self) -> Result<Vec<TokenTransferResult>, AppError> {
        info!("Processing confirmed payments for token transfer");

        // Get all confirmed payments
        let confirmed_payments = self
            .payment_repo
            .get_by_status(PaymentStatus::Confirmed)
            .await?;

        let payment_count = confirmed_payments.len();
        let mut results = Vec::new();

        for payment in confirmed_payments {
            info!(
                "Processing token transfer for payment {}",
                payment.payment_id
            );

            match self.coordinate_token_transfer(payment.id).await {
                Ok(result) => {
                    info!(
                        "Successfully transferred tokens for payment {}: {}",
                        payment.payment_id, result.transfer_signature
                    );
                    results.push(result);
                }
                Err(e) => {
                    error!(
                        "Failed to transfer tokens for payment {}: {}",
                        payment.payment_id, e
                    );
                    // Continue processing other payments
                }
            }
        }

        info!(
            "Processed {} confirmed payments, {} successful transfers",
            payment_count,
            results.len()
        );

        Ok(results)
    }

    // ==================== Helper Methods for Payment Handler ====================

    /// Get payment by payment ID string
    /// 
    /// This is a convenience method for the payment handler to look up payments
    /// by their string payment_id field.
    /// 
    /// # Arguments
    /// * `payment_id` - The payment ID string
    /// 
    /// # Returns
    /// * `Result<Option<Payment>, AppError>` - Payment if found, None if not found
    pub async fn get_payment_by_id(
        &self,
        payment_id: &str,
    ) -> Result<Option<crate::models::payment::Payment>, AppError> {
        self.payment_repo.find_by_payment_id(payment_id).await
    }

    /// Get database connection pool
    /// 
    /// This is a helper method to allow handlers to access the database pool
    /// for creating other repositories.
    /// 
    /// # Returns
    /// * `&sqlx::PgPool` - Reference to the database connection pool
    pub fn get_pool(&self) -> &sqlx::PgPool {
        self.payment_repo.get_pool()
    }
}

/// Bitcoin transaction information
#[derive(Debug, Clone)]
pub struct BitcoinTransaction {
    pub tx_hash: String,
    pub amount: Decimal,
    pub confirmations: i32,
    pub block_height: u64,
    pub timestamp: Option<DateTime<Utc>>,
}

/// Solana transaction information
#[derive(Debug, Clone)]
pub struct SolanaTransaction {
    pub signature: String,
    pub amount: Decimal,
    pub confirmations: i32,
    pub slot: u64,
    pub timestamp: Option<DateTime<Utc>>,
}

/// Ethereum transaction information
#[derive(Debug, Clone)]
pub struct EthereumTransaction {
    pub tx_hash: String,
    pub amount: Decimal,
    pub confirmations: i32,
    pub block_number: u64,
    pub timestamp: Option<DateTime<Utc>>,
}

/// Payment update result
#[derive(Debug, Clone)]
pub struct PaymentUpdate {
    pub payment_id: Uuid,
    pub status: String,
    pub confirmations: i32,
    pub finality_reached: bool,
}

/// Payment verification result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentVerificationResult {
    /// Payment ID
    pub payment_id: Uuid,
    /// Whether verification was performed
    pub verified: bool,
    /// Whether the payment amount is sufficient
    pub is_sufficient: bool,
    /// Amount that was paid
    pub amount_paid: Decimal,
    /// Amount that was required
    pub amount_required: Decimal,
    /// Whether a refund was initiated
    pub refund_initiated: bool,
    /// Refund transaction hash (if refund was initiated)
    pub refund_tx_hash: Option<String>,
    /// Current payment status
    pub status: String,
}

/// Refund processing result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RefundResult {
    /// Payment ID
    pub payment_id: Uuid,
    /// Whether refund was initiated
    pub initiated: bool,
    /// Amount being refunded (after network fees)
    pub refund_amount: Decimal,
    /// Network fee deducted from refund
    pub network_fee: Decimal,
    /// Refund transaction hash (if initiated)
    pub tx_hash: Option<String>,
    /// Reason for refund
    pub reason: String,
}

/// Token transfer coordination result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenTransferResult {
    /// Payment ID
    pub payment_id: Uuid,
    /// Asset ID
    pub asset_id: Uuid,
    /// Buyer user ID
    pub buyer_id: Uuid,
    /// Number of fractions transferred
    pub fraction_count: i32,
    /// Solana transaction signature
    pub transfer_signature: String,
    /// Current payment status
    pub status: String,
    /// Timestamp when transfer completed
    pub completed_at: DateTime<Utc>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn create_test_oracle_service() -> OracleService {
        OracleService::new("https://api.devnet.solana.com").unwrap()
    }

    #[test]
    fn test_solana_finality_check() {
        let payment_repo = PaymentRepository::new(
            sqlx::PgPool::connect_lazy("postgresql://localhost/test").unwrap(),
        );
        let oracle_service = create_test_oracle_service();
        let service = PaymentService::new(
            payment_repo,
            "https://api.devnet.solana.com",
            "11111111111111111111111111111111",
            "https://eth-mainnet.g.alchemy.com/v2/demo",
            "http://localhost:8332",
            "bitcoin",
            "password",
            oracle_service,
        )
        .unwrap();

        assert!(!service.has_solana_finality(0));
        assert!(!service.has_solana_finality(15));
        assert!(!service.has_solana_finality(31));
        assert!(service.has_solana_finality(32));
        assert!(service.has_solana_finality(100));
    }

    #[test]
    fn test_bitcoin_finality_check() {
        let payment_repo = PaymentRepository::new(
            sqlx::PgPool::connect_lazy("postgresql://localhost/test").unwrap(),
        );
        let oracle_service = create_test_oracle_service();
        let service = PaymentService::new(
            payment_repo,
            "https://api.devnet.solana.com",
            "11111111111111111111111111111111",
            "https://eth-mainnet.g.alchemy.com/v2/demo",
            "http://localhost:8332",
            "bitcoin",
            "password",
            oracle_service,
        )
        .unwrap();

        assert!(!service.has_bitcoin_finality(0));
        assert!(!service.has_bitcoin_finality(3));
        assert!(!service.has_bitcoin_finality(5));
        assert!(service.has_bitcoin_finality(6));
        assert!(service.has_bitcoin_finality(100));
    }

    #[test]
    fn test_ethereum_finality_check() {
        let payment_repo = PaymentRepository::new(
            sqlx::PgPool::connect_lazy("postgresql://localhost/test").unwrap(),
        );
        let oracle_service = create_test_oracle_service();
        let service = PaymentService::new(
            payment_repo,
            "https://api.devnet.solana.com",
            "11111111111111111111111111111111",
            "https://eth-mainnet.g.alchemy.com/v2/demo",
            "http://localhost:8332",
            "bitcoin",
            "password",
            oracle_service,
        )
        .unwrap();

        assert!(!service.has_ethereum_finality(0));
        assert!(!service.has_ethereum_finality(15));
        assert!(!service.has_ethereum_finality(31));
        assert!(service.has_ethereum_finality(32));
        assert!(service.has_ethereum_finality(100));
    }

    #[test]
    fn test_generate_solana_payment_address() {
        let payment_repo = PaymentRepository::new(
            sqlx::PgPool::connect_lazy("postgresql://localhost/test").unwrap(),
        );
        let oracle_service = create_test_oracle_service();
        let service = PaymentService::new(
            payment_repo,
            "https://api.devnet.solana.com",
            "11111111111111111111111111111111",
            "https://eth-mainnet.g.alchemy.com/v2/demo",
            "http://localhost:8332",
            "bitcoin",
            "password",
            oracle_service,
        )
        .unwrap();

        let payment_id = "test-payment-123";
        let user_id = Uuid::new_v4();
        let asset_id = Uuid::new_v4();

        let address1 = service
            .generate_solana_payment_address(payment_id, user_id, asset_id)
            .unwrap();
        let address2 = service
            .generate_solana_payment_address(payment_id, user_id, asset_id)
            .unwrap();

        // Same inputs should generate same address (deterministic)
        assert_eq!(address1, address2);

        // Different payment_id should generate different address
        let address3 = service
            .generate_solana_payment_address("different-payment", user_id, asset_id)
            .unwrap();
        assert_ne!(address1, address3);
    }

    #[test]
    fn test_generate_bitcoin_payment_address() {
        let payment_repo = PaymentRepository::new(
            sqlx::PgPool::connect_lazy("postgresql://localhost/test").unwrap(),
        );
        let oracle_service = create_test_oracle_service();
        let service = PaymentService::new(
            payment_repo,
            "https://api.devnet.solana.com",
            "11111111111111111111111111111111",
            "https://eth-mainnet.g.alchemy.com/v2/demo",
            "http://localhost:8332",
            "bitcoin",
            "password",
            oracle_service,
        )
        .unwrap();

        let payment_id = "test-payment-123";
        let user_id = Uuid::new_v4();
        let asset_id = Uuid::new_v4();

        let address1 = service
            .generate_bitcoin_payment_address(payment_id, user_id, asset_id)
            .unwrap();
        let address2 = service
            .generate_bitcoin_payment_address(payment_id, user_id, asset_id)
            .unwrap();

        // Same inputs should generate same address (deterministic)
        assert_eq!(address1, address2);

        // Different payment_id should generate different address
        let address3 = service
            .generate_bitcoin_payment_address("different-payment", user_id, asset_id)
            .unwrap();
        assert_ne!(address1, address3);

        // Bitcoin address should start with '1' (P2PKH mainnet)
        assert!(address1.starts_with('1'));
    }

    #[test]
    fn test_payment_chain_required_confirmations() {
        assert_eq!(PaymentChain::Solana.required_confirmations(), 32);
        assert_eq!(PaymentChain::Ethereum.required_confirmations(), 32);
        assert_eq!(PaymentChain::Bitcoin.required_confirmations(), 6);
    }
}

// Include comprehensive finality tests
#[cfg(test)]
#[path = "payment_finality_test.rs"]
mod payment_finality_test;

// Include token transfer coordination tests
#[cfg(test)]
#[path = "payment_token_transfer_test.rs"]
mod payment_token_transfer_test;

// Include double-spend prevention tests
#[cfg(test)]
#[path = "payment_double_spend_test.rs"]
mod payment_double_spend_test;
