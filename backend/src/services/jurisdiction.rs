use crate::error::AppError;
use crate::models::compliance::ComplianceRecordType;
use crate::repositories::compliance::ComplianceRepository;
use crate::repositories::user::UserRepository;
use chrono::Utc;
use maxminddb::{geoip2, MaxMindDBError, Reader};
use serde::{Deserialize, Serialize};
use std::net::IpAddr;
use std::path::Path;
use std::sync::Arc;
use uuid::Uuid;

/// Jurisdiction information for a user
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Jurisdiction {
    pub country: String,
    pub state: Option<String>,
    pub rules: Vec<ComplianceRule>,
    pub determination_method: DeterminationMethod,
}

/// Method used to determine jurisdiction
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DeterminationMethod {
    IpAddress,
    KycData,
    Manual,
}

/// Compliance rule for a jurisdiction
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceRule {
    pub rule_type: RuleType,
    pub description: String,
    pub parameters: serde_json::Value,
}

/// Type of compliance rule
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RuleType {
    InvestmentLimit,
    AccreditedInvestorRequired,
    AssetTypeRestriction,
    HoldingPeriod,
    Restricted,
}

impl std::fmt::Display for RuleType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RuleType::InvestmentLimit => write!(f, "INVESTMENT_LIMIT"),
            RuleType::AccreditedInvestorRequired => write!(f, "ACCREDITED_INVESTOR_REQUIRED"),
            RuleType::AssetTypeRestriction => write!(f, "ASSET_TYPE_RESTRICTION"),
            RuleType::HoldingPeriod => write!(f, "HOLDING_PERIOD"),
            RuleType::Restricted => write!(f, "RESTRICTED"),
        }
    }
}

/// Request to determine jurisdiction
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetermineJurisdictionRequest {
    pub user_id: Uuid,
    pub ip_address: Option<String>,
}

/// Response from jurisdiction determination
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetermineJurisdictionResponse {
    pub user_id: Uuid,
    pub jurisdiction: Jurisdiction,
    pub determined_at: String,
}

/// Jurisdiction service for determining user jurisdiction and applying rules
pub struct JurisdictionService {
    compliance_repo: ComplianceRepository,
    user_repo: UserRepository,
    geoip_reader: Option<Arc<Reader<Vec<u8>>>>,
}

impl Clone for JurisdictionService {
    fn clone(&self) -> Self {
        Self {
            compliance_repo: self.compliance_repo.clone(),
            user_repo: self.user_repo.clone(),
            geoip_reader: self.geoip_reader.clone(),
        }
    }
}

impl JurisdictionService {
    /// Create a new jurisdiction service
    pub fn new(
        compliance_repo: ComplianceRepository,
        user_repo: UserRepository,
    ) -> Result<Self, AppError> {
        // Try to load GeoIP database
        let geoip_reader = Self::load_geoip_database().ok();

        Ok(Self {
            compliance_repo,
            user_repo,
            geoip_reader,
        })
    }

    /// Load MaxMind GeoIP database
    fn load_geoip_database() -> Result<Arc<Reader<Vec<u8>>>, AppError> {
        // Try multiple possible paths for the GeoLite2 database
        let mut possible_paths = vec![
            "data/GeoLite2-City.mmdb".to_string(),
            "/usr/share/GeoIP/GeoLite2-City.mmdb".to_string(),
            "/var/lib/GeoIP/GeoLite2-City.mmdb".to_string(),
        ];

        // Add environment variable path if set
        if let Ok(env_path) = std::env::var("GEOIP_DATABASE_PATH") {
            if !env_path.is_empty() {
                possible_paths.insert(0, env_path);
            }
        }

        for path in possible_paths {
            if Path::new(&path).exists() {
                match Reader::open_readfile(&path) {
                    Ok(reader) => {
                        tracing::info!("Loaded GeoIP database from: {}", path);
                        return Ok(Arc::new(reader));
                    }
                    Err(e) => {
                        tracing::warn!("Failed to load GeoIP database from {}: {}", path, e);
                    }
                }
            }
        }

        Err(AppError::InternalError(
            "GeoIP database not found. Please download GeoLite2-City.mmdb and place it in data/ directory or set GEOIP_DATABASE_PATH environment variable.".to_string()
        ))
    }

