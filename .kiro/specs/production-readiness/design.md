# Design Document: Production Readiness

## Overview

This design document specifies the complete production readiness implementation for the co-ownership marketplace platform. It addresses eight critical compliance systems, comprehensive testing infrastructure, security hardening, and operational readiness required for legal and secure platform operation.

The implementation builds upon existing infrastructure (accredited investor models, securities exemption models, risk scoring, KYC/AML) and adds missing compliance enforcement, regulatory reporting, testing, and operational capabilities.

### Design Goals

1. **Legal Compliance**: Implement all required securities law compliance systems
2. **Security Assurance**: Complete security audits and fix all critical vulnerabilities
3. **Quality Assurance**: Achieve comprehensive test coverage and passing test suites
4. **Operational Readiness**: Establish team, procedures, and infrastructure for production operations
5. **Regulatory Reporting**: Automate all required regulatory filings and disclosures
6. **Scalability Validation**: Verify platform performance under production load

### Architecture Principles

- **Compliance-First**: All features must support regulatory requirements
- **Audit Trail**: Maintain complete records of all compliance actions
- **Fail-Safe**: Default to rejecting transactions when compliance checks fail
- **Automation**: Automate regulatory filings and reporting where possible
- **Separation of Concerns**: Isolate compliance logic from business logic
- **Extensibility**: Design for future regulatory changes

## Architecture

### System Context


```mermaid
graph TB
    subgraph "External Systems"
        SEC[SEC EDGAR]
        FinCEN[FinCEN BSA E-Filing]
        IRS[IRS FIRE]
        VerifyInv[VerifyInvestor API]
        StatePortals[State Blue Sky Portals]
    end
    
    subgraph "Platform Services"
        ExemptionSvc[Securities Exemption Service]
        AccreditedSvc[Accredited Investor Service]
        LimitsSvc[Investment Limits Service]
        BOISvc[BOI Reporting Service]
        SARSvc[SAR Filing Service]
        DisclosureSvc[Disclosure Service]
        TaxSvc[Tax Reporting Service]
        BlueSky[Blue Sky Compliance Service]
    end
    
    subgraph "Core Platform"
        AssetSvc[Asset Service]
        PaymentSvc[Payment Service]
        UserSvc[User Service]
        ComplianceSvc[Compliance Service]
    end
    
    subgraph "Data Layer"
        DB[(PostgreSQL)]
        IPFS[IPFS Storage]
    end
    
    AssetSvc --> ExemptionSvc
    PaymentSvc --> LimitsSvc
    UserSvc --> AccreditedSvc
    ComplianceSvc --> SARSvc
    
    ExemptionSvc --> SEC
    AccreditedSvc --> VerifyInv
    BOISvc --> FinCEN
    SARSvc --> FinCEN
    DisclosureSvc --> SEC
    TaxSvc --> IRS
    BlueSky --> StatePortals
    
    ExemptionSvc --> DB
    AccreditedSvc --> DB
    LimitsSvc --> DB
    BOISvc --> DB
    SARSvc --> DB
    DisclosureSvc --> IPFS
    TaxSvc --> DB
    BlueSky --> DB
```

### Component Architecture

The production readiness implementation consists of eight major compliance services, testing infrastructure, and operational systems:



**Compliance Services Layer**:
1. Securities Exemption System - Manages federal exemption strategies
2. Accredited Investor Service - Verifies investor accreditation status
3. Investment Limits Enforcer - Enforces investment amount restrictions
4. BOI Reporter - Reports beneficial ownership to FinCEN
5. SAR System - Detects and files suspicious activity reports
6. Disclosure Engine - Generates and files ongoing disclosures
7. Tax Reporter - Generates and files investor tax documents
8. Blue Sky Tracker - Manages state-level securities compliance

**Testing Infrastructure**:
- Backend unit test suite (70%+ coverage)
- Integration test suite (cross-service workflows)
- Frontend E2E test suite (critical user flows)
- Load testing infrastructure (performance validation)
- Property-based test framework (optional)

**Security Infrastructure**:
- Third-party security audit (OtterSec/Neodyme)
- Vulnerability remediation tracking
- Penetration testing results
- Security sign-off documentation

**Operational Infrastructure**:
- Team roles and responsibilities
- Incident response runbooks
- On-call rotation system
- Support ticketing system
- Knowledge base and documentation

## Components and Interfaces

### 1. Securities Exemption System



**Purpose**: Manage securities exemption strategies for each asset offering to ensure federal securities law compliance.

**Database Schema**:
```sql
-- Extends existing securities_exemptions table
ALTER TABLE securities_exemptions ADD COLUMN IF NOT EXISTS exemption_rules JSONB;
ALTER TABLE securities_exemptions ADD COLUMN IF NOT EXISTS state_filing_status JSONB;
ALTER TABLE securities_exemptions ADD COLUMN IF NOT EXISTS edgar_filing_id VARCHAR(255);
ALTER TABLE securities_exemptions ADD COLUMN IF NOT EXISTS filing_confirmation JSONB;

-- Track offering amounts per exemption
CREATE TABLE IF NOT EXISTS offering_amounts (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    exemption_id UUID NOT NULL REFERENCES securities_exemptions(id),
    investor_id UUID NOT NULL REFERENCES users(id),
    amount DECIMAL(20, 2) NOT NULL,
    transaction_date TIMESTAMP NOT NULL,
    created_at TIMESTAMP DEFAULT NOW()
);

CREATE INDEX idx_offering_amounts_exemption ON offering_amounts(exemption_id);
CREATE INDEX idx_offering_amounts_investor ON offering_amounts(investor_id);
```

**Service Interface**:
```rust
pub struct SecuritiesExemptionService {
    repository: SecuritiesExemptionRepository,
    edgar_client: EdgarClient,
    state_filing_client: StateFilingClient,
}

impl SecuritiesExemptionService {
    // Create exemption strategy for asset
    pub async fn create_exemption(
        &self,
        asset_id: Uuid,
        exemption_type: ExemptionType,
        max_offering_amount: Decimal,
        state_registrations: Vec<String>,
    ) -> Result<SecuritiesExemption, AppError>;
    
    // Generate Form D filing data
    pub async fn generate_form_d(
        &self,
        exemption_id: Uuid,
    ) -> Result<FormDFilingData, AppError>;
    
    // Submit Form D to SEC EDGAR
    pub async fn file_form_d(
        &self,
        exemption_id: Uuid,
        filing_data: FormDFilingData,
    ) -> Result<String, AppError>; // Returns filing ID
    
    // Track offering amount
    pub async fn record_offering_amount(
        &self,
        exemption_id: Uuid,
        investor_id: Uuid,
        amount: Decimal,
    ) -> Result<(), AppError>;
    
    // Check if offering can accept investment
    pub async fn can_accept_investment(
        &self,
        exemption_id: Uuid,
        amount: Decimal,
    ) -> Result<bool, AppError>;
    
    // Get required state registrations
    pub async fn get_required_state_registrations(
        &self,
        exemption_id: Uuid,
    ) -> Result<Vec<StateRegistration>, AppError>;
}
```

**Integration Points**:
- SEC EDGAR API for Form D electronic filing
- State blue sky portals for state-specific filings
- Asset service for exemption strategy selection
- Payment service for offering amount tracking

### 2. Complete Accredited Investor Verification



**Purpose**: Complete the existing accredited investor verification implementation with third-party integration and automated expiration tracking.

