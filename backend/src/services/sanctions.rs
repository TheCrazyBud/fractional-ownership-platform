use crate::error::AppError;
use crate::models::compliance::ComplianceRecordType;
use crate::repositories::compliance::ComplianceRepository;
use chrono::Utc;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

/// OFAC SDN (Specially Designated Nationals) list URL
const OFAC_SDN_XML_URL: &str = "https://www.treasury.gov/ofac/downloads/sdn.xml";
const OFAC_SDN_CSV_URL: &str = "https://www.treasury.gov/ofac/downloads/sdn.csv";

/// Sanctioned countries list (OFAC comprehensive sanctions)
const SANCTIONED_COUNTRIES: &[&str] = &[
    "KP", // North Korea
    "IR", // Iran
    "SY", // Syria
    "CU", // Cuba
    "CN", // China (partial sanctions)
];

/// Sanctions screening service
#[derive(Clone)]
pub struct SanctionsService {
    compliance_repo: ComplianceRepository,
    http_client: Client,
    /// In-memory cache of sanctioned entities (names, addresses, countries)
    sanctioned_entities: Arc<RwLock<SanctionedEntities>>,
}

/// Sanctioned entities cache
#[derive(Debug, Clone, Default)]
struct SanctionedEntities {
    /// Sanctioned individual and entity names
    names: HashSet<String>,
    /// Sanctioned wallet addresses (if available)
    addresses: HashSet<String>,
    /// Sanctioned countries (ISO 2-letter codes)
    countries: HashSet<String>,
    /// Last update timestamp
    last_updated: Option<chrono::DateTime<Utc>>,
}

/// OFAC SDN entry (simplified)
#[derive(Debug, Clone, Serialize, Deserialize)]
struct SdnEntry {
    pub uid: String,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub full_name: String,
    pub sdn_type: String, // "Individual" or "Entity"
    pub programs: Vec<String>,
    pub addresses: Vec<SdnAddress>,
}

/// OFAC SDN address
#[derive(Debug, Clone, Serialize, Deserialize)]
struct SdnAddress {
    pub country: Option<String>,
    pub address1: Option<String>,
    pub city: Option<String>,
}

/// Sanctions screening request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SanctionsScreeningRequest {
    pub user_id: Uuid,
    pub full_name: Option<String>,
    pub country: Option<String>,
    pub wallet_address: Option<String>,
    pub ip_address: Option<String>,
}

/// Sanctions screening response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SanctionsScreeningResponse {
    pub user_id: Uuid,
    pub is_sanctioned: bool,
    pub match_type: Option<String>, // "name", "country", "address", "ip"
    pub match_details: Option<String>,
    pub screened_at: String,
}

impl SanctionsService {
    /// Create a new sanctions service
    pub fn new(compliance_repo: ComplianceRepository) -> Self {
        let mut sanctioned_countries = HashSet::new();
        for country in SANCTIONED_COUNTRIES {
            sanctioned_countries.insert(country.to_string());
        }

        let sanctioned_entities = SanctionedEntities {
            names: HashSet::new(),
            addresses: HashSet::new(),
            countries: sanctioned_countries,
            last_updated: None,
        };

        Self {
            compliance_repo,
            http_client: Client::new(),
            sanctioned_entities: Arc::new(RwLock::new(sanctioned_entities)),
        }
    }

    /// Initialize sanctions data by downloading OFAC SDN list
    /// This should be called on service startup and periodically (daily/weekly)
    pub async fn initialize(&self) -> Result<(), AppError> {
        tracing::info!("Initializing sanctions screening service...");
        
        // Try to download and parse OFAC SDN list
        match self.download_ofac_sdn_list().await {
            Ok(entries) => {
                self.update_sanctioned_entities(entries).await?;
                tracing::info!("Sanctions screening service initialized successfully");
                Ok(())
            }
            Err(e) => {
                tracing::warn!("Failed to download OFAC SDN list: {}. Using default sanctioned countries only.", e);
                // Continue with just sanctioned countries
                Ok(())
            }
        }
    }

    /// Download OFAC SDN list (CSV format for simplicity)
    async fn download_ofac_sdn_list(&self) -> Result<Vec<SdnEntry>, AppError> {
        tracing::info!("Downloading OFAC SDN list from {}", OFAC_SDN_CSV_URL);

        let response = self
            .http_client
            .get(OFAC_SDN_CSV_URL)
            .timeout(std::time::Duration::from_secs(30))
            .send()
            .await
            .map_err(|e| AppError::InternalError(format!("Failed to download OFAC SDN list: {}", e)))?;

        if !response.status().is_success() {
            return Err(AppError::InternalError(format!(
                "OFAC SDN list download failed with status: {}",
                response.status()
            )));
        }

        let csv_content = response
            .text()
            .await
            .map_err(|e| AppError::InternalError(format!("Failed to read OFAC SDN list: {}", e)))?;

        self.parse_ofac_sdn_csv(&csv_content)
    }