    /// Determine jurisdiction for a user
    /// 
    /// This function:
    /// 1. Attempts to determine jurisdiction from IP address using MaxMind GeoIP
    /// 2. Falls back to KYC data if IP lookup fails
    /// 3. Loads jurisdiction-specific compliance rules
    /// 4. Stores jurisdiction determination in compliance records
    /// 5. Updates user's jurisdiction fields
    pub async fn determine_jurisdiction(
        &self,
        request: DetermineJurisdictionRequest,
    ) -> Result<DetermineJurisdictionResponse, AppError> {
        // Verify user exists
        let user = self
            .user_repo
            .find_by_id(request.user_id)
            .await?
            .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

        let mut jurisdiction: Option<Jurisdiction> = None;
        let mut determination_method = DeterminationMethod::Manual;

        // Try IP-based determination first
        if let Some(ip_str) = &request.ip_address {
            if let Ok(ip_addr) = ip_str.parse::<IpAddr>() {
                if let Some(result) = self.lookup_ip_jurisdiction(&ip_addr).await? {
                    jurisdiction = Some(result);
                    determination_method = DeterminationMethod::IpAddress;
                }
            }
        }

        // Fall back to KYC data if IP lookup failed
        if jurisdiction.is_none() {
            if let Some(kyc_jurisdiction) = self.get_jurisdiction_from_kyc(request.user_id).await? {
                jurisdiction = Some(kyc_jurisdiction);
                determination_method = DeterminationMethod::KycData;
            }
        }

        // If still no jurisdiction, use a default or return error
        let mut jurisdiction = jurisdiction.ok_or_else(|| {
            AppError::ValidationError(
                "Unable to determine jurisdiction. Please complete KYC or provide valid IP address.".to_string()
            )
        })?;

        // Load compliance rules for the jurisdiction
        jurisdiction.rules = self.load_jurisdiction_rules(&jurisdiction.country, jurisdiction.state.as_deref()).await?;
        jurisdiction.determination_method = determination_method;

        // Update user's jurisdiction in database
        self.user_repo
            .update_jurisdiction(
                request.user_id,
                Some(jurisdiction.country.clone()),
                jurisdiction.state.clone(),
            )
            .await?;

        // Store jurisdiction determination in compliance records
        let jurisdiction_data = serde_json::json!({
            "country": jurisdiction.country,
            "state": jurisdiction.state,
            "determination_method": format!("{:?}", jurisdiction.determination_method),
            "ip_address": request.ip_address,
            "rules": jurisdiction.rules,
            "determined_at": Utc::now().to_rfc3339(),
        });

        self.compliance_repo
            .create(
                request.user_id,
                ComplianceRecordType::AuditTrail,
                &jurisdiction_data,
                None,
            )
            .await?;

        Ok(DetermineJurisdictionResponse {
            user_id: request.user_id,
            jurisdiction,
            determined_at: Utc::now().to_rfc3339(),
        })
    }

    /// Lookup jurisdiction from IP address using MaxMind GeoIP
    async fn lookup_ip_jurisdiction(&self, ip: &IpAddr) -> Result<Option<Jurisdiction>, AppError> {
        let reader = match &self.geoip_reader {
            Some(r) => r,
            None => {
                tracing::warn!("GeoIP database not available, skipping IP lookup");
                return Ok(None);
            }
        };

        match reader.lookup::<geoip2::City>(*ip) {
            Ok(city) => {
                let country = city
                    .country
                    .and_then(|c| c.iso_code)
                    .ok_or_else(|| AppError::InternalError("Country not found in GeoIP data".to_string()))?;

                let state = city
                    .subdivisions
                    .and_then(|subdivisions| {
                        subdivisions.first().and_then(|s| s.iso_code.map(|c| c.to_string()))
                    });

                Ok(Some(Jurisdiction {
                    country: country.to_string(),
                    state,
                    rules: vec![],
                    determination_method: DeterminationMethod::IpAddress,
                }))
            }
            Err(MaxMindDBError::AddressNotFoundError(_)) => {
                tracing::debug!("IP address {} not found in GeoIP database", ip);
                Ok(None)
            }
            Err(e) => {
                tracing::error!("GeoIP lookup error: {}", e);
                Err(AppError::InternalError(format!("GeoIP lookup failed: {}", e)))
            }
        }
    }

    /// Get jurisdiction from user's KYC data
    async fn get_jurisdiction_from_kyc(&self, user_id: Uuid) -> Result<Option<Jurisdiction>, AppError> {
        // Get latest KYC verification record
        let kyc_record = self
            .compliance_repo
            .get_latest_by_user_and_type(user_id, ComplianceRecordType::KycVerification)
            .await?;

        if let Some(record) = kyc_record {
            let kyc_data: serde_json::Value = record.data;
            
            // Try to extract country from KYC data
            if let Some(country) = kyc_data.get("country").and_then(|c| c.as_str()) {
                let state = kyc_data.get("state").and_then(|s| s.as_str()).map(|s| s.to_string());
                
                return Ok(Some(Jurisdiction {
                    country: country.to_string(),
                    state,
                    rules: vec![],
                    determination_method: DeterminationMethod::KycData,
                }));
            }
        }

        Ok(None)
    }