**Database Schema** (extends existing):
```sql
-- Add third-party verification tracking
ALTER TABLE accredited_investor_verifications 
    ADD COLUMN IF NOT EXISTS third_party_verification_id VARCHAR(255),
    ADD COLUMN IF NOT EXISTS third_party_response JSONB,
    ADD COLUMN IF NOT EXISTS rejection_reason TEXT,
    ADD COLUMN IF NOT EXISTS reviewer_id UUID REFERENCES users(id),
    ADD COLUMN IF NOT EXISTS reviewed_at TIMESTAMP;

-- Track verification expiration checks
CREATE TABLE IF NOT EXISTS verification_expiration_checks (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    verification_id UUID NOT NULL REFERENCES accredited_investor_verifications(id),
    check_date TIMESTAMP NOT NULL,
    was_expired BOOLEAN NOT NULL,
    action_taken VARCHAR(50),
    created_at TIMESTAMP DEFAULT NOW()
);
```

**Enhanced Service Interface**:
```rust
pub struct AccreditedInvestorService {
    repository: AccreditedInvestorRepository,
    verify_investor_client: VerifyInvestorClient,
    notification_service: NotificationService,
}

impl AccreditedInvestorService {
    // Existing methods from current implementation...
    
    // NEW: Integrate with VerifyInvestor API
    pub async fn verify_with_verify_investor(
        &self,
        verification_id: Uuid,
    ) -> Result<VerificationResult, AppError>;
    
    // NEW: Automated expiration checking (background job)
    pub async fn check_and_expire_verifications(
        &self,
    ) -> Result<Vec<Uuid>, AppError>;
    
    // NEW: Send expiration warnings
    pub async fn send_expiration_warnings(
        &self,
        days_before: i64,
    ) -> Result<u64, AppError>;
    
    // NEW: Bulk verification status check
    pub async fn check_verification_status_bulk(
        &self,
        user_ids: Vec<Uuid>,
    ) -> Result<HashMap<Uuid, bool>, AppError>;
}
```

**VerifyInvestor Integration**:
```rust
pub struct VerifyInvestorClient {
    api_key: String,
    base_url: String,
    http_client: reqwest::Client,
}

impl VerifyInvestorClient {
    pub async fn create_verification_request(
        &self,
        user_data: UserVerificationData,
        method: VerificationMethod,
    ) -> Result<String, AppError>; // Returns verification ID
    
    pub async fn check_verification_status(
        &self,
        verification_id: &str,
    ) -> Result<VerificationStatus, AppError>;
    
    pub async fn get_verification_result(
        &self,
        verification_id: &str,
    ) -> Result<VerificationResult, AppError>;
}
```

### 3. Investment Limits Enforcement



**Purpose**: Enforce investment amount restrictions based on exemption type and investor accreditation status.

**Database Schema**:
```sql
CREATE TABLE IF NOT EXISTS investment_limits (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id),
    exemption_type VARCHAR(50) NOT NULL,
    annual_income DECIMAL(20, 2),
    net_worth DECIMAL(20, 2),
    calculated_limit DECIMAL(20, 2) NOT NULL,
    period_start DATE NOT NULL,
    period_end DATE NOT NULL,
    created_at TIMESTAMP DEFAULT NOW(),
    updated_at TIMESTAMP DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS investment_limit_tracking (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id),
    asset_id UUID NOT NULL REFERENCES assets(id),
    exemption_id UUID NOT NULL REFERENCES securities_exemptions(id),
    investment_amount DECIMAL(20, 2) NOT NULL,
    cumulative_amount DECIMAL(20, 2) NOT NULL,
    limit_at_time DECIMAL(20, 2) NOT NULL,
    within_limit BOOLEAN NOT NULL,
    investment_date TIMESTAMP NOT NULL,
    created_at TIMESTAMP DEFAULT NOW()
);

CREATE INDEX idx_investment_limits_user ON investment_limits(user_id);
CREATE INDEX idx_investment_tracking_user ON investment_limit_tracking(user_id);
CREATE INDEX idx_investment_tracking_period ON investment_limit_tracking(investment_date);
```

**Service Interface**:
```rust
pub struct InvestmentLimitsService {
    repository: InvestmentLimitsRepository,
    accredited_service: AccreditedInvestorService,
    exemption_service: SecuritiesExemptionService,
}

impl InvestmentLimitsService {
    // Calculate investment limit for user under specific exemption
    pub async fn calculate_investment_limit(
        &self,
        user_id: Uuid,
        exemption_type: ExemptionType,
        annual_income: Option<Decimal>,
        net_worth: Option<Decimal>,
    ) -> Result<Decimal, AppError>;
    
    // Check if investment is within limits
    pub async fn check_investment_eligibility(
        &self,
        user_id: Uuid,
        asset_id: Uuid,
        amount: Decimal,
    ) -> Result<EligibilityResult, AppError>;
    
    // Get remaining investment capacity
    pub async fn get_remaining_capacity(
        &self,
        user_id: Uuid,
        exemption_type: ExemptionType,
    ) -> Result<Decimal, AppError>;
    
    // Record investment for limit tracking
    pub async fn record_investment(
        &self,
        user_id: Uuid,
        asset_id: Uuid,
        exemption_id: Uuid,
        amount: Decimal,
    ) -> Result<(), AppError>;
    
    // Get investment history for period
    pub async fn get_investment_history(
        &self,
        user_id: Uuid,
        period_start: DateTime<Utc>,
        period_end: DateTime<Utc>,
    ) -> Result<Vec<InvestmentRecord>, AppError>;
}

pub struct EligibilityResult {
    pub eligible: bool,
    pub reason: Option<String>,
    pub current_limit: Decimal,
    pub invested_amount: Decimal,
    pub remaining_capacity: Decimal,
}
```

**Limit Calculation Logic**:
```rust
impl InvestmentLimitsService {
    fn calculate_reg_a_tier2_limit(
        &self,
        is_accredited: bool,
        annual_income: Decimal,
        net_worth: Decimal,
    ) -> Decimal {
        if is_accredited {
            Decimal::MAX // No limit for accredited
        } else {
            // 10% of greater of annual income or net worth
            let greater = annual_income.max(net_worth);
            greater * Decimal::from_str("0.10").unwrap()
        }
    }
    
    fn calculate_reg_cf_limit(
        &self,
        annual_income: Decimal,
        net_worth: Decimal,
    ) -> Decimal {
        let threshold = Decimal::from(124_000);
        
        if annual_income < threshold && net_worth < threshold {
            // Greater of $2,500 or 5% of lesser of income/net worth
            let lesser = annual_income.min(net_worth);
            let five_percent = lesser * Decimal::from_str("0.05").unwrap();
            five_percent.max(Decimal::from(2_500))
        } else {
            // 10% of lesser of income or net worth
            let lesser = annual_income.min(net_worth);
            lesser * Decimal::from_str("0.10").unwrap()
        }
    }
}
```

### 4. Beneficial Ownership Reporting (CTA Compliance)



**Purpose**: Report beneficial ownership information to FinCEN as required by the Corporate Transparency Act.