    /// Parse OFAC SDN CSV format
    /// CSV format: ent_num,SDN_Name,SDN_Type,Program,Title,Call_Sign,Vess_type,Tonnage,GRT,Vess_flag,Vess_owner,Remarks
    fn parse_ofac_sdn_csv(&self, csv_content: &str) -> Result<Vec<SdnEntry>, AppError> {
        let mut entries = Vec::new();
        let mut reader = csv::ReaderBuilder::new()
            .has_headers(true)
            .from_reader(csv_content.as_bytes());

        for result in reader.records() {
            let record = result.map_err(|e| {
                AppError::InternalError(format!("Failed to parse CSV record: {}", e))
            })?;

            if record.len() < 4 {
                continue;
            }

            let uid = record.get(0).unwrap_or("").to_string();
            let full_name = record.get(1).unwrap_or("").to_string();
            let sdn_type = record.get(2).unwrap_or("").to_string();
            let program = record.get(3).unwrap_or("").to_string();

            if full_name.is_empty() {
                continue;
            }

            entries.push(SdnEntry {
                uid,
                first_name: None,
                last_name: None,
                full_name,
                sdn_type,
                programs: vec![program],
                addresses: Vec::new(),
            });
        }

        tracing::info!("Parsed {} SDN entries from OFAC list", entries.len());
        Ok(entries)
    }

    /// Update sanctioned entities cache
    async fn update_sanctioned_entities(&self, entries: Vec<SdnEntry>) -> Result<(), AppError> {
        let mut entities = self.sanctioned_entities.write().await;

        // Clear existing names (keep countries)
        entities.names.clear();

        // Add all names from SDN list (normalized to lowercase for matching)
        for entry in entries {
            entities.names.insert(entry.full_name.to_lowercase());
            
            // Also add individual name components if available
            if let Some(first_name) = entry.first_name {
                if !first_name.is_empty() {
                    entities.names.insert(first_name.to_lowercase());
                }
            }
            if let Some(last_name) = entry.last_name {
                if !last_name.is_empty() {
                    entities.names.insert(last_name.to_lowercase());
                }
            }
        }

        entities.last_updated = Some(Utc::now());
        
        tracing::info!(
            "Updated sanctions cache: {} names, {} countries",
            entities.names.len(),
            entities.countries.len()
        );

        Ok(())
    }

    /// Screen user for sanctions during registration
    /// Checks: name (from KYC), country (from IP/KYC), wallet address
    pub async fn screen_registration(
        &self,
        request: SanctionsScreeningRequest,
    ) -> Result<SanctionsScreeningResponse, AppError> {
        let entities = self.sanctioned_entities.read().await;

        // Check country sanctions
        if let Some(country) = &request.country {
            let country_upper = country.to_uppercase();
            if entities.countries.contains(&country_upper) {
                return self.create_sanctioned_response(
                    request.user_id,
                    "country",
                    &format!("Country {} is sanctioned", country_upper),
                ).await;
            }
        }

        // Check name sanctions (fuzzy matching)
        if let Some(full_name) = &request.full_name {
            let name_lower = full_name.to_lowercase();
            
            // Exact match
            if entities.names.contains(&name_lower) {
                return self.create_sanctioned_response(
                    request.user_id,
                    "name",
                    &format!("Name '{}' matches OFAC SDN list", full_name),
                ).await;
            }

            // Fuzzy match (check if any sanctioned name is contained in the full name)
            for sanctioned_name in entities.names.iter() {
                if name_lower.contains(sanctioned_name) || sanctioned_name.contains(&name_lower) {
                    return self.create_sanctioned_response(
                        request.user_id,
                        "name",
                        &format!("Name '{}' partially matches OFAC SDN list entry", full_name),
                    ).await;
                }
            }
        }

        // Check wallet address sanctions
        if let Some(wallet_address) = &request.wallet_address {
            let address_lower = wallet_address.to_lowercase();
            if entities.addresses.contains(&address_lower) {
                return self.create_sanctioned_response(
                    request.user_id,
                    "address",
                    &format!("Wallet address {} is sanctioned", wallet_address),
                ).await;
            }
        }

        // No sanctions match found
        self.create_clean_response(request.user_id).await
    }

