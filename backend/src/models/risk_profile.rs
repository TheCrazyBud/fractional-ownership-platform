use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct UserRiskProfile {
    pub id: Uuid,
    pub user_id: Uuid,
    pub risk_score: i32, // 0-100
    pub risk_level: RiskLevel,
    pub account_age_days: Option<i32>,
    pub login_frequency: Option<rust_decimal::Decimal>,
    pub device_consistency_score: Option<rust_decimal::Decimal>,
    pub location_consistency_score: Option<rust_decimal::Decimal>,
    pub transaction_velocity: Option<rust_decimal::Decimal>,
    pub dispute_count: i32,
    pub fraud_flags: serde_json::Value,
    pub last_calculated_at: NaiveDateTime,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "VARCHAR", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RiskLevel {
    Low,
    Medium,
    High,
    Critical,
}

impl std::fmt::Display for RiskLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RiskLevel::Low => write!(f, "LOW"),
            RiskLevel::Medium => write!(f, "MEDIUM"),
            RiskLevel::High => write!(f, "HIGH"),
            RiskLevel::Critical => write!(f, "CRITICAL"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateRiskProfile {
    pub user_id: Uuid,
    pub risk_score: i32,
    pub risk_level: RiskLevel,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateRiskProfile {
    pub risk_score: Option<i32>,
    pub risk_level: Option<RiskLevel>,
    pub account_age_days: Option<i32>,
    pub login_frequency: Option<rust_decimal::Decimal>,
    pub device_consistency_score: Option<rust_decimal::Decimal>,
    pub location_consistency_score: Option<rust_decimal::Decimal>,
    pub transaction_velocity: Option<rust_decimal::Decimal>,
    pub dispute_count: Option<i32>,
    pub fraud_flags: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct TransactionAnomaly {
    pub id: Uuid,
    pub transaction_id: Uuid,
    pub user_id: Uuid,
    pub anomaly_type: AnomalyType,
    pub confidence_score: rust_decimal::Decimal,
    pub details: serde_json::Value,
    pub status: AnomalyStatus,
    pub action_taken: Option<String>,
    pub reviewed_by: Option<Uuid>,
    pub reviewed_at: Option<NaiveDateTime>,
    pub created_at: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "VARCHAR", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AnomalyType {
    UnusualAmount,
    UnusualTime,
    UnusualLocation,
    RapidTransactions,
    SuspiciousPattern,
    HighRiskCountry,
}

impl std::fmt::Display for AnomalyType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AnomalyType::UnusualAmount => write!(f, "UNUSUAL_AMOUNT"),
            AnomalyType::UnusualTime => write!(f, "UNUSUAL_TIME"),
            AnomalyType::UnusualLocation => write!(f, "UNUSUAL_LOCATION"),
            AnomalyType::RapidTransactions => write!(f, "RAPID_TRANSACTIONS"),
            AnomalyType::SuspiciousPattern => write!(f, "SUSPICIOUS_PATTERN"),
            AnomalyType::HighRiskCountry => write!(f, "HIGH_RISK_COUNTRY"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "VARCHAR", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AnomalyStatus {
    Pending,
    Reviewed,
    ConfirmedFraud,
    FalsePositive,
}

impl std::fmt::Display for AnomalyStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AnomalyStatus::Pending => write!(f, "PENDING"),
            AnomalyStatus::Reviewed => write!(f, "REVIEWED"),
            AnomalyStatus::ConfirmedFraud => write!(f, "CONFIRMED_FRAUD"),
            AnomalyStatus::FalsePositive => write!(f, "FALSE_POSITIVE"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateAnomaly {
    pub transaction_id: Uuid,
    pub user_id: Uuid,
    pub anomaly_type: AnomalyType,
    pub confidence_score: rust_decimal::Decimal,
    pub details: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct DeviceFingerprint {
    pub id: Uuid,
    pub user_id: Uuid,
    pub fingerprint_hash: String,
    pub device_type: Option<String>,
    pub browser: Option<String>,
    pub os: Option<String>,
    pub first_seen_at: NaiveDateTime,
    pub last_seen_at: NaiveDateTime,
    pub is_trusted: bool,
    pub created_at: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateDeviceFingerprint {
    pub user_id: Uuid,
    pub fingerprint_hash: String,
    pub device_type: Option<String>,
    pub browser: Option<String>,
    pub os: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct WhitelistedWallet {
    pub id: Uuid,
    pub user_id: Uuid,
    pub wallet_address: String,
    pub chain: String,
    pub label: Option<String>,
    pub status: WalletStatus,
    pub activation_date: Option<NaiveDateTime>,
    pub added_at: NaiveDateTime,
    pub removed_at: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "VARCHAR", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum WalletStatus {
    Pending,
    Active,
    Removed,
}

impl std::fmt::Display for WalletStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WalletStatus::Pending => write!(f, "PENDING"),
            WalletStatus::Active => write!(f, "ACTIVE"),
            WalletStatus::Removed => write!(f, "REMOVED"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateWhitelistedWallet {
    pub user_id: Uuid,
    pub wallet_address: String,
    pub chain: String,
    pub label: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct WithdrawalRequest {
    pub id: Uuid,
    pub user_id: Uuid,
    pub amount: rust_decimal::Decimal,
    pub currency: String,
    pub destination_wallet: String,
    pub chain: String,
    pub status: WithdrawalStatus,
    pub cooling_until: Option<NaiveDateTime>,
    pub approved_at: Option<NaiveDateTime>,
    pub completed_at: Option<NaiveDateTime>,
    pub transaction_hash: Option<String>,
    pub rejection_reason: Option<String>,
    pub created_at: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "VARCHAR", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum WithdrawalStatus {
    Pending,
    Cooling,
    Approved,
    Rejected,
    Completed,
}

impl std::fmt::Display for WithdrawalStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WithdrawalStatus::Pending => write!(f, "PENDING"),
            WithdrawalStatus::Cooling => write!(f, "COOLING"),
            WithdrawalStatus::Approved => write!(f, "APPROVED"),
            WithdrawalStatus::Rejected => write!(f, "REJECTED"),
            WithdrawalStatus::Completed => write!(f, "COMPLETED"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateWithdrawalRequest {
    pub user_id: Uuid,
    pub amount: rust_decimal::Decimal,
    pub currency: String,
    pub destination_wallet: String,
    pub chain: String,
}