    /// Load compliance rules for a jurisdiction
    /// 
    /// This function loads jurisdiction-specific rules from configuration.
    /// In a production system, this would query a database or external service.
    async fn load_jurisdiction_rules(
        &self,
        country: &str,
        state: Option<&str>,
    ) -> Result<Vec<ComplianceRule>, AppError> {
        let mut rules = vec![];

        // Load country-specific rules
        match country {
            "US" => {
                // United States rules
                rules.push(ComplianceRule {
                    rule_type: RuleType::AccreditedInvestorRequired,
                    description: "Accredited investor status required for investments over $10,000".to_string(),
                    parameters: serde_json::json!({
                        "threshold_usd": 10000,
                        "verification_required": true
                    }),
                });

                // State-specific rules
                if let Some(state_code) = state {
                    match state_code {
                        "CA" => {
                            // California-specific rules
                            rules.push(ComplianceRule {
                                rule_type: RuleType::InvestmentLimit,
                                description: "Maximum investment of $100,000 per asset for non-accredited investors".to_string(),
                                parameters: serde_json::json!({
                                    "max_investment_usd": 100000,
                                    "applies_to": "non_accredited"
                                }),
                            });
                        }
                        "NY" => {
                            // New York-specific rules
                            rules.push(ComplianceRule {
                                rule_type: RuleType::InvestmentLimit,
                                description: "Maximum investment of $50,000 per asset for non-accredited investors".to_string(),
                                parameters: serde_json::json!({
                                    "max_investment_usd": 50000,
                                    "applies_to": "non_accredited"
                                }),
                            });
                            rules.push(ComplianceRule {
                                rule_type: RuleType::HoldingPeriod,
                                description: "Minimum holding period of 12 months".to_string(),
                                parameters: serde_json::json!({
                                    "holding_period_days": 365
                                }),
                            });
                        }
                        _ => {}
                    }
                }
            }
            "GB" => {
                // United Kingdom rules
                rules.push(ComplianceRule {
                    rule_type: RuleType::InvestmentLimit,
                    description: "Maximum 10% of net investable assets for non-sophisticated investors".to_string(),
                    parameters: serde_json::json!({
                        "max_percentage": 10,
                        "applies_to": "non_sophisticated"
                    }),
                });
            }
            "CN" | "KP" | "IR" | "SY" => {
                // Restricted countries (OFAC sanctions)
                rules.push(ComplianceRule {
                    rule_type: RuleType::Restricted,
                    description: "Access restricted due to sanctions".to_string(),
                    parameters: serde_json::json!({
                        "reason": "OFAC_SANCTIONS"
                    }),
                });
            }
            _ => {
                // Default rules for other countries
                rules.push(ComplianceRule {
                    rule_type: RuleType::InvestmentLimit,
                    description: "Maximum investment of $50,000 per asset".to_string(),
                    parameters: serde_json::json!({
                        "max_investment_usd": 50000
                    }),
                });
            }
        }

        Ok(rules)
    }

    /// Check if user's jurisdiction allows a specific action
    pub async fn check_jurisdiction_eligibility(
        &self,
        user_id: Uuid,
        action: &str,
        parameters: &serde_json::Value,
    ) -> Result<EligibilityResult, AppError> {
        // Get user
        let user = self
            .user_repo
            .find_by_id(user_id)
            .await?
            .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

        // Check if user has jurisdiction set
        let country = user.jurisdiction_country.ok_or_else(|| {
            AppError::ValidationError("User jurisdiction not determined. Please complete jurisdiction determination.".to_string())
        })?;

        // Load jurisdiction rules
        let rules = self.load_jurisdiction_rules(&country, user.jurisdiction_state.as_deref()).await?;

        // Check for restricted jurisdiction
        if rules.iter().any(|r| matches!(r.rule_type, RuleType::Restricted)) {
            return Ok(EligibilityResult {
                eligible: false,
                reasons: vec!["Access restricted in your jurisdiction due to sanctions".to_string()],
                required_actions: vec![],
            });
        }

        // Check action-specific rules
        match action {
            "purchase_asset" => {
                self.check_purchase_eligibility(&rules, parameters).await
            }
            "transfer_ownership" => {
                self.check_transfer_eligibility(&rules, parameters).await
            }
            _ => Ok(EligibilityResult {
                eligible: true,
                reasons: vec![],
                required_actions: vec![],
            }),
        }
    }

