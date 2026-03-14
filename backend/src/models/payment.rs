use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Payment model representing a multi-chain payment transaction
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Payment {
    pub id: Uuid,
    pub payment_id: String,
    pub user_id: Uuid,
    pub asset_id: Uuid,
    pub payment_chain: String,
    pub payment_address: String,
    pub amount_required: Decimal,
    pub amount_paid: Option<Decimal>,
    pub usd_value: Decimal,
    pub tx_hash: Option<String>,
    pub confirmations: i32,
    pub finality_reached: bool,
    pub status: String,
    pub price_snapshot: sqlx::types::JsonValue,
    pub fraction_count: i32,
    pub fractions_locked: bool,
    pub lock_released_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
}

impl Payment {
    /// Get payment chain as enum
    pub fn get_payment_chain(&self) -> Result<PaymentChain, String> {
        match self.payment_chain.as_str() {
            "BITCOIN" => Ok(PaymentChain::Bitcoin),
            "ETHEREUM" => Ok(PaymentChain::Ethereum),
            "SOLANA" => Ok(PaymentChain::Solana),
            _ => Err(format!("Unknown payment chain: {}", self.payment_chain)),
        }
    }

    /// Get payment status as enum
    pub fn get_status(&self) -> Result<PaymentStatus, String> {
        match self.status.as_str() {
            "PENDING" => Ok(PaymentStatus::Pending),
            "DETECTED" => Ok(PaymentStatus::Detected),
            "CONFIRMING" => Ok(PaymentStatus::Confirming),
            "CONFIRMED" => Ok(PaymentStatus::Confirmed),
            "COMPLETED" => Ok(PaymentStatus::Completed),
            "INSUFFICIENT" => Ok(PaymentStatus::Insufficient),
            "EXPIRED" => Ok(PaymentStatus::Expired),
            "REFUNDED" => Ok(PaymentStatus::Refunded),
            "FAILED" => Ok(PaymentStatus::Failed),
            _ => Err(format!("Unknown payment status: {}", self.status)),
        }
    }
}

/// Blockchain network used for payment
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "VARCHAR", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PaymentChain {
    Bitcoin,
    Ethereum,
    Solana,
}

impl std::fmt::Display for PaymentChain {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PaymentChain::Bitcoin => write!(f, "BITCOIN"),
            PaymentChain::Ethereum => write!(f, "ETHEREUM"),
            PaymentChain::Solana => write!(f, "SOLANA"),
        }
    }
}

impl PaymentChain {
    /// Get required confirmations for finality
    /// 
    /// Returns the number of confirmations required for a transaction to be considered
    /// final (irreversible) on each blockchain network.
    /// 
    /// # Finality Requirements
    /// - **Bitcoin**: 6 blocks (~60 minutes)
    ///   - Longer block time (10 min) but fewer confirmations needed
    ///   - Industry standard for high-value transactions
    /// 
    /// - **Ethereum**: 32 blocks (~6.4 minutes)
    ///   - Post-merge finality based on Casper FFG
    ///   - 32 blocks represents 2 epochs
    /// 
    /// - **Solana**: 32 slots (~12.8 seconds)
    ///   - Fast finality due to 400ms slot time
    ///   - 32 slots provides strong probabilistic finality
    /// 
    /// # Returns
    /// * `i32` - Number of confirmations required for finality
    /// 
    /// # Requirements
    /// * Validates: Requirements 3.4 (Chain-specific finality thresholds)
    /// 
    /// # Property
    /// * **Property 14: Finality Confirmation** - Defines the confirmation thresholds
    ///   that the platform SHALL wait for before proceeding with token transfer
    pub fn required_confirmations(&self) -> i32 {
        match self {
            PaymentChain::Bitcoin => 6,
            PaymentChain::Ethereum => 32,
            PaymentChain::Solana => 32,
        }
    }
}

/// Payment processing status
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "VARCHAR", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PaymentStatus {
    Pending,
    Detected,
    Confirming,
    Confirmed,
    Completed,
    Insufficient,
    Expired,
    Refunded,
    Failed,
}

impl std::fmt::Display for PaymentStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PaymentStatus::Pending => write!(f, "PENDING"),
            PaymentStatus::Detected => write!(f, "DETECTED"),
            PaymentStatus::Confirming => write!(f, "CONFIRMING"),
            PaymentStatus::Confirmed => write!(f, "CONFIRMED"),
            PaymentStatus::Completed => write!(f, "COMPLETED"),
            PaymentStatus::Insufficient => write!(f, "INSUFFICIENT"),
            PaymentStatus::Expired => write!(f, "EXPIRED"),
            PaymentStatus::Refunded => write!(f, "REFUNDED"),
            PaymentStatus::Failed => write!(f, "FAILED"),
        }
    }
}

