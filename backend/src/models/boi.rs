// Beneficial Ownership Information (BOI) Models
// Corporate Transparency Act (CTA) Compliance

use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Beneficial Owner
/// Represents an individual who owns 25%+ or has substantial control over an SPV
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct BeneficialOwner {
    pub id: Uuid,
    pub spv_id: Uuid,
    pub user_id: Option<Uuid>,
    pub ownership_percentage: Decimal,
    pub has_substantial_control: bool,
    pub control_description: Option<String>,
    
    // Personal Information
    pub full_name: String,
    pub date_of_birth: NaiveDate,
    
    // Address
    pub address_line1: String,
    pub address_line2: Option<String>,
    pub city: String,
    pub state: String,
    pub postal_code: String,
    pub country: String,
    
    // Identification
    pub id_type: String,
    pub id_number: String,
    pub id_issuing_jurisdiction: String,
    pub id_document_url: Option<String>,
    
    // Metadata
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Create Beneficial Owner Request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateBeneficialOwnerRequest {
    pub spv_id: Uuid,
    pub user_id: Option<Uuid>,
    pub ownership_percentage: Decimal,
    pub has_substantial_control: bool,
    pub control_description: Option<String>,
    pub full_name: String,
    pub date_of_birth: NaiveDate,
    pub address_line1: String,
    pub address_line2: Option<String>,
    pub city: String,
    pub state: String,
    pub postal_code: String,
    pub country: String,
    pub id_type: String,
    pub id_number: String,
    pub id_issuing_jurisdiction: String,
    pub id_document_url: Option<String>,
}

/// BOI Report
/// Represents a FinCEN Beneficial Ownership Information report
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct BOIReport {
    pub id: Uuid,
    pub spv_id: Uuid,
    pub report_type: String,
    pub filing_date: Option<DateTime<Utc>>,
    pub fincen_id: Option<String>,
    pub confirmation_number: Option<String>,
    pub report_data: serde_json::Value,
    pub status: String,
    pub submission_response: Option<serde_json::Value>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// BOI Report Type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BOIReportType {
    /// Initial filing for new SPV
    Initial,
    /// Update filing for ownership changes
    Update,
    /// Correction filing for errors
    Correction,
}

impl BOIReportType {
    pub fn as_str(&self) -> &'static str {
        match self {
            BOIReportType::Initial => "INITIAL",
            BOIReportType::Update => "UPDATE",
            BOIReportType::Correction => "CORRECTION",
        }
    }
}

impl std::fmt::Display for BOIReportType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// BOI Report Status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BOIReportStatus {
    /// Report is being prepared
    Draft,
    /// Report has been submitted to FinCEN
    Submitted,
    /// Report has been accepted by FinCEN
    Accepted,
    /// Report has been rejected by FinCEN
    Rejected,
}

impl BOIReportStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            BOIReportStatus::Draft => "DRAFT",
            BOIReportStatus::Submitted => "SUBMITTED",
            BOIReportStatus::Accepted => "ACCEPTED",
            BOIReportStatus::Rejected => "REJECTED",
        }
    }
}

impl std::fmt::Display for BOIReportStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Create BOI Report Request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateBOIReportRequest {
    pub spv_id: Uuid,
    pub report_type: BOIReportType,
}

/// BOI Report Data
/// Structure matching FinCEN BOI report format
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BOIReportData {
    pub reporting_company: ReportingCompany,
    pub beneficial_owners: Vec<BeneficialOwnerInfo>,
    pub report_metadata: ReportMetadata,
}

/// Reporting Company Information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportingCompany {
    pub legal_name: String,
    pub alternate_names: Vec<String>,
    pub tax_id_type: String,
    pub tax_id_number: String,
    pub jurisdiction_of_formation: String,
    pub formation_date: NaiveDate,
    pub address: Address,
}

/// Beneficial Owner Information for FinCEN
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BeneficialOwnerInfo {
    pub full_name: String,
    pub date_of_birth: NaiveDate,
    pub address: Address,
    pub identification: IdentificationDocument,
    pub ownership_percentage: Option<Decimal>,
    pub has_substantial_control: bool,
    pub control_description: Option<String>,
}

/// Address Information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Address {
    pub address_line1: String,
    pub address_line2: Option<String>,
    pub city: String,
    pub state: String,
    pub postal_code: String,
    pub country: String,
}

/// Identification Document
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IdentificationDocument {
    pub id_type: String,
    pub id_number: String,
    pub issuing_jurisdiction: String,
    pub document_image_url: Option<String>,
}

/// Report Metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportMetadata {
    pub report_type: String,
    pub filing_date: DateTime<Utc>,
    pub filer_name: String,
    pub filer_contact: String,
}

/// Ownership Change Event
/// Represents a change in SPV ownership that may trigger BOI reporting
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OwnershipChange {
    pub spv_id: Uuid,
    pub change_date: DateTime<Utc>,
    pub old_owners: Vec<OwnershipSnapshot>,
    pub new_owners: Vec<OwnershipSnapshot>,
    pub requires_boi_update: bool,
}

/// Ownership Snapshot
/// Snapshot of ownership at a point in time
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OwnershipSnapshot {
    pub user_id: Uuid,
    pub ownership_percentage: Decimal,
    pub has_substantial_control: bool,
}

impl From<&BeneficialOwner> for BeneficialOwnerInfo {
    fn from(owner: &BeneficialOwner) -> Self {
        BeneficialOwnerInfo {
            full_name: owner.full_name.clone(),
            date_of_birth: owner.date_of_birth,
            address: Address {
                address_line1: owner.address_line1.clone(),
                address_line2: owner.address_line2.clone(),
                city: owner.city.clone(),
                state: owner.state.clone(),
                postal_code: owner.postal_code.clone(),
                country: owner.country.clone(),
            },
            identification: IdentificationDocument {
                id_type: owner.id_type.clone(),
                id_number: owner.id_number.clone(),
                issuing_jurisdiction: owner.id_issuing_jurisdiction.clone(),
                document_image_url: owner.id_document_url.clone(),
            },
            ownership_percentage: Some(owner.ownership_percentage),
            has_substantial_control: owner.has_substantial_control,
            control_description: owner.control_description.clone(),
        }
    }
}
