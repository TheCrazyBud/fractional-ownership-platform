use crate::clients::edgar::EdgarClient;
use crate::error::AppError;
use crate::models::asset::Asset;
use crate::models::disclosure::*;
use crate::models::securities_exemption::SecuritiesExemption;
use crate::repositories::asset::AssetRepository;
use crate::repositories::disclosure::DisclosureRepository;
use crate::repositories::securities_exemption::SecuritiesExemptionRepository;
use crate::services::disclosure_templates::DisclosureTemplates;
use crate::services::ipfs::IpfsService;
use crate::services::notification::NotificationService;
use chrono::{DateTime, Datelike, Duration, Utc};
use std::sync::Arc;
use uuid::Uuid;

pub struct DisclosureService {
    repository: Arc<DisclosureRepository>,
    asset_repository: Arc<AssetRepository>,
    exemption_repository: Arc<SecuritiesExemptionRepository>,
    edgar_client: Arc<EdgarClient>,
    ipfs_service: Arc<IpfsService>,
    notification_service: Arc<NotificationService>,
}

impl DisclosureService {
    pub fn new(
        repository: Arc<DisclosureRepository>,
        asset_repository: Arc<AssetRepository>,
        exemption_repository: Arc<SecuritiesExemptionRepository>,
        edgar_client: Arc<EdgarClient>,
        ipfs_service: Arc<IpfsService>,
        notification_service: Arc<NotificationService>,
    ) -> Self {
        Self {
            repository,
            asset_repository,
            exemption_repository,
            edgar_client,
            ipfs_service,
            notification_service,
        }
    }

    /// Generate Form C for Regulation Crowdfunding
    pub async fn generate_form_c(
        &self,
        asset_id: Uuid,
        exemption_id: Uuid,
        form_data: FormCData,
    ) -> Result<DisclosureDocument, AppError> {
        // Fetch asset and exemption
        let asset = self.asset_repository.get_asset(asset_id).await?;
        let exemption = self.exemption_repository.get_exemption(exemption_id).await?;

        // Generate Form C XML
        let document_content = DisclosureTemplates::form_c_template(&asset, &exemption, &form_data)?;

        // Store in IPFS
        let ipfs_hash = self.ipfs_service.upload(document_content.as_bytes()).await?;

        // Calculate due date (must be filed before offering starts)
        let due_date = Some(form_data.offering_deadline - Duration::days(30));

        // Create disclosure document
        let document_data = serde_json::to_value(&form_data)
            .map_err(|e| AppError::SerializationError(e.to_string()))?;

        let mut disclosure = self
            .repository
            .create_disclosure(
                asset_id,
                exemption_id,
                DocumentType::FormC,
                None,
                document_data,
                due_date,
            )
            .await?;

        // Update with IPFS hash
        disclosure = self.repository.update_ipfs_hash(disclosure.id, ipfs_hash).await?;

        Ok(disclosure)
    }

    /// Generate Offering Circular for Regulation A
    pub async fn generate_offering_circular(
        &self,
        asset_id: Uuid,
        exemption_id: Uuid,
        circular_data: OfferingCircularData,
    ) -> Result<DisclosureDocument, AppError> {
        // Fetch asset and exemption
        let asset = self.asset_repository.get_asset(asset_id).await?;
        let exemption = self.exemption_repository.get_exemption(exemption_id).await?;

        // Generate offering circular HTML
        let document_content =
            DisclosureTemplates::offering_circular_template(&asset, &exemption, &circular_data)?;

        // Store in IPFS
        let ipfs_hash = self.ipfs_service.upload(document_content.as_bytes()).await?;

        // Create disclosure document
        let document_data = serde_json::to_value(&circular_data)
            .map_err(|e| AppError::SerializationError(e.to_string()))?;

        let mut disclosure = self
            .repository
            .create_disclosure(
                asset_id,
                exemption_id,
                DocumentType::OfferingCircular,
                None,
                document_data,
                None,
            )
            .await?;

        // Update with IPFS hash
        disclosure = self.repository.update_ipfs_hash(disclosure.id, ipfs_hash).await?;

        Ok(disclosure)
    }