/// Cryptocurrency prices snapshot at payment time
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CryptoPrices {
    pub btc_usd: Decimal,
    pub eth_usd: Decimal,
    pub sol_usd: Decimal,
    pub timestamp: DateTime<Utc>,
    pub sources: Vec<String>,
}

/// Request to create a payment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatePaymentRequest {
    pub asset_id: Uuid,
    pub fraction_count: i32,
    pub payment_chain: PaymentChain,
    pub buyer_address: String,
}

/// Payment address response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentAddressResponse {
    pub payment_id: String,
    pub address: String,
    pub chain: PaymentChain,
    pub amount_required: Decimal,
    pub usd_value: Decimal,
    pub expires_at: DateTime<Utc>,
    pub price_snapshot: CryptoPrices,
}

/// Payment verification result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentVerification {
    pub verified: bool,
    pub tx_hash: String,
    pub confirmations: i32,
    pub finality_reached: bool,
    pub amount_paid: Decimal,
    pub amount_required: Decimal,
    pub price_at_payment: Decimal,
}

impl Payment {
    /// Check if payment has expired
    pub fn is_expired(&self) -> bool {
        Utc::now() > self.expires_at
    }

    /// Check if payment has reached finality
    pub fn has_reached_finality(&self) -> bool {
        self.finality_reached
    }

    /// Check if payment amount is sufficient
    pub fn is_amount_sufficient(&self) -> bool {
        if let Some(paid) = self.amount_paid {
            paid >= self.amount_required
        } else {
            false
        }
    }

    /// Check if payment needs more confirmations
    pub fn needs_more_confirmations(&self) -> bool {
        if let Ok(chain) = self.get_payment_chain() {
            self.confirmations < chain.required_confirmations()
        } else {
            false
        }
    }

    /// Calculate remaining confirmations needed
    pub fn remaining_confirmations(&self) -> i32 {
        if let Ok(chain) = self.get_payment_chain() {
            let required = chain.required_confirmations();
            (required - self.confirmations).max(0)
        } else {
            0
        }
    }

    /// Check if fractions are currently locked
    /// 
    /// Returns true if this payment has fractions locked, preventing other
    /// users from purchasing the same fractions.
    /// 
    /// # Requirements
    /// * Validates: Requirements 3.9 (Check lock status)
    /// 
    /// # Property
    /// * **Property 17: Double-Spend Prevention** - Indicates whether fractions
    ///   are locked for this payment
    pub fn has_locked_fractions(&self) -> bool {
        self.fractions_locked
    }