    /// Check if purchase is allowed under jurisdiction rules
    async fn check_purchase_eligibility(
        &self,
        rules: &[ComplianceRule],
        parameters: &serde_json::Value,
    ) -> Result<EligibilityResult, AppError> {
        let mut reasons = vec![];
        let mut required_actions = vec![];
        let mut eligible = true;

        let investment_amount = parameters
            .get("investment_amount_usd")
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0);

        let is_accredited = parameters
            .get("is_accredited_investor")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);

        // Check investment limits
        for rule in rules {
            match rule.rule_type {
                RuleType::InvestmentLimit => {
                    if let Some(max_investment) = rule.parameters.get("max_investment_usd").and_then(|v| v.as_f64()) {
                        let applies_to = rule.parameters.get("applies_to").and_then(|v| v.as_str());
                        
                        let rule_applies = match applies_to {
                            Some("non_accredited") => !is_accredited,
                            Some("non_sophisticated") => !is_accredited,
                            _ => true,
                        };

                        if rule_applies && investment_amount > max_investment {
                            eligible = false;
                            reasons.push(format!(
                                "Investment amount ${:.2} exceeds maximum of ${:.2} for your jurisdiction",
                                investment_amount, max_investment
                            ));
                        }
                    }
                }
                RuleType::AccreditedInvestorRequired => {
                    if let Some(threshold) = rule.parameters.get("threshold_usd").and_then(|v| v.as_f64()) {
                        if investment_amount > threshold && !is_accredited {
                            eligible = false;
                            reasons.push(format!(
                                "Accredited investor status required for investments over ${:.2}",
                                threshold
                            ));
                            required_actions.push("Complete accredited investor verification".to_string());
                        }
                    }
                }
                RuleType::AssetTypeRestriction => {
                    if let Some(restricted_types) = rule.parameters.get("restricted_asset_types").and_then(|v| v.as_array()) {
                        if let Some(asset_type) = parameters.get("asset_type").and_then(|v| v.as_str()) {
                            if restricted_types.iter().any(|t| t.as_str() == Some(asset_type)) {
                                eligible = false;
                                reasons.push(format!("Asset type '{}' is restricted in your jurisdiction", asset_type));
                            }
                        }
                    }
                }
                _ => {}
            }
        }

        Ok(EligibilityResult {
            eligible,
            reasons,
            required_actions,
        })
    }

    /// Check if transfer is allowed under jurisdiction rules
    async fn check_transfer_eligibility(
        &self,
        rules: &[ComplianceRule],
        parameters: &serde_json::Value,
    ) -> Result<EligibilityResult, AppError> {
        let mut reasons = vec![];
        let mut required_actions = vec![];
        let mut eligible = true;

        let holding_period_days = parameters
            .get("holding_period_days")
            .and_then(|v| v.as_i64())
            .unwrap_or(0);

        // Check holding period requirements
        for rule in rules {
            if let RuleType::HoldingPeriod = rule.rule_type {
                if let Some(required_days) = rule.parameters.get("holding_period_days").and_then(|v| v.as_i64()) {
                    if holding_period_days < required_days {
                        eligible = false;
                        reasons.push(format!(
                            "Minimum holding period of {} days required. Current holding: {} days",
                            required_days, holding_period_days
                        ));
                    }
                }
            }
        }

        Ok(EligibilityResult {
            eligible,
            reasons,
            required_actions,
        })
    }

    /// Get user's current jurisdiction
    pub async fn get_user_jurisdiction(&self, user_id: Uuid) -> Result<Option<Jurisdiction>, AppError> {
        let user = self
            .user_repo
            .find_by_id(user_id)
            .await?
            .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

        if let Some(country) = user.jurisdiction_country {
            let rules = self.load_jurisdiction_rules(&country, user.jurisdiction_state.as_deref()).await?;
            
            Ok(Some(Jurisdiction {
                country,
                state: user.jurisdiction_state,
                rules,
                determination_method: DeterminationMethod::Manual,
            }))
        } else {
            Ok(None)
        }
    }
}

/// Result of eligibility check
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EligibilityResult {
    pub eligible: bool,
    pub reasons: Vec<String>,
    pub required_actions: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rule_type_display() {
        assert_eq!(RuleType::InvestmentLimit.to_string(), "INVESTMENT_LIMIT");
        assert_eq!(RuleType::AccreditedInvestorRequired.to_string(), "ACCREDITED_INVESTOR_REQUIRED");
        assert_eq!(RuleType::AssetTypeRestriction.to_string(), "ASSET_TYPE_RESTRICTION");
        assert_eq!(RuleType::HoldingPeriod.to_string(), "HOLDING_PERIOD");
        assert_eq!(RuleType::Restricted.to_string(), "RESTRICTED");
    }
}

#[cfg(test)]
#[path = "jurisdiction_test.rs"]
mod jurisdiction_test;