    /// Generate Annual Report for Regulation A Tier 2
    pub async fn generate_annual_report(
        &self,
        asset_id: Uuid,
        year: i32,
        report_data: PeriodicReportData,
    ) -> Result<DisclosureDocument, AppError> {
        // Fetch asset
        let asset = self.asset_repository.get_asset(asset_id).await?;

        // Get exemption for this asset
        let exemptions = self.exemption_repository.get_exemptions_by_asset(asset_id).await?;
        let exemption = exemptions
            .first()
            .ok_or_else(|| AppError::NotFound("No exemption found for asset".to_string()))?;

        // Generate annual report HTML
        let document_content = DisclosureTemplates::annual_report_template(&asset, &report_data)?;

        // Store in IPFS
        let ipfs_hash = self.ipfs_service.upload(document_content.as_bytes()).await?;

        // Calculate due date (120 days after fiscal year end)
        let fiscal_year_end = Utc::now()
            .with_year(year)
            .unwrap()
            .with_month(12)
            .unwrap()
            .with_day(31)
            .unwrap();
        let due_date = Some(fiscal_year_end + Duration::days(120));

        // Create disclosure document
        let document_data = serde_json::to_value(&report_data)
            .map_err(|e| AppError::SerializationError(e.to_string()))?;

        let filing_period = format!("ANNUAL_{}", year);

        let mut disclosure = self
            .repository
            .create_disclosure(
                asset_id,
                exemption.id,
                DocumentType::AnnualReport,
                Some(filing_period),
                document_data,
                due_date,
            )
            .await?;

        // Update with IPFS hash
        disclosure = self.repository.update_ipfs_hash(disclosure.id, ipfs_hash).await?;

        Ok(disclosure)
    }

    /// Generate Semi-Annual Report for Regulation A Tier 2
    pub async fn generate_semi_annual_report(
        &self,
        asset_id: Uuid,
        period: String,
        report_data: PeriodicReportData,
    ) -> Result<DisclosureDocument, AppError> {
        // Fetch asset
        let asset = self.asset_repository.get_asset(asset_id).await?;

        // Get exemption for this asset
        let exemptions = self.exemption_repository.get_exemptions_by_asset(asset_id).await?;
        let exemption = exemptions
            .first()
            .ok_or_else(|| AppError::NotFound("No exemption found for asset".to_string()))?;

        // Generate semi-annual report HTML
        let document_content =
            DisclosureTemplates::semi_annual_report_template(&asset, &report_data)?;

        // Store in IPFS
        let ipfs_hash = self.ipfs_service.upload(document_content.as_bytes()).await?;

        // Calculate due date (60 days after period end)
        let due_date = Some(Utc::now() + Duration::days(60));

        // Create disclosure document
        let document_data = serde_json::to_value(&report_data)
            .map_err(|e| AppError::SerializationError(e.to_string()))?;

        let mut disclosure = self
            .repository
            .create_disclosure(
                asset_id,
                exemption.id,
                DocumentType::SemiAnnualReport,
                Some(period),
                document_data,
                due_date,
            )
            .await?;

        // Update with IPFS hash
        disclosure = self.repository.update_ipfs_hash(disclosure.id, ipfs_hash).await?;

        Ok(disclosure)
    }

    /// Record a material event
    pub async fn record_material_event(
        &self,
        asset_id: Uuid,
        event_type: MaterialEventType,
        description: String,
        event_date: DateTime<Utc>,
        disclosure_required: bool,
    ) -> Result<MaterialEvent, AppError> {
        let event = self
            .repository
            .create_material_event(asset_id, event_type, description, event_date, disclosure_required)
            .await?;

        Ok(event)
    }