**Database Schema**:
```sql
CREATE TABLE IF NOT EXISTS beneficial_owners (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    spv_id UUID NOT NULL REFERENCES spvs(id),
    user_id UUID REFERENCES users(id),
    ownership_percentage DECIMAL(5, 2) NOT NULL,
    has_substantial_control BOOLEAN NOT NULL DEFAULT FALSE,
    control_description TEXT,
    full_name VARCHAR(255) NOT NULL,
    date_of_birth DATE NOT NULL,
    address_line1 VARCHAR(255) NOT NULL,
    address_line2 VARCHAR(255),
    city VARCHAR(100) NOT NULL,
    state VARCHAR(50) NOT NULL,
    postal_code VARCHAR(20) NOT NULL,
    country VARCHAR(2) NOT NULL,
    id_type VARCHAR(50) NOT NULL,
    id_number VARCHAR(100) NOT NULL,
    id_issuing_jurisdiction VARCHAR(100) NOT NULL,
    id_document_url TEXT,
    created_at TIMESTAMP DEFAULT NOW(),
    updated_at TIMESTAMP DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS boi_reports (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    spv_id UUID NOT NULL REFERENCES spvs(id),
    report_type VARCHAR(50) NOT NULL, -- 'INITIAL', 'UPDATE', 'CORRECTION'
    filing_date TIMESTAMP,
    fincen_id VARCHAR(255),
    confirmation_number VARCHAR(255),
    report_data JSONB NOT NULL,
    status VARCHAR(50) NOT NULL, -- 'DRAFT', 'SUBMITTED', 'ACCEPTED', 'REJECTED'
    submission_response JSONB,
    created_at TIMESTAMP DEFAULT NOW(),
    updated_at TIMESTAMP DEFAULT NOW()
);

CREATE INDEX idx_beneficial_owners_spv ON beneficial_owners(spv_id);
CREATE INDEX idx_beneficial_owners_user ON beneficial_owners(user_id);
CREATE INDEX idx_boi_reports_spv ON boi_reports(spv_id);
CREATE INDEX idx_boi_reports_status ON boi_reports(status);
```

**Service Interface**:
```rust
pub struct BOIReportingService {
    repository: BOIRepository,
    spv_repository: SPVRepository,
    fincen_client: FinCENClient,
}

impl BOIReportingService {
    // Identify beneficial owners for SPV
    pub async fn identify_beneficial_owners(
        &self,
        spv_id: Uuid,
    ) -> Result<Vec<BeneficialOwner>, AppError>;
    
    // Generate BOI report
    pub async fn generate_boi_report(
        &self,
        spv_id: Uuid,
        report_type: BOIReportType,
    ) -> Result<BOIReport, AppError>;
    
    // Submit BOI report to FinCEN
    pub async fn submit_boi_report(
        &self,
        report_id: Uuid,
    ) -> Result<String, AppError>; // Returns confirmation number
    
    // Check for ownership changes requiring update
    pub async fn check_ownership_changes(
        &self,
        spv_id: Uuid,
    ) -> Result<bool, AppError>;
    
    // Automated reporting on ownership change
    pub async fn handle_ownership_change(
        &self,
        spv_id: Uuid,
        old_ownership: Vec<Ownership>,
        new_ownership: Vec<Ownership>,
    ) -> Result<(), AppError>;
}

pub enum BOIReportType {
    Initial,
    Update,
    Correction,
}

pub struct BeneficialOwner {
    pub user_id: Option<Uuid>,
    pub ownership_percentage: Decimal,
    pub has_substantial_control: bool,
    pub personal_info: PersonalInfo,
    pub identification: IdentificationDocument,
}
```

**FinCEN Integration**:
```rust
pub struct FinCENClient {
    api_key: String,
    base_url: String,
    http_client: reqwest::Client,
}

impl FinCENClient {
    pub async fn submit_boi_report(
        &self,
        report_data: BOIReportData,
    ) -> Result<SubmissionResponse, AppError>;
    
    pub async fn check_submission_status(
        &self,
        confirmation_number: &str,
    ) -> Result<SubmissionStatus, AppError>;
}
```

### 5. Suspicious Activity Report (SAR) Filing System



**Purpose**: Detect suspicious activity and file Suspicious Activity Reports (SARs) with FinCEN.

**Database Schema**:
```sql
CREATE TABLE IF NOT EXISTS suspicious_activities (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID REFERENCES users(id),
    activity_type VARCHAR(100) NOT NULL,
    detection_rule VARCHAR(255) NOT NULL,
    transaction_ids JSONB, -- Array of related transaction IDs
    amount DECIMAL(20, 2),
    description TEXT NOT NULL,
    risk_score INTEGER NOT NULL,
    status VARCHAR(50) NOT NULL, -- 'DETECTED', 'UNDER_REVIEW', 'FILED', 'DISMISSED'
    reviewer_id UUID REFERENCES users(id),
    review_notes TEXT,
    detected_at TIMESTAMP NOT NULL,
    reviewed_at TIMESTAMP,
    created_at TIMESTAMP DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS sar_filings (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    suspicious_activity_id UUID NOT NULL REFERENCES suspicious_activities(id),
    sar_number VARCHAR(255),
    filing_date TIMESTAMP,
    fincen_confirmation VARCHAR(255),
    sar_data JSONB NOT NULL,
    status VARCHAR(50) NOT NULL, -- 'DRAFT', 'SUBMITTED', 'ACCEPTED', 'REJECTED'
    submission_response JSONB,
    created_at TIMESTAMP DEFAULT NOW(),
    updated_at TIMESTAMP DEFAULT NOW()
);

CREATE INDEX idx_suspicious_activities_user ON suspicious_activities(user_id);
CREATE INDEX idx_suspicious_activities_status ON suspicious_activities(status);
CREATE INDEX idx_suspicious_activities_detected ON suspicious_activities(detected_at);
CREATE INDEX idx_sar_filings_activity ON sar_filings(suspicious_activity_id);
```

**Service Interface**:
```rust
pub struct SARFilingService {
    repository: SARRepository,
    fincen_client: FinCENClient,
    notification_service: NotificationService,
}

impl SARFilingService {
    // Detect suspicious activity (background job)
    pub async fn detect_suspicious_activity(
        &self,
    ) -> Result<Vec<SuspiciousActivity>, AppError>;
    
    // Apply detection rules
    pub async fn apply_detection_rules(
        &self,
        user_id: Uuid,
        transaction: Transaction,
    ) -> Result<Option<SuspiciousActivity>, AppError>;
    
    // Generate SAR form
    pub async fn generate_sar(
        &self,
        suspicious_activity_id: Uuid,
    ) -> Result<SARForm, AppError>;
    
    // Submit SAR to FinCEN
    pub async fn file_sar(
        &self,
        sar_id: Uuid,
    ) -> Result<String, AppError>; // Returns confirmation number
    
    // Get pending SARs for review
    pub async fn get_pending_sars(
        &self,
    ) -> Result<Vec<SuspiciousActivity>, AppError>;
    
    // Review and approve SAR
    pub async fn review_sar(
        &self,
        activity_id: Uuid,
        reviewer_id: Uuid,
        action: ReviewAction,
        notes: String,
    ) -> Result<(), AppError>;
}

pub enum ReviewAction {
    Approve,
    Dismiss,
    RequestMoreInfo,
}
```

**Detection Rules**:
```rust
pub struct SARDetectionRules;

impl SARDetectionRules {
    // Large transaction rule (>$5,000)
    pub fn check_large_transaction(
        transaction: &Transaction,
    ) -> Option<SuspiciousActivity> {
        if transaction.amount > Decimal::from(5_000) {
            // Additional checks for suspicious patterns
            Some(SuspiciousActivity {
                activity_type: "LARGE_TRANSACTION".to_string(),
                detection_rule: "TRANSACTION_OVER_5000".to_string(),
                // ...
            })
        } else {
            None
        }
    }
    
    // Rapid movement rule
    pub fn check_rapid_movement(
        user_transactions: &[Transaction],
    ) -> Option<SuspiciousActivity> {
        // Check for multiple transactions in short time
        // ...
    }
    
    // Structuring rule (multiple transactions just below threshold)
    pub fn check_structuring(
        user_transactions: &[Transaction],
    ) -> Option<SuspiciousActivity> {
        // Check for pattern of transactions just below $10,000
        // ...
    }
    
    // Sanctioned jurisdiction rule
    pub fn check_sanctioned_jurisdiction(
        user: &User,
        transaction: &Transaction,
    ) -> Option<SuspiciousActivity> {
        // Check if user or transaction involves sanctioned countries
        // ...
    }
}
```

