use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct TaxDocument {
    pub id: Uuid,
    pub user_id: Uuid,
    pub tax_year: i32,
    pub document_type: String,
    pub document_data: serde_json::Value,
    pub pdf_url: Option<String>,
    pub irs_filing_id: Option<String>,
    pub status: String,
    pub generated_at: Option<DateTime<Utc>>,
    pub filed_at: Option<DateTime<Utc>>,
    pub delivered_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct DividendDistribution {
    pub id: Uuid,
    pub user_id: Uuid,
    pub asset_id: Uuid,
    pub distribution_date: NaiveDate,
    pub amount: Decimal,
    pub distribution_type: String,
    pub tax_year: i32,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct SecuritiesSale {
    pub id: Uuid,
    pub user_id: Uuid,
    pub asset_id: Uuid,
    pub sale_date: NaiveDate,
    pub quantity: Decimal,
    pub sale_price: Decimal,
    pub cost_basis: Decimal,
    pub gain_loss: Decimal,
    pub holding_period: String,
    pub tax_year: i32,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Form1099Div {
    pub payer_tin: String,
    pub payer_name: String,
    pub recipient_tin: String,
    pub recipient_name: String,
    pub recipient_address: String,
    pub ordinary_dividends: Decimal,
    pub qualified_dividends: Decimal,
    pub total_capital_gain: Decimal,
    pub tax_year: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduleK1 {
    pub partnership_tin: String,
    pub partnership_name: String,
    pub partner_tin: String,
    pub partner_name: String,
    pub partner_address: String,
    pub partner_share_percentage: Decimal,
    pub ordinary_income: Decimal,
    pub rental_income: Decimal,
    pub interest_income: Decimal,
    pub tax_year: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Form1099B {
    pub payer_tin: String,
    pub payer_name: String,
    pub recipient_tin: String,
    pub recipient_name: String,
    pub recipient_address: String,
    pub sales: Vec<SecuritiesSaleDetail>,
    pub tax_year: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecuritiesSaleDetail {
    pub description: String,
    pub date_acquired: NaiveDate,
    pub date_sold: NaiveDate,
    pub proceeds: Decimal,
    pub cost_basis: Decimal,
    pub gain_loss: Decimal,
    pub short_term: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaxCorrections {
    pub reason: String,
    pub corrected_fields: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TaxDocumentType {
    Form1099Div,
    ScheduleK1,
    Form1099B,
}

impl TaxDocumentType {
    pub fn as_str(&self) -> &str {
        match self {
            TaxDocumentType::Form1099Div => "1099_DIV",
            TaxDocumentType::ScheduleK1 => "K1",
            TaxDocumentType::Form1099B => "1099_B",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TaxDocumentStatus {
    Draft,
    Generated,
    Filed,
    Delivered,
}

impl TaxDocumentStatus {
    pub fn as_str(&self) -> &str {
        match self {
            TaxDocumentStatus::Draft => "DRAFT",
            TaxDocumentStatus::Generated => "GENERATED",
            TaxDocumentStatus::Filed => "FILED",
            TaxDocumentStatus::Delivered => "DELIVERED",
        }
    }
}
