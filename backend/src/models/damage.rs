use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Damage report for an asset
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct DamageReport {
    pub id: Uuid,
    pub asset_id: Uuid,
    pub booking_id: Option<Uuid>,
    pub reported_by: Uuid,
    pub damage_type: DamageType,
    pub severity: DamageSeverity,
    pub description: String,
    pub estimated_cost: Option<rust_decimal::Decimal>,
    pub photos: Option<serde_json::Value>, // Array of photo URLs (default '[]')
    pub discovery_timestamp: NaiveDateTime,
    pub status: DamageStatus,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

/// Type of damage
#[derive(Debug, Clone, Copy, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "VARCHAR", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DamageType {
    Attributable,    // Caused by specific user
    WearAndTear,     // Normal usage over time
    ForceMajeure,    // Natural disaster, act of God
    Unattributable,  // Unknown cause
}

impl std::fmt::Display for DamageType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DamageType::Attributable => write!(f, "ATTRIBUTABLE"),
            DamageType::WearAndTear => write!(f, "WEAR_AND_TEAR"),
            DamageType::ForceMajeure => write!(f, "FORCE_MAJEURE"),
            DamageType::Unattributable => write!(f, "UNATTRIBUTABLE"),
        }
    }
}

/// Severity of damage
#[derive(Debug, Clone, Copy, Serialize, Deserialize, sqlx::Type, PartialEq, Eq, PartialOrd, Ord)]
#[sqlx(type_name = "VARCHAR", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DamageSeverity {
    Minor,         // < $500
    Moderate,      // $500-$5,000
    Severe,        // $5,000-$50,000
    Catastrophic,  // > $50,000
}

impl std::fmt::Display for DamageSeverity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DamageSeverity::Minor => write!(f, "MINOR"),
            DamageSeverity::Moderate => write!(f, "MODERATE"),
            DamageSeverity::Severe => write!(f, "SEVERE"),
            DamageSeverity::Catastrophic => write!(f, "CATASTROPHIC"),
        }
    }
}

/// Status of damage report
#[derive(Debug, Clone, Copy, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "VARCHAR", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DamageStatus {
    Reported,      // Initial report submitted
    Investigating, // Under investigation
    Assessed,      // Investigation complete, liability determined
    Resolved,      // Payment complete, case closed
    Disputed,      // Under dispute resolution
}

impl std::fmt::Display for DamageStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DamageStatus::Reported => write!(f, "REPORTED"),
            DamageStatus::Investigating => write!(f, "INVESTIGATING"),
            DamageStatus::Assessed => write!(f, "ASSESSED"),
            DamageStatus::Resolved => write!(f, "RESOLVED"),
            DamageStatus::Disputed => write!(f, "DISPUTED"),
        }
    }
}

/// Create damage report request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateDamageReport {
    pub asset_id: Uuid,
    pub booking_id: Option<Uuid>,
    pub reported_by: Uuid,
    pub damage_type: DamageType,
    pub severity: DamageSeverity,
    pub description: String,
    pub estimated_cost: Option<rust_decimal::Decimal>,
    pub photos: Vec<String>, // Photo URLs
    pub discovery_timestamp: NaiveDateTime,
}

/// Update damage report request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateDamageReport {
    pub damage_type: Option<DamageType>,
    pub severity: Option<DamageSeverity>,
    pub description: Option<String>,
    pub estimated_cost: Option<rust_decimal::Decimal>,
    pub photos: Option<Vec<String>>,
    pub status: Option<DamageStatus>,
}

/// Damage investigation record
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct DamageInvestigation {
    pub id: Uuid,
    pub damage_report_id: Uuid,
    pub investigator_id: Option<Uuid>,
    pub investigation_notes: Option<String>,
    pub evidence_collected: Option<serde_json::Value>, // Array of evidence items (default '[]')
    pub liability_score: Option<i32>, // 0-100
    pub recommended_liability: Option<LiabilityType>,
    pub investigation_completed_at: Option<NaiveDateTime>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

/// Type of liability recommendation
#[derive(Debug, Clone, Copy, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "VARCHAR", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum LiabilityType {
    Full,       // Single user fully responsible
    Shared,     // Multiple users share responsibility
    Collective, // All co-owners share equally
}

impl std::fmt::Display for LiabilityType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LiabilityType::Full => write!(f, "FULL"),
            LiabilityType::Shared => write!(f, "SHARED"),
            LiabilityType::Collective => write!(f, "COLLECTIVE"),
        }
    }
}

/// Create investigation request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateInvestigation {
    pub damage_report_id: Uuid,
    pub investigator_id: Uuid,
    pub investigation_notes: Option<String>,
}

/// Update investigation request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateInvestigation {
    pub investigation_notes: Option<String>,
    pub evidence_collected: Option<Vec<serde_json::Value>>,
    pub liability_score: Option<i32>,
    pub recommended_liability: Option<LiabilityType>,
}

/// Liability allocation for a user
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct DamageLiabilityAllocation {
    pub id: Uuid,
    pub damage_report_id: Uuid,
    pub user_id: Uuid,
    pub liability_percentage: rust_decimal::Decimal, // 0.00-100.00
    pub amount_owed: rust_decimal::Decimal,
    pub amount_paid: Option<rust_decimal::Decimal>, // DEFAULT 0
    pub payment_status: PaymentStatus,
    pub payment_plan_months: Option<i32>,
    pub due_date: Option<NaiveDateTime>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

/// Payment status for liability
#[derive(Debug, Clone, Copy, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "VARCHAR", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PaymentStatus {
    Pending,  // Payment not yet made
    Partial,  // Partial payment made
    Paid,     // Fully paid
    Disputed, // Under dispute
}

impl std::fmt::Display for PaymentStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PaymentStatus::Pending => write!(f, "PENDING"),
            PaymentStatus::Partial => write!(f, "PARTIAL"),
            PaymentStatus::Paid => write!(f, "PAID"),
            PaymentStatus::Disputed => write!(f, "DISPUTED"),
        }
    }
}

/// Create liability allocation request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateLiabilityAllocation {
    pub damage_report_id: Uuid,
    pub user_id: Uuid,
    pub liability_percentage: rust_decimal::Decimal,
    pub amount_owed: rust_decimal::Decimal,
    pub payment_plan_months: Option<i32>,
    pub due_date: Option<NaiveDateTime>,
}

/// Security deposit record
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct SecurityDeposit {
    pub id: Uuid,
    pub booking_id: Uuid,
    pub user_id: Uuid,
    pub asset_id: Uuid,
    pub deposit_amount: rust_decimal::Decimal,
    pub status: DepositStatus,
    pub held_at: NaiveDateTime,
    pub released_at: Option<NaiveDateTime>,
    pub applied_to_damage_id: Option<Uuid>,
    pub refund_transaction_hash: Option<String>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

/// Status of security deposit
#[derive(Debug, Clone, Copy, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "VARCHAR", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DepositStatus {
    Held,     // Currently held
    Released, // Released back to user
    Applied,  // Applied to damage costs
    Refunded, // Refunded to user
}

impl std::fmt::Display for DepositStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DepositStatus::Held => write!(f, "HELD"),
            DepositStatus::Released => write!(f, "RELEASED"),
            DepositStatus::Applied => write!(f, "APPLIED"),
            DepositStatus::Refunded => write!(f, "REFUNDED"),
        }
    }
}

/// Create security deposit request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateSecurityDeposit {
    pub booking_id: Uuid,
    pub user_id: Uuid,
    pub asset_id: Uuid,
    pub deposit_amount: rust_decimal::Decimal,
}