### 6. Ongoing Disclosure System



**Purpose**: Generate and file ongoing disclosure documents required by securities regulations.

**Database Schema**:
```sql
CREATE TABLE IF NOT EXISTS disclosure_documents (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    asset_id UUID NOT NULL REFERENCES assets(id),
    exemption_id UUID NOT NULL REFERENCES securities_exemptions(id),
    document_type VARCHAR(100) NOT NULL, -- 'FORM_C', 'OFFERING_CIRCULAR', 'ANNUAL_REPORT', 'SEMI_ANNUAL_REPORT', 'MATERIAL_EVENT'
    filing_period VARCHAR(50), -- 'Q1_2026', 'ANNUAL_2026', etc.
    document_data JSONB NOT NULL,
    ipfs_hash VARCHAR(255),
    edgar_filing_id VARCHAR(255),
    status VARCHAR(50) NOT NULL, -- 'DRAFT', 'PENDING_REVIEW', 'FILED', 'REJECTED'
    filing_date TIMESTAMP,
    due_date TIMESTAMP,
    created_at TIMESTAMP DEFAULT NOW(),
    updated_at TIMESTAMP DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS material_events (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    asset_id UUID NOT NULL REFERENCES assets(id),
    event_type VARCHAR(100) NOT NULL,
    event_description TEXT NOT NULL,
    event_date TIMESTAMP NOT NULL,
    disclosure_required BOOLEAN NOT NULL DEFAULT TRUE,
    disclosure_document_id UUID REFERENCES disclosure_documents(id),
    created_at TIMESTAMP DEFAULT NOW()
);

CREATE INDEX idx_disclosure_documents_asset ON disclosure_documents(asset_id);
CREATE INDEX idx_disclosure_documents_status ON disclosure_documents(status);
CREATE INDEX idx_disclosure_documents_due_date ON disclosure_documents(due_date);
CREATE INDEX idx_material_events_asset ON material_events(asset_id);
```

**Service Interface**:
```rust
pub struct DisclosureService {
    repository: DisclosureRepository,
    edgar_client: EdgarClient,
    ipfs_service: IPFSService,
    notification_service: NotificationService,
}

impl DisclosureService {
    // Generate Form C (Reg CF)
    pub async fn generate_form_c(
        &self,
        asset_id: Uuid,
        exemption_id: Uuid,
    ) -> Result<DisclosureDocument, AppError>;
    
    // Generate offering circular (Reg A)
    pub async fn generate_offering_circular(
        &self,
        asset_id: Uuid,
        exemption_id: Uuid,
    ) -> Result<DisclosureDocument, AppError>;
    
    // Generate annual report (Reg A Tier 2)
    pub async fn generate_annual_report(
        &self,
        asset_id: Uuid,
        year: i32,
    ) -> Result<DisclosureDocument, AppError>;
    
    // Generate semi-annual report (Reg A Tier 2)
    pub async fn generate_semi_annual_report(
        &self,
        asset_id: Uuid,
        period: String,
    ) -> Result<DisclosureDocument, AppError>;
    
    // Record material event
    pub async fn record_material_event(
        &self,
        asset_id: Uuid,
        event_type: String,
        description: String,
    ) -> Result<MaterialEvent, AppError>;
    
    // Generate material event disclosure
    pub async fn generate_material_event_disclosure(
        &self,
        event_id: Uuid,
    ) -> Result<DisclosureDocument, AppError>;
    
    // File disclosure with SEC
    pub async fn file_disclosure(
        &self,
        document_id: Uuid,
    ) -> Result<String, AppError>; // Returns filing ID
    
    // Notify investors of new disclosure
    pub async fn notify_investors(
        &self,
        document_id: Uuid,
    ) -> Result<u64, AppError>; // Returns count of notified investors
    
    // Check for upcoming filing deadlines
    pub async fn check_filing_deadlines(
        &self,
        days_ahead: i64,
    ) -> Result<Vec<DisclosureDocument>, AppError>;
}
```

**Disclosure Templates**:
```rust
pub struct DisclosureTemplates;

impl DisclosureTemplates {
    pub fn form_c_template(asset: &Asset, exemption: &SecuritiesExemption) -> String {
        // Generate Form C XML/JSON for SEC filing
        // ...
    }
    
    pub fn offering_circular_template(asset: &Asset, exemption: &SecuritiesExemption) -> String {
        // Generate Reg A offering circular
        // ...
    }
    
    pub fn annual_report_template(asset: &Asset, financial_data: &FinancialData) -> String {
        // Generate annual report
        // ...
    }
}
```

### 7. Tax Reporting System



**Purpose**: Generate and file investor tax documents as required by IRS regulations.

**Database Schema**:
```sql
CREATE TABLE IF NOT EXISTS tax_documents (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id),
    tax_year INTEGER NOT NULL,
    document_type VARCHAR(50) NOT NULL, -- '1099_DIV', 'K1', '1099_B'
    document_data JSONB NOT NULL,
    pdf_url TEXT,
    irs_filing_id VARCHAR(255),
    status VARCHAR(50) NOT NULL, -- 'DRAFT', 'GENERATED', 'FILED', 'DELIVERED'
    generated_at TIMESTAMP,
    filed_at TIMESTAMP,
    delivered_at TIMESTAMP,
    created_at TIMESTAMP DEFAULT NOW(),
    updated_at TIMESTAMP DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS dividend_distributions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id),
    asset_id UUID NOT NULL REFERENCES assets(id),
    distribution_date DATE NOT NULL,
    amount DECIMAL(20, 2) NOT NULL,
    distribution_type VARCHAR(50) NOT NULL, -- 'ORDINARY', 'QUALIFIED', 'CAPITAL_GAIN'
    tax_year INTEGER NOT NULL,
    created_at TIMESTAMP DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS securities_sales (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id),
    asset_id UUID NOT NULL REFERENCES assets(id),
    sale_date DATE NOT NULL,
    quantity DECIMAL(20, 8) NOT NULL,
    sale_price DECIMAL(20, 2) NOT NULL,
    cost_basis DECIMAL(20, 2) NOT NULL,
    gain_loss DECIMAL(20, 2) NOT NULL,
    holding_period VARCHAR(50) NOT NULL, -- 'SHORT_TERM', 'LONG_TERM'
    tax_year INTEGER NOT NULL,
    created_at TIMESTAMP DEFAULT NOW()
);

CREATE INDEX idx_tax_documents_user ON tax_documents(user_id);
CREATE INDEX idx_tax_documents_year ON tax_documents(tax_year);
CREATE INDEX idx_dividend_distributions_user ON dividend_distributions(user_id);
CREATE INDEX idx_dividend_distributions_year ON dividend_distributions(tax_year);
CREATE INDEX idx_securities_sales_user ON securities_sales(user_id);
CREATE INDEX idx_securities_sales_year ON securities_sales(tax_year);
```

**Service Interface**:
```rust
pub struct TaxReportingService {
    repository: TaxRepository,
    irs_fire_client: IRSFIREClient,
    pdf_generator: PDFGenerator,
    notification_service: NotificationService,
}

impl TaxReportingService {
    // Generate Form 1099-DIV for dividend distributions
    pub async fn generate_1099_div(
        &self,
        user_id: Uuid,
        tax_year: i32,
    ) -> Result<TaxDocument, AppError>;
    
    // Generate Schedule K-1 for pass-through income
    pub async fn generate_k1(
        &self,
        user_id: Uuid,
        spv_id: Uuid,
        tax_year: i32,
    ) -> Result<TaxDocument, AppError>;
    
    // Generate Form 1099-B for securities sales
    pub async fn generate_1099_b(
        &self,
        user_id: Uuid,
        tax_year: i32,
    ) -> Result<TaxDocument, AppError>;
    
    // File tax documents with IRS
    pub async fn file_with_irs(
        &self,
        document_ids: Vec<Uuid>,
    ) -> Result<Vec<String>, AppError>; // Returns filing IDs
    
    // Deliver tax documents to investors
    pub async fn deliver_tax_documents(
        &self,
        tax_year: i32,
    ) -> Result<u64, AppError>; // Returns count of delivered documents
    
    // Generate corrected form
    pub async fn generate_corrected_form(
        &self,
        original_document_id: Uuid,
        corrections: TaxCorrections,
    ) -> Result<TaxDocument, AppError>;
    
    // Bulk generate all tax documents for year
    pub async fn generate_all_tax_documents(
        &self,
        tax_year: i32,
    ) -> Result<Vec<TaxDocument>, AppError>;
}
```