    /// Screen transaction for sanctions
    /// Checks: sender and receiver addresses, countries
    pub async fn screen_transaction(
        &self,
        user_id: Uuid,
        wallet_address: &str,
        country: Option<&str>,
    ) -> Result<SanctionsScreeningResponse, AppError> {
        let entities = self.sanctioned_entities.read().await;

        // Check country sanctions
        if let Some(country_code) = country {
            let country_upper = country_code.to_uppercase();
            if entities.countries.contains(&country_upper) {
                return self.create_sanctioned_response(
                    user_id,
                    "country",
                    &format!("Transaction from sanctioned country {}", country_upper),
                ).await;
            }
        }

        // Check wallet address sanctions
        let address_lower = wallet_address.to_lowercase();
        if entities.addresses.contains(&address_lower) {
            return self.create_sanctioned_response(
                user_id,
                "address",
                &format!("Wallet address {} is sanctioned", wallet_address),
            ).await;
        }

        // No sanctions match found
        self.create_clean_response(user_id).await
    }

    /// Check if a country is sanctioned
    pub async fn is_country_sanctioned(&self, country_code: &str) -> bool {
        let entities = self.sanctioned_entities.read().await;
        entities.countries.contains(&country_code.to_uppercase())
    }

    /// Check if a wallet address is sanctioned
    pub async fn is_address_sanctioned(&self, wallet_address: &str) -> bool {
        let entities = self.sanctioned_entities.read().await;
        entities.addresses.contains(&wallet_address.to_lowercase())
    }

    /// Get last update timestamp
    pub async fn get_last_update(&self) -> Option<chrono::DateTime<Utc>> {
        let entities = self.sanctioned_entities.read().await;
        entities.last_updated
    }

    /// Get sanctions statistics
    pub async fn get_statistics(&self) -> SanctionsStatistics {
        let entities = self.sanctioned_entities.read().await;
        SanctionsStatistics {
            total_names: entities.names.len(),
            total_addresses: entities.addresses.len(),
            total_countries: entities.countries.len(),
            last_updated: entities.last_updated,
        }
    }

    /// Create sanctioned response and store record
    async fn create_sanctioned_response(
        &self,
        user_id: Uuid,
        match_type: &str,
        match_details: &str,
    ) -> Result<SanctionsScreeningResponse, AppError> {
        let screened_at = Utc::now();

        // Store sanctions check record
        let sanctions_data = serde_json::json!({
            "is_sanctioned": true,
            "match_type": match_type,
            "match_details": match_details,
            "screened_at": screened_at.to_rfc3339(),
        });

        self.compliance_repo
            .create(
                user_id,
                ComplianceRecordType::SanctionsCheck,
                &sanctions_data,
                None,
            )
            .await?;

        tracing::warn!(
            "User {} flagged for sanctions: {} - {}",
            user_id,
            match_type,
            match_details
        );

        Ok(SanctionsScreeningResponse {
            user_id,
            is_sanctioned: true,
            match_type: Some(match_type.to_string()),
            match_details: Some(match_details.to_string()),
            screened_at: screened_at.to_rfc3339(),
        })
    }

    /// Create clean response and store record
    async fn create_clean_response(
        &self,
        user_id: Uuid,
    ) -> Result<SanctionsScreeningResponse, AppError> {
        let screened_at = Utc::now();

        // Store sanctions check record
        let sanctions_data = serde_json::json!({
            "is_sanctioned": false,
            "screened_at": screened_at.to_rfc3339(),
        });

        self.compliance_repo
            .create(
                user_id,
                ComplianceRecordType::SanctionsCheck,
                &sanctions_data,
                None,
            )
            .await?;

        Ok(SanctionsScreeningResponse {
            user_id,
            is_sanctioned: false,
            match_type: None,
            match_details: None,
            screened_at: screened_at.to_rfc3339(),
        })
    }
}

/// Sanctions statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SanctionsStatistics {
    pub total_names: usize,
    pub total_addresses: usize,
    pub total_countries: usize,
    pub last_updated: Option<chrono::DateTime<Utc>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sanctioned_countries() {
        assert!(SANCTIONED_COUNTRIES.contains(&"KP")); // North Korea
        assert!(SANCTIONED_COUNTRIES.contains(&"IR")); // Iran
        assert!(SANCTIONED_COUNTRIES.contains(&"SY")); // Syria
        assert!(SANCTIONED_COUNTRIES.contains(&"CU")); // Cuba
    }

    // Note: parse_csv_line test removed as it requires async context and database connection
    // The CSV parsing functionality is tested through integration tests
}

#[cfg(test)]
#[path = "sanctions_test.rs"]
mod sanctions_test;