    /// Generate material event disclosure
    pub async fn generate_material_event_disclosure(
        &self,
        event_id: Uuid,
        disclosure_data: MaterialEventDisclosureData,
    ) -> Result<DisclosureDocument, AppError> {
        // Fetch material event
        let event = self.repository.get_material_event(event_id).await?;

        // Fetch asset
        let asset = self.asset_repository.get_asset(event.asset_id).await?;

        // Get exemption for this asset
        let exemptions = self
            .exemption_repository
            .get_exemptions_by_asset(event.asset_id)
            .await?;
        let exemption = exemptions
            .first()
            .ok_or_else(|| AppError::NotFound("No exemption found for asset".to_string()))?;

        // Generate material event disclosure HTML
        let document_content =
            DisclosureTemplates::material_event_template(&asset, &disclosure_data)?;

        // Store in IPFS
        let ipfs_hash = self.ipfs_service.upload(document_content.as_bytes()).await?;

        // Material events must be disclosed within 4 business days
        let due_date = Some(event.event_date + Duration::days(4));

        // Create disclosure document
        let document_data = serde_json::to_value(&disclosure_data)
            .map_err(|e| AppError::SerializationError(e.to_string()))?;

        let mut disclosure = self
            .repository
            .create_disclosure(
                event.asset_id,
                exemption.id,
                DocumentType::MaterialEvent,
                None,
                document_data,
                due_date,
            )
            .await?;

        // Update with IPFS hash
        disclosure = self.repository.update_ipfs_hash(disclosure.id, ipfs_hash).await?;

        // Link disclosure to event
        self.repository
            .link_disclosure_to_event(event_id, disclosure.id)
            .await?;

        Ok(disclosure)
    }

    /// File disclosure with SEC EDGAR
    pub async fn file_disclosure(&self, document_id: Uuid) -> Result<String, AppError> {
        // Fetch disclosure document
        let disclosure = self.repository.get_disclosure(document_id).await?;

        // Verify document is ready for filing
        if disclosure.status != DisclosureStatus::PendingReview {
            return Err(AppError::ValidationError(
                "Document must be in PENDING_REVIEW status to file".to_string(),
            ));
        }

        // Get document content from IPFS
        let ipfs_hash = disclosure
            .ipfs_hash
            .ok_or_else(|| AppError::ValidationError("Document not uploaded to IPFS".to_string()))?;

        let document_bytes = self.ipfs_service.retrieve(&ipfs_hash).await?;
        let document_content = String::from_utf8(document_bytes)
            .map_err(|e| AppError::InternalServerError(format!("Failed to decode document: {}", e)))?;

        // File with SEC EDGAR
        let filing_id = self
            .edgar_client
            .file_disclosure(&document_content, disclosure.document_type.clone())
            .await?;

        // Update disclosure status
        self.repository
            .update_disclosure_status(
                document_id,
                DisclosureStatus::Filed,
                Some(filing_id.clone()),
                Some(Utc::now()),
            )
            .await?;

        Ok(filing_id)
    }

    /// Notify investors of new disclosure
    pub async fn notify_investors(&self, document_id: Uuid) -> Result<u64, AppError> {
        // Fetch disclosure document
        let disclosure = self.repository.get_disclosure(document_id).await?;

        // Get all investors for this asset
        // This would typically query the ownership records
        // For now, we'll return a placeholder count
        let investor_count = 0u64;

        // Send notifications (implementation would depend on notification service)
        // self.notification_service.notify_disclosure(disclosure.asset_id, document_id).await?;

        Ok(investor_count)
    }

    /// Check for upcoming filing deadlines
    pub async fn check_filing_deadlines(
        &self,
        days_ahead: i64,
    ) -> Result<Vec<DisclosureDocument>, AppError> {
        let upcoming = self.repository.get_upcoming_deadlines(days_ahead).await?;
        Ok(upcoming)
    }

    /// Get all disclosures for an asset
    pub async fn get_asset_disclosures(
        &self,
        asset_id: Uuid,
    ) -> Result<Vec<DisclosureDocument>, AppError> {
        self.repository.get_disclosures_by_asset(asset_id).await
    }

    /// Get material events for an asset
    pub async fn get_asset_material_events(
        &self,
        asset_id: Uuid,
    ) -> Result<Vec<MaterialEvent>, AppError> {
        self.repository.get_material_events_by_asset(asset_id).await
    }
}