**IRS FIRE Integration**:
```rust
pub struct IRSFIREClient {
    tin: String, // Taxpayer Identification Number
    transmitter_control_code: String,
    base_url: String,
    http_client: reqwest::Client,
}

impl IRSFIREClient {
    pub async fn submit_1099_batch(
        &self,
        forms: Vec<Form1099>,
    ) -> Result<SubmissionResponse, AppError>;
    
    pub async fn check_submission_status(
        &self,
        submission_id: &str,
    ) -> Result<SubmissionStatus, AppError>;
}
```

### 8. State Blue Sky Compliance



**Purpose**: Manage state-level securities compliance and filing requirements.

**Database Schema**:
```sql
CREATE TABLE IF NOT EXISTS state_registrations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    asset_id UUID NOT NULL REFERENCES assets(id),
    exemption_id UUID NOT NULL REFERENCES securities_exemptions(id),
    state_code VARCHAR(2) NOT NULL,
    registration_type VARCHAR(100) NOT NULL, -- 'NOTICE_FILING', 'REGISTRATION', 'EXEMPTION'
    filing_date TIMESTAMP,
    expiration_date TIMESTAMP,
    filing_fee DECIMAL(10, 2),
    confirmation_number VARCHAR(255),
    status VARCHAR(50) NOT NULL, -- 'REQUIRED', 'FILED', 'APPROVED', 'EXPIRED'
    filing_data JSONB,
    created_at TIMESTAMP DEFAULT NOW(),
    updated_at TIMESTAMP DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS state_exemption_rules (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    state_code VARCHAR(2) NOT NULL,
    exemption_type VARCHAR(50) NOT NULL,
    requires_filing BOOLEAN NOT NULL DEFAULT FALSE,
    filing_fee DECIMAL(10, 2),
    filing_requirements JSONB,
    investor_limits JSONB,
    created_at TIMESTAMP DEFAULT NOW(),
    updated_at TIMESTAMP DEFAULT NOW(),
    UNIQUE(state_code, exemption_type)
);

CREATE INDEX idx_state_registrations_asset ON state_registrations(asset_id);
CREATE INDEX idx_state_registrations_state ON state_registrations(state_code);
CREATE INDEX idx_state_registrations_status ON state_registrations(status);
CREATE INDEX idx_state_exemption_rules_state ON state_exemption_rules(state_code);
```

**Service Interface**:
```rust
pub struct BlueSkyComplianceService {
    repository: BlueSkyRepository,
    state_filing_clients: HashMap<String, Box<dyn StateFilingClient>>,
}

impl BlueSkyComplianceService {
    // Determine required state registrations
    pub async fn determine_required_registrations(
        &self,
        asset_id: Uuid,
        exemption_id: Uuid,
        target_states: Vec<String>,
    ) -> Result<Vec<StateRegistrationRequirement>, AppError>;
    
    // Check if state exemption is available
    pub async fn check_state_exemption(
        &self,
        state_code: &str,
        exemption_type: ExemptionType,
    ) -> Result<bool, AppError>;
    
    // Generate state filing documents
    pub async fn generate_state_filing(
        &self,
        registration_id: Uuid,
    ) -> Result<StateFilingDocument, AppError>;
    
    // Submit state filing
    pub async fn submit_state_filing(
        &self,
        registration_id: Uuid,
    ) -> Result<String, AppError>; // Returns confirmation number
    
    // Check if investor can participate from state
    pub async fn check_investor_eligibility(
        &self,
        user_id: Uuid,
        asset_id: Uuid,
    ) -> Result<bool, AppError>;
    
    // Track state filing deadlines
    pub async fn check_filing_deadlines(
        &self,
        days_ahead: i64,
    ) -> Result<Vec<StateRegistration>, AppError>;
    
    // Update state exemption rules
    pub async fn update_state_rules(
        &self,
        state_code: &str,
        exemption_type: ExemptionType,
        rules: StateExemptionRules,
    ) -> Result<(), AppError>;
}

pub struct StateRegistrationRequirement {
    pub state_code: String,
    pub registration_type: String,
    pub filing_fee: Decimal,
    pub required_documents: Vec<String>,
    pub deadline: Option<DateTime<Utc>>,
}
```

## Data Models

### Core Compliance Models



```rust
// Securities Exemption Models (extends existing)
pub struct SecuritiesExemption {
    pub id: Uuid,
    pub asset_id: Uuid,
    pub exemption_type: String,
    pub filing_date: Option<DateTime<Utc>>,
    pub form_d_number: Option<String>,
    pub max_offering_amount: Decimal,
    pub current_offering_amount: Decimal,
    pub state_registrations: Option<serde_json::Value>,
    pub accredited_only: bool,
    pub status: String,
    pub filing_data: Option<serde_json::Value>,
    pub exemption_rules: Option<serde_json::Value>,
    pub state_filing_status: Option<serde_json::Value>,
    pub edgar_filing_id: Option<String>,
    pub filing_confirmation: Option<serde_json::Value>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

// Investment Limit Models
pub struct InvestmentLimit {
    pub id: Uuid,
    pub user_id: Uuid,
    pub exemption_type: String,
    pub annual_income: Option<Decimal>,
    pub net_worth: Option<Decimal>,
    pub calculated_limit: Decimal,
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub struct InvestmentLimitTracking {
    pub id: Uuid,
    pub user_id: Uuid,
    pub asset_id: Uuid,
    pub exemption_id: Uuid,
    pub investment_amount: Decimal,
    pub cumulative_amount: Decimal,
    pub limit_at_time: Decimal,
    pub within_limit: bool,
    pub investment_date: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

// Beneficial Ownership Models
pub struct BeneficialOwner {
    pub id: Uuid,
    pub spv_id: Uuid,
    pub user_id: Option<Uuid>,
    pub ownership_percentage: Decimal,
    pub has_substantial_control: bool,
    pub control_description: Option<String>,
    pub full_name: String,
    pub date_of_birth: NaiveDate,
    pub address: Address,
    pub identification: IdentificationDocument,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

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

// SAR Models
pub struct SuspiciousActivity {
    pub id: Uuid,
    pub user_id: Option<Uuid>,
    pub activity_type: String,
    pub detection_rule: String,
    pub transaction_ids: Option<serde_json::Value>,
    pub amount: Option<Decimal>,
    pub description: String,
    pub risk_score: i32,
    pub status: String,
    pub reviewer_id: Option<Uuid>,
    pub review_notes: Option<String>,
    pub detected_at: DateTime<Utc>,
    pub reviewed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

pub struct SARFiling {
    pub id: Uuid,
    pub suspicious_activity_id: Uuid,
    pub sar_number: Option<String>,
    pub filing_date: Option<DateTime<Utc>>,
    pub fincen_confirmation: Option<String>,
    pub sar_data: serde_json::Value,
    pub status: String,
    pub submission_response: Option<serde_json::Value>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

// Disclosure Models
pub struct DisclosureDocument {
    pub id: Uuid,
    pub asset_id: Uuid,
    pub exemption_id: Uuid,
    pub document_type: String,
    pub filing_period: Option<String>,
    pub document_data: serde_json::Value,
    pub ipfs_hash: Option<String>,
    pub edgar_filing_id: Option<String>,
    pub status: String,
    pub filing_date: Option<DateTime<Utc>>,
    pub due_date: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub struct MaterialEvent {
    pub id: Uuid,
    pub asset_id: Uuid,
    pub event_type: String,
    pub event_description: String,
    pub event_date: DateTime<Utc>,
    pub disclosure_required: bool,
    pub disclosure_document_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
}

// Tax Reporting Models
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

// State Compliance Models
pub struct StateRegistration {
    pub id: Uuid,
    pub asset_id: Uuid,
    pub exemption_id: Uuid,
    pub state_code: String,
    pub registration_type: String,
    pub filing_date: Option<DateTime<Utc>>,
    pub expiration_date: Option<DateTime<Utc>>,
    pub filing_fee: Option<Decimal>,
    pub confirmation_number: Option<String>,
    pub status: String,
    pub filing_data: Option<serde_json::Value>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
```

