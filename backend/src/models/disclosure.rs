use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct DisclosureDocument {
    pub id: Uuid,
    pub asset_id: Uuid,
    pub exemption_id: Uuid,
    pub document_type: DocumentType,
    pub filing_period: Option<String>,
    pub document_data: serde_json::Value,
    pub ipfs_hash: Option<String>,
    pub edgar_filing_id: Option<String>,
    pub status: DisclosureStatus,
    pub filing_date: Option<DateTime<Utc>>,
    pub due_date: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "varchar", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DocumentType {
    FormC,
    OfferingCircular,
    AnnualReport,
    SemiAnnualReport,
    MaterialEvent,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "varchar", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DisclosureStatus {
    Draft,
    PendingReview,
    Filed,
    Rejected,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct MaterialEvent {
    pub id: Uuid,
    pub asset_id: Uuid,
    pub event_type: MaterialEventType,
    pub event_description: String,
    pub event_date: DateTime<Utc>,
    pub disclosure_required: bool,
    pub disclosure_document_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "varchar", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MaterialEventType {
    ManagementChange,
    FinancialConditionChange,
    Bankruptcy,
    AssetSale,
    MergerAcquisition,
    RegulatoryAction,
    Litigation,
    Default,
    Other,
}

// Form C data structure (Reg CF)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FormCData {
    pub issuer_name: String,
    pub issuer_ein: String,
    pub issuer_address: Address,
    pub offering_amount: Decimal,
    pub offering_deadline: DateTime<Utc>,
    pub minimum_investment: Decimal,
    pub security_type: String,
    pub use_of_proceeds: String,
    pub financial_statements: FinancialStatements,
    pub risk_factors: Vec<String>,
}

// Offering Circular data structure (Reg A)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OfferingCircularData {
    pub issuer_name: String,
    pub issuer_ein: String,
    pub issuer_address: Address,
    pub offering_amount: Decimal,
    pub tier: String, // "Tier 1" or "Tier 2"
    pub security_type: String,
    pub price_per_share: Decimal,
    pub use_of_proceeds: String,
    pub business_description: String,
    pub management_team: Vec<ManagementMember>,
    pub financial_statements: FinancialStatements,
    pub risk_factors: Vec<String>,
}

// Annual/Semi-Annual Report data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PeriodicReportData {
    pub issuer_name: String,
    pub reporting_period: String,
    pub financial_statements: FinancialStatements,
    pub management_discussion: String,
    pub material_changes: Vec<String>,
    pub legal_proceedings: Vec<String>,
}

// Material Event disclosure data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaterialEventDisclosureData {
    pub issuer_name: String,
    pub event_type: MaterialEventType,
    pub event_date: DateTime<Utc>,
    pub event_description: String,
    pub impact_analysis: String,
    pub remedial_actions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Address {
    pub street: String,
    pub city: String,
    pub state: String,
    pub zip: String,
    pub country: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FinancialStatements {
    pub balance_sheet: BalanceSheet,
    pub income_statement: IncomeStatement,
    pub cash_flow_statement: CashFlowStatement,
    pub audit_status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BalanceSheet {
    pub total_assets: Decimal,
    pub total_liabilities: Decimal,
    pub shareholders_equity: Decimal,
    pub as_of_date: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IncomeStatement {
    pub revenue: Decimal,
    pub expenses: Decimal,
    pub net_income: Decimal,
    pub period_start: DateTime<Utc>,
    pub period_end: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CashFlowStatement {
    pub operating_activities: Decimal,
    pub investing_activities: Decimal,
    pub financing_activities: Decimal,
    pub net_cash_flow: Decimal,
    pub period_start: DateTime<Utc>,
    pub period_end: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManagementMember {
    pub name: String,
    pub title: String,
    pub biography: String,
    pub compensation: Option<Decimal>,
}

// Request/Response DTOs
#[derive(Debug, Deserialize)]
pub struct CreateDisclosureRequest {
    pub asset_id: Uuid,
    pub exemption_id: Uuid,
    pub document_type: DocumentType,
    pub filing_period: Option<String>,
    pub document_data: serde_json::Value,
}

#[derive(Debug, Deserialize)]
pub struct RecordMaterialEventRequest {
    pub asset_id: Uuid,
    pub event_type: MaterialEventType,
    pub event_description: String,
    pub event_date: DateTime<Utc>,
    pub disclosure_required: bool,
}

#[derive(Debug, Serialize)]
pub struct DisclosureResponse {
    pub id: Uuid,
    pub asset_id: Uuid,
    pub document_type: DocumentType,
    pub status: DisclosureStatus,
    pub filing_date: Option<DateTime<Utc>>,
    pub due_date: Option<DateTime<Utc>>,
    pub edgar_filing_id: Option<String>,
}