    /// Check if lock should be released
    /// 
    /// Returns true if the payment is in a terminal state (completed, expired,
    /// failed, refunded) and the lock should be released.
    /// 
    /// # Requirements
    /// * Validates: Requirements 3.9 (Release lock on payment completion or expiration)
    pub fn should_release_lock(&self) -> bool {
        if !self.fractions_locked {
            return false;
        }

        // Release lock if payment is in a terminal state
        matches!(
            self.status.as_str(),
            "COMPLETED" | "EXPIRED" | "FAILED" | "REFUNDED" | "INSUFFICIENT"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn create_test_payment(
        payment_chain: PaymentChain,
        confirmations: i32,
        finality_reached: bool,
        amount_required: Decimal,
        amount_paid: Option<Decimal>,
        expires_at: DateTime<Utc>,
    ) -> Payment {
        let price_snapshot = serde_json::json!({
            "btc_usd": "50000.00",
            "eth_usd": "3000.00",
            "sol_usd": "100.00",
            "timestamp": Utc::now().to_rfc3339(),
            "sources": ["oracle1"]
        });

        Payment {
            id: Uuid::new_v4(),
            payment_id: "test-payment-123".to_string(),
            user_id: Uuid::new_v4(),
            asset_id: Uuid::new_v4(),
            payment_chain: payment_chain.to_string(),
            payment_address: "0xabcdef123456".to_string(),
            amount_required,
            amount_paid,
            usd_value: dec!(1000.00),
            tx_hash: None,
            confirmations,
            finality_reached,
            status: PaymentStatus::Pending.to_string(),
            price_snapshot,
            fraction_count: 10,
            fractions_locked: false,
            lock_released_at: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            expires_at,
        }
    }

    #[test]
    fn test_payment_chain_required_confirmations() {
        assert_eq!(PaymentChain::Bitcoin.required_confirmations(), 6);
        assert_eq!(PaymentChain::Ethereum.required_confirmations(), 32);
        assert_eq!(PaymentChain::Solana.required_confirmations(), 32);
    }

    #[test]
    fn test_is_expired_when_expired() {
        let expires_at = Utc::now() - chrono::Duration::hours(1);
        let payment = create_test_payment(
            PaymentChain::Bitcoin,
            0,
            false,
            dec!(1.0),
            None,
            expires_at,
        );
        assert!(payment.is_expired());
    }

    #[test]
    fn test_is_expired_when_not_expired() {
        let expires_at = Utc::now() + chrono::Duration::hours(1);
        let payment = create_test_payment(
            PaymentChain::Bitcoin,
            0,
            false,
            dec!(1.0),
            None,
            expires_at,
        );
        assert!(!payment.is_expired());
    }

    #[test]
    fn test_has_reached_finality_when_true() {
        let payment = create_test_payment(
            PaymentChain::Bitcoin,
            6,
            true,
            dec!(1.0),
            None,
            Utc::now() + chrono::Duration::hours(1),
        );
        assert!(payment.has_reached_finality());
    }

    #[test]
    fn test_has_reached_finality_when_false() {
        let payment = create_test_payment(
            PaymentChain::Bitcoin,
            3,
            false,
            dec!(1.0),
            None,
            Utc::now() + chrono::Duration::hours(1),
        );
        assert!(!payment.has_reached_finality());
    }

    #[test]
    fn test_is_amount_sufficient_when_sufficient() {
        let payment = create_test_payment(
            PaymentChain::Bitcoin,
            0,
            false,
            dec!(1.0),
            Some(dec!(1.5)),
            Utc::now() + chrono::Duration::hours(1),
        );
        assert!(payment.is_amount_sufficient());
    }

    #[test]
    fn test_is_amount_sufficient_when_insufficient() {
        let payment = create_test_payment(
            PaymentChain::Bitcoin,
            0,
            false,
            dec!(1.0),
            Some(dec!(0.5)),
            Utc::now() + chrono::Duration::hours(1),
        );
        assert!(!payment.is_amount_sufficient());
    }

    #[test]
    fn test_is_amount_sufficient_when_none_paid() {
        let payment = create_test_payment(
            PaymentChain::Bitcoin,
            0,
            false,
            dec!(1.0),
            None,
            Utc::now() + chrono::Duration::hours(1),
        );
        assert!(!payment.is_amount_sufficient());
    }

    #[test]
    fn test_needs_more_confirmations_bitcoin() {
        let payment = create_test_payment(
            PaymentChain::Bitcoin,
            3,
            false,
            dec!(1.0),
            None,
            Utc::now() + chrono::Duration::hours(1),
        );
        assert!(payment.needs_more_confirmations());
    }

    #[test]
    fn test_needs_more_confirmations_when_enough() {
        let payment = create_test_payment(
            PaymentChain::Bitcoin,
            6,
            true,
            dec!(1.0),
            None,
            Utc::now() + chrono::Duration::hours(1),
        );
        assert!(!payment.needs_more_confirmations());
    }

    #[test]
    fn test_remaining_confirmations() {
        let payment = create_test_payment(
            PaymentChain::Bitcoin,
            3,
            false,
            dec!(1.0),
            None,
            Utc::now() + chrono::Duration::hours(1),
        );
        assert_eq!(payment.remaining_confirmations(), 3);
    }

    #[test]
    fn test_remaining_confirmations_when_complete() {
        let payment = create_test_payment(
            PaymentChain::Bitcoin,
            10,
            true,
            dec!(1.0),
            None,
            Utc::now() + chrono::Duration::hours(1),
        );
        assert_eq!(payment.remaining_confirmations(), 0);
    }

    #[test]
    fn test_payment_chain_display() {
        assert_eq!(PaymentChain::Bitcoin.to_string(), "BITCOIN");
        assert_eq!(PaymentChain::Ethereum.to_string(), "ETHEREUM");
        assert_eq!(PaymentChain::Solana.to_string(), "SOLANA");
    }

    #[test]
    fn test_payment_status_display() {
        assert_eq!(PaymentStatus::Pending.to_string(), "PENDING");
        assert_eq!(PaymentStatus::Detected.to_string(), "DETECTED");
        assert_eq!(PaymentStatus::Confirming.to_string(), "CONFIRMING");
        assert_eq!(PaymentStatus::Confirmed.to_string(), "CONFIRMED");
        assert_eq!(PaymentStatus::Completed.to_string(), "COMPLETED");
    }
}