Now I need to complete the design document with the Correctness Properties section. First, let me use the prework tool to analyze the acceptance criteria:



## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property Reflection

After analyzing all acceptance criteria, I identified the following testable properties. I then performed reflection to eliminate redundancy:

**Redundancy Analysis**:
- Properties 1.1-1.5 (exemption type support) can be combined into a single property about exemption type configuration
- Properties 2.1-2.4 (verification method validation) can be combined into a single property about verification threshold enforcement
- Properties 3.1-3.3 (investment limit calculations) are distinct because they test different exemption types and conditions
- Properties 8.1-8.2 (beneficial owner identification) can be combined into a single property about owner identification rules
- Properties 9.1-9.4 (SAR detection rules) can be combined into a single property about suspicious activity detection

### Securities Exemption Properties

**Property 1: Exemption Type Configuration**
*For any* exemption type (Reg A Tier 1, Reg A Tier 2, Reg D 506(b), Reg D 506(c), Reg CF), the system should correctly configure the maximum offering amount and accreditation requirements according to SEC regulations.
**Validates: Requirements 1.1, 1.2, 1.3, 1.4, 1.5**

**Property 2: Exemption Strategy Required**
*For any* asset listing attempt, if no exemption strategy is selected, the listing should be rejected.
**Validates: Requirements 1.6**

**Property 3: Form D Generation**
*For any* Reg D exemption (506(b) or 506(c)), the system should generate valid Form D filing data containing all required fields.
**Validates: Requirements 1.7**

**Property 4: Offering Amount Tracking**
*For any* sequence of investments in an offering, the cumulative offering amount should equal the sum of all recorded investments and never exceed the maximum offering amount.
**Validates: Requirements 1.9**

**Property 5: State Registration Flagging**
*For any* exemption that requires state filing, the system should flag all required state registrations based on the exemption type and target states.
**Validates: Requirements 1.11**

### Accredited Investor Properties

**Property 6: Verification Threshold Enforcement**
*For any* accreditation verification request, the system should validate that the claimed qualification meets SEC thresholds: income ≥$200K individual or ≥$300K joint, net worth ≥$1M excluding primary residence, valid professional certification, or entity assets ≥$5M.
**Validates: Requirements 2.1, 2.2, 2.3, 2.4**

**Property 7: Verification Expiration**
*For any* completed verification, the system should set an expiration date exactly 90 days from the verification date.
**Validates: Requirements 2.6**

**Property 8: Expired Verification Blocking**
*For any* investment attempt by a user with expired accreditation verification, the system should reject the investment.
**Validates: Requirements 2.7**

**Property 9: Verification Rejection Feedback**
*For any* failed verification, the system should provide a non-empty rejection reason explaining why the verification was rejected.
**Validates: Requirements 2.9**

**Property 10: Verification Audit Trail**
*For any* verification attempt (successful or failed), the system should create an audit record containing the attempt details, timestamp, and result.
**Validates: Requirements 2.10**

### Investment Limits Properties

**Property 11: Reg A Tier 2 Limit Calculation**
*For any* non-accredited investor under Reg A Tier 2, the investment limit should be 10% of the greater of their annual income or net worth.
**Validates: Requirements 3.1**

**Property 12: Reg CF Limit Calculation (Low Income)**
*For any* investor under Reg CF with both annual income and net worth below $124K, the investment limit should be the greater of $2,500 or 5% of the lesser of income or net worth.
**Validates: Requirements 3.2**

**Property 13: Reg CF Limit Calculation (High Income)**
*For any* investor under Reg CF with both annual income and net worth above $124K, the investment limit should be 10% of the lesser of income or net worth.
**Validates: Requirements 3.3**

**Property 14: Aggregate Investment Tracking**
*For any* investor and any 12-month period, the system should correctly calculate the aggregate investment amount as the sum of all investments made during that period.
**Validates: Requirements 3.4**

**Property 15: Over-Limit Rejection**
*For any* investment attempt that would cause the investor to exceed their calculated limit, the system should reject the transaction with an explanation.
**Validates: Requirements 3.5**

**Property 16: Remaining Capacity Calculation**
*For any* investor, the remaining investment capacity should equal their calculated limit minus their aggregate investments in the current 12-month period.
**Validates: Requirements 3.6**

### Beneficial Ownership Properties

**Property 17: Beneficial Owner Identification**
*For any* SPV, the system should identify all beneficial owners who either have 25%+ ownership OR have substantial control, regardless of ownership percentage.
**Validates: Requirements 8.1, 8.2**

**Property 18: Beneficial Owner Data Completeness**
*For any* identified beneficial owner, the system should collect and validate all required fields: full name, date of birth, complete address, and identification document information.
**Validates: Requirements 8.3**

**Property 19: BOI Report Generation**
*For any* SPV with identified beneficial owners, the system should generate a valid FinCEN BOI report containing all required sections and data fields.
**Validates: Requirements 8.4**

**Property 20: Ownership Change Detection**
*For any* change in SPV ownership that affects beneficial owner status (crossing 25% threshold or substantial control change), the system should trigger BOI report generation.
**Validates: Requirements 8.6**

### Suspicious Activity Properties

**Property 21: Suspicious Activity Detection**
*For any* transaction, the system should flag it as suspicious if it matches any detection rule: amount >$5,000 with suspicious patterns, rapid fund movement, structuring patterns, or involvement with sanctioned jurisdictions.
**Validates: Requirements 9.1, 9.2, 9.3, 9.4**

**Property 22: SAR Alert Generation**
*For any* detected suspicious activity, the system should generate a compliance review alert containing the activity details and risk score.
**Validates: Requirements 9.5**

**Property 23: SAR Form Generation**
*For any* suspicious activity approved for filing, the system should generate a valid FinCEN Form 111 (SAR) containing all required fields.
**Validates: Requirements 9.6**

### Disclosure Properties

**Property 24: Disclosure Document Generation**
*For any* asset with a specific exemption type, the system should generate the appropriate disclosure document: Form C for Reg CF, offering circular for Reg A, annual/semi-annual reports for Reg A Tier 2.
**Validates: Requirements 10.1, 10.2, 10.3, 10.4**

**Property 25: Material Event Disclosure**
*For any* recorded material event requiring disclosure, the system should generate a material event disclosure document.
**Validates: Requirements 10.5**

**Property 26: Disclosure Deadline Tracking**
*For any* disclosure document with a due date, the system should correctly identify upcoming deadlines within a specified number of days.
**Validates: Requirements 10.9**

### Tax Reporting Properties

**Property 27: Tax Form Generation**
*For any* investor with relevant tax activity (dividends, pass-through income, or securities sales), the system should generate the appropriate tax form: 1099-DIV for dividends, K-1 for pass-through income, 1099-B for sales.
**Validates: Requirements 11.1, 11.2, 11.3**

**Property 28: Tax Form Correction**
*For any* tax document requiring correction, the system should generate a corrected form that references the original form and includes all corrections.
**Validates: Requirements 11.7**

### State Compliance Properties

**Property 29: State Registration Identification**
*For any* offering with a specific exemption type and target states, the system should identify all required state registrations based on state blue sky laws.
**Validates: Requirements 12.1**

**Property 30: State Exemption Availability**
*For any* state and exemption type combination, the system should correctly determine whether a state exemption is available or if registration is required.
**Validates: Requirements 12.2**

**Property 31: State-Specific Form Generation**
*For any* required state filing, the system should generate a state-specific filing form containing all required fields for that state.
**Validates: Requirements 12.5**

**Property 32: Investor State Eligibility**
*For any* investment attempt, if the investor's state requires registration and the asset is not registered in that state, the system should reject the investment.
**Validates: Requirements 12.7**

## Error Handling



### Compliance Service Error Handling

All compliance services must implement comprehensive error handling:

**Error Categories**:
1. **Validation Errors**: Invalid input data, missing required fields
2. **Business Rule Violations**: Exceeding limits, expired verifications
3. **Integration Errors**: Third-party API failures, network timeouts
4. **Data Integrity Errors**: Inconsistent state, missing dependencies
5. **Authorization Errors**: Insufficient permissions, unauthorized access

**Error Response Format**:
```rust
pub struct ComplianceError {
    pub error_code: String,
    pub error_message: String,
    pub error_details: Option<serde_json::Value>,
    pub user_message: String,
    pub retry_able: bool,
    pub timestamp: DateTime<Utc>,
}
```

**Fail-Safe Behavior**:
- Default to rejecting transactions when compliance checks fail
- Log all errors for audit and debugging
- Provide clear user-facing error messages
- Support manual override by compliance officers with justification
- Maintain system state consistency even during failures

**Retry Logic**:
- Implement exponential backoff for transient failures
- Maximum 3 retry attempts for API calls
- Circuit breaker pattern for third-party integrations
- Queue failed operations for manual review

### Third-Party Integration Error Handling

**SEC EDGAR Integration**:
- Handle API rate limits (429 responses)
- Retry on network errors with exponential backoff
- Validate response format before processing
- Store failed submissions for manual retry
- Alert administrators on repeated failures

**FinCEN BSA Integration**:
- Handle authentication failures
- Validate submission format before sending
- Store submission confirmation numbers
- Implement idempotency for duplicate prevention
- Alert compliance officers on filing failures

**IRS FIRE Integration**:
- Handle batch submission errors
- Validate TIN format before submission
- Track submission status asynchronously
- Support corrected form submissions
- Alert administrators on filing deadline risks

**VerifyInvestor Integration**:
- Handle verification timeout (>24 hours)
- Support manual fallback verification
- Cache verification results
- Handle API downtime gracefully
- Provide status updates to users

## Testing Strategy

### Unit Testing

**Coverage Requirements**:
- Minimum 70% code coverage across all services
- 100% coverage for compliance calculation logic
- 100% coverage for limit enforcement logic
- 100% coverage for detection rule logic

**Test Organization**:
```
backend/tests/
├── unit/
│   ├── services/
│   │   ├── securities_exemption_test.rs
│   │   ├── accredited_investor_test.rs
│   │   ├── investment_limits_test.rs
│   │   ├── boi_reporting_test.rs
│   │   ├── sar_filing_test.rs
│   │   ├── disclosure_test.rs
│   │   ├── tax_reporting_test.rs
│   │   └── blue_sky_test.rs
│   ├── repositories/
│   └── models/
├── integration/
│   ├── compliance_workflow_test.rs
│   ├── investment_flow_test.rs
│   └── reporting_workflow_test.rs
└── e2e/
    ├── purchase_compliance_test.rs
    └── reporting_compliance_test.rs
```

**Unit Test Examples**:
```rust
#[cfg(test)]
mod tests {
    use super::*;
    
    #[tokio::test]
    async fn test_reg_a_tier2_limit_calculation() {
        let service = InvestmentLimitsService::new(mock_repository());
        
        // Test non-accredited investor
        let limit = service.calculate_reg_a_tier2_limit(
            false, // not accredited
            Decimal::from(100_000), // annual income
            Decimal::from(150_000), // net worth
        );
        
        // Should be 10% of greater value (net worth)
        assert_eq!(limit, Decimal::from(15_000));
    }
    
    #[tokio::test]
    async fn test_beneficial_owner_identification() {
        let service = BOIReportingService::new(mock_repository());
        
        let spv = create_test_spv();
        add_owner(&spv, user1, Decimal::from_str("30.0").unwrap()); // 30%
        add_owner(&spv, user2, Decimal::from_str("15.0").unwrap()); // 15%
        add_owner(&spv, user3, Decimal::from_str("10.0").unwrap(), true); // 10% with control
        
        let owners = service.identify_beneficial_owners(spv.id).await.unwrap();
        
        // Should identify user1 (>25%) and user3 (substantial control)
        assert_eq!(owners.len(), 2);
        assert!(owners.iter().any(|o| o.user_id == Some(user1)));
        assert!(owners.iter().any(|o| o.user_id == Some(user3)));
    }
}
```

### Integration Testing

**Integration Test Scenarios**:
1. **Complete Investment Flow**: User registration → KYC → Accreditation → Investment → Limit checking
2. **Exemption Filing Flow**: Asset listing → Exemption selection → Form D generation → SEC filing
3. **Reporting Flow**: Ownership change → BOI detection → Report generation → FinCEN filing
4. **SAR Flow**: Suspicious transaction → Detection → Alert → Review → SAR filing
5. **Tax Flow**: Revenue distribution → Tax calculation → Form generation → IRS filing

**Mock External Services**:
- Mock SEC EDGAR API responses
- Mock FinCEN BSA API responses
- Mock IRS FIRE API responses
- Mock VerifyInvestor API responses
- Use test data for all integrations

### Property-Based Testing (Optional)

**Property Test Configuration**:
- Use `proptest` crate for Rust
- Minimum 100 iterations per property test
- Tag each test with property number from design

**Property Test Examples**:
```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn property_14_aggregate_investment_tracking(
        investments in prop::collection::vec(
            (1u64..=1000000u64, any::<DateTime<Utc>>()),
            1..20
        )
    ) {
        // Feature: production-readiness, Property 14: Aggregate Investment Tracking
        let service = InvestmentLimitsService::new(mock_repository());
        let user_id = Uuid::new_v4();
        
        let mut expected_total = 0u64;
        for (amount, date) in investments {
            service.record_investment(user_id, amount, date).await.unwrap();
            expected_total += amount;
        }
        
        let actual_total = service.get_aggregate_investments(user_id).await.unwrap();
        prop_assert_eq!(actual_total, expected_total);
    }
}
```

### Frontend E2E Testing

**E2E Test Framework**: Playwright or Cypress

**Critical User Flows**:
1. **Accredited Investor Verification Flow**
   - Navigate to verification page
   - Select verification method
   - Upload required documents
   - Submit verification
   - Verify status updates

2. **Compliant Investment Flow**
   - Browse assets
   - Select asset
   - Check investment eligibility
   - See remaining capacity
   - Complete purchase
   - Verify investment recorded

3. **Investment Limit Blocking Flow**
   - Attempt investment exceeding limit
   - Verify rejection message
   - Verify explanation provided
   - Verify remaining capacity shown

4. **Exemption Strategy Selection Flow** (Admin)
   - Create new asset listing
   - Select exemption strategy
   - Configure offering amount
   - Select target states
   - Verify exemption created

### Load Testing

**Load Test Scenarios**:

**Scenario 1: Normal Load (100 concurrent users)**
- 70% browsing assets
- 20% making investments
- 10% checking portfolio
- Duration: 30 minutes
- Expected: <500ms p95 response time

**Scenario 2: Peak Load (500 concurrent users)**
- 60% browsing assets
- 30% making investments
- 10% checking portfolio
- Duration: 15 minutes
- Expected: <1s p95 response time

**Scenario 3: Stress Test (1000+ concurrent users)**
- Gradually ramp up to 1000 users
- Identify breaking point
- Monitor error rates
- Expected: Graceful degradation

**Scenario 4: Endurance Test (24 hours)**
- 50 concurrent users
- Continuous activity
- Monitor memory leaks
- Monitor database connections
- Expected: Stable performance

**Load Test Tools**: k6 or Gatling

**Metrics to Monitor**:
- API response times (p50, p95, p99)
- Error rates
- Database connection pool utilization
- Memory usage
- CPU usage
- Network throughput

### Security Testing

**Security Audit Scope**:
1. **Smart Contract Audit** (OtterSec/Neodyme)
   - Ownership token program
   - Governance program
   - Escrow program
   - Multisig program
   - Duration: 6-8 weeks
   - Cost: $50,000-$75,000

2. **Backend Security Review**
   - Authentication and authorization
   - Input validation
   - SQL injection prevention
   - XSS prevention
   - CSRF protection
   - Rate limiting
   - Duration: 2-3 weeks
   - Cost: $15,000-$25,000

3. **Penetration Testing**
   - API endpoint testing
   - Authentication bypass attempts
   - Authorization bypass attempts
   - Data exposure testing
   - Duration: 1-2 weeks
   - Cost: $10,000-$15,000

**Vulnerability Remediation**:
- Critical: Fix within 24 hours
- High: Fix within 1 week
- Medium: Fix within 2 weeks
- Low: Fix within 1 month

**Security Sign-off Requirements**:
- Zero critical vulnerabilities
- Zero high vulnerabilities
- All medium vulnerabilities documented with mitigation plans
- Audit report published

## Implementation Notes

### Database Migrations

All new tables must be created via migrations:

```sql
-- Migration: 20260210000000_add_production_readiness_tables.sql

-- Investment limits tables
CREATE TABLE IF NOT EXISTS investment_limits (...);
CREATE TABLE IF NOT EXISTS investment_limit_tracking (...);

-- Beneficial ownership tables
CREATE TABLE IF NOT EXISTS beneficial_owners (...);
CREATE TABLE IF NOT EXISTS boi_reports (...);

-- SAR tables
CREATE TABLE IF NOT EXISTS suspicious_activities (...);
CREATE TABLE IF NOT EXISTS sar_filings (...);

-- Disclosure tables
CREATE TABLE IF NOT EXISTS disclosure_documents (...);
CREATE TABLE IF NOT EXISTS material_events (...);

-- Tax reporting tables
CREATE TABLE IF NOT EXISTS tax_documents (...);
CREATE TABLE IF NOT EXISTS dividend_distributions (...);
CREATE TABLE IF NOT EXISTS securities_sales (...);

-- State compliance tables
CREATE TABLE IF NOT EXISTS state_registrations (...);
CREATE TABLE IF NOT EXISTS state_exemption_rules (...);

-- Offering amount tracking
CREATE TABLE IF NOT EXISTS offering_amounts (...);
```

### Background Jobs

Several compliance tasks require background job processing:

```rust
// backend/src/jobs/compliance_jobs.rs

pub struct ComplianceJobs;

impl ComplianceJobs {
    // Check and expire verifications daily
    pub async fn expire_verifications_job() {
        // Run daily at midnight
        // Mark expired verifications
        // Send expiration warnings (7 days before)
    }
    
    // Detect suspicious activity hourly
    pub async fn detect_suspicious_activity_job() {
        // Run hourly
        // Apply detection rules to recent transactions
        // Generate alerts for compliance review
    }
    
    // Check filing deadlines daily
    pub async fn check_filing_deadlines_job() {
        // Run daily at 9am
        // Check disclosure deadlines
        // Check state filing deadlines
        // Send alerts to administrators
    }
    
    // Generate tax documents annually
    pub async fn generate_tax_documents_job() {
        // Run January 1st
        // Generate all tax documents for previous year
        // Queue for IRS filing
    }
}
```

### API Endpoints

New API endpoints required:

```rust
// Securities Exemption
POST   /api/v1/exemptions
GET    /api/v1/exemptions/:id
POST   /api/v1/exemptions/:id/form-d
POST   /api/v1/exemptions/:id/file

// Accredited Investor
POST   /api/v1/accredited-investor/verify
GET    /api/v1/accredited-investor/status
POST   /api/v1/accredited-investor/:id/approve
POST   /api/v1/accredited-investor/:id/reject

// Investment Limits
GET    /api/v1/investment-limits/eligibility
GET    /api/v1/investment-limits/capacity
POST   /api/v1/investment-limits/check

// BOI Reporting
GET    /api/v1/boi/beneficial-owners/:spv_id
POST   /api/v1/boi/reports
POST   /api/v1/boi/reports/:id/file

// SAR Filing
GET    /api/v1/sar/pending
POST   /api/v1/sar/:id/review
POST   /api/v1/sar/:id/file

// Disclosure
POST   /api/v1/disclosures/generate
POST   /api/v1/disclosures/:id/file
GET    /api/v1/disclosures/deadlines

// Tax Reporting
POST   /api/v1/tax/generate
POST   /api/v1/tax/file
GET    /api/v1/tax/documents/:user_id/:year

// State Compliance
GET    /api/v1/blue-sky/requirements/:asset_id
POST   /api/v1/blue-sky/registrations
POST   /api/v1/blue-sky/registrations/:id/file
```

### Configuration

Environment variables required:

```bash
# SEC EDGAR
SEC_EDGAR_API_KEY=xxx
SEC_EDGAR_CIK=xxx
SEC_EDGAR_BASE_URL=https://www.sec.gov/cgi-bin/browse-edgar

# FinCEN
FINCEN_API_KEY=xxx
FINCEN_BSA_URL=https://bsaefiling.fincen.treas.gov/

# IRS FIRE
IRS_FIRE_TIN=xxx
IRS_FIRE_TCC=xxx
IRS_FIRE_URL=https://fire.irs.gov/

# VerifyInvestor
VERIFY_INVESTOR_API_KEY=xxx
VERIFY_INVESTOR_URL=https://api.verifyinvestor.com/

# Compliance Settings
VERIFICATION_EXPIRATION_DAYS=90
SAR_FILING_DEADLINE_DAYS=30
BOI_UPDATE_DEADLINE_DAYS=30
```

### Deployment Considerations

**Phased Rollout**:
1. Deploy to staging environment
2. Run full test suite
3. Conduct security audit
4. Obtain legal sign-off
5. Deploy to production with feature flags
6. Enable compliance features gradually
7. Monitor for issues
8. Full rollout after 2 weeks

**Feature Flags**:
- `enable_exemption_enforcement`
- `enable_accredited_verification`
- `enable_investment_limits`
- `enable_boi_reporting`
- `enable_sar_filing`
- `enable_disclosure_system`
- `enable_tax_reporting`
- `enable_blue_sky_compliance`

**Monitoring**:
- Track compliance check failures
- Monitor third-party API latency
- Alert on filing failures
- Track verification approval rates
- Monitor investment rejection rates

This completes the design document for the production readiness implementation.
