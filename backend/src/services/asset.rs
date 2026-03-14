use crate::error::AppError;
use crate::models::asset::{Asset, AssetType, CreateAssetRequest, Location};
use crate::models::document::{AllowedFileType, AssetDocument};
use crate::models::fee::{ListingFeePayment, ListingFeeSchedule};
use crate::models::verification::{CreateVerificationRequest, VerificationReport, VerificationRequest, VerificationType};
use crate::repositories::asset::AssetRepository;
use crate::repositories::document::DocumentRepository;
use crate::repositories::verification::VerificationRepository;
use crate::services::encryption::EncryptionService;
use crate::services::ipfs::IpfsService;
use crate::services::verification::VerificationService;
use rust_decimal::Decimal;
use std::path::Path;
use uuid::Uuid;

/// Asset service for managing asset listings
#[derive(Clone)]
pub struct AssetService {
    asset_repo: AssetRepository,
    document_repo: DocumentRepository,
    encryption_service: EncryptionService,
    ipfs_service: IpfsService,
    verification_service: Option<VerificationService>,
    fee_schedule: ListingFeeSchedule,
}

impl AssetService {
    /// Create a new asset service
    pub fn new(
        asset_repo: AssetRepository,
        document_repo: DocumentRepository,
        encryption_service: EncryptionService,
        ipfs_service: IpfsService,
    ) -> Self {
        Self {
            asset_repo,
            document_repo,
            encryption_service,
            ipfs_service,
            verification_service: None,
            fee_schedule: ListingFeeSchedule::default(),
        }
    }

    /// Create a new asset service with verification support
    pub fn with_verification(
        asset_repo: AssetRepository,
        document_repo: DocumentRepository,
        encryption_service: EncryptionService,
        ipfs_service: IpfsService,
        verification_service: VerificationService,
    ) -> Self {
        Self {
            asset_repo,
            document_repo,
            encryption_service,
            ipfs_service,
            verification_service: Some(verification_service),
            fee_schedule: ListingFeeSchedule::default(),
        }
    }

    /// Create a new asset service with custom fee schedule
    pub fn with_fee_schedule(
        asset_repo: AssetRepository,
        document_repo: DocumentRepository,
        encryption_service: EncryptionService,
        ipfs_service: IpfsService,
        fee_schedule: ListingFeeSchedule,
    ) -> Self {
        Self {
            asset_repo,
            document_repo,
            encryption_service,
            ipfs_service,
            verification_service: None,
            fee_schedule,
        }
    }

    /// Create a new asset listing
    /// 
    /// Validates:
    /// - Required fields are present and non-empty (Requirement 1.1)
    /// - Fraction count equals 100% ownership (Requirement 1.3)
    /// - Valuation is positive
    /// - Location information is provided
    pub async fn create_asset_listing(
        &self,
        request: CreateAssetRequest,
    ) -> Result<Asset, AppError> {
        // Validate required fields (Requirement 1.1)
        self.validate_required_fields(&request)?;

        // Validate fraction structure (Requirement 1.3)
        self.validate_fraction_structure(request.fraction_count)?;

        // Validate valuation is positive
        if request.valuation <= Decimal::ZERO {
            return Err(AppError::ValidationError(
                "Valuation must be positive".to_string(),
            ));
        }

        // Create asset in database
        let asset = self
            .asset_repo
            .create(
                request.asset_type,
                &request.title,
                Some(&request.description),
                request.valuation,
                request.location.country.as_deref(),
                request.location.state.as_deref(),
                request.location.city.as_deref(),
                request.fraction_count,
            )
            .await?;

        Ok(asset)
    }

    /// Validate required fields are present and non-empty
    /// 
    /// Requirements 1.1: Platform SHALL validate completeness of required information
    /// (asset type, description, valuation, location, legal documentation)
    fn validate_required_fields(&self, request: &CreateAssetRequest) -> Result<(), AppError> {
        // Validate title is non-empty
        if request.title.trim().is_empty() {
            return Err(AppError::ValidationError(
                "Title is required and cannot be empty".to_string(),
            ));
        }

        // Validate description is non-empty
        if request.description.trim().is_empty() {
            return Err(AppError::ValidationError(
                "Description is required and cannot be empty".to_string(),
            ));
        }

        // Validate location information is provided
        if request.location.country.is_none() {
            return Err(AppError::ValidationError(
                "Location country is required".to_string(),
            ));
        }

        // Validate location country is non-empty if provided
        if let Some(country) = &request.location.country {
            if country.trim().is_empty() {
                return Err(AppError::ValidationError(
                    "Location country cannot be empty".to_string(),
                ));
            }
        }

        Ok(())
    }

    /// Validate fraction structure sums to 100%
    /// 
    /// Requirement 1.3: Platform SHALL validate that total fractions equal 100% ownership
    fn validate_fraction_structure(&self, fraction_count: i32) -> Result<(), AppError> {
        if fraction_count <= 0 {
            return Err(AppError::ValidationError(
                "Fraction count must be positive".to_string(),
            ));
        }

        // In this implementation, fraction_count represents the total number of fractions
        // that equal 100% ownership. Each fraction represents (100 / fraction_count)% ownership.
        // The validation ensures that the fraction_count is valid (positive).
        // The total always equals 100% by definition.

        Ok(())
    }

    /// Get asset by ID
    pub async fn get_asset(&self, asset_id: uuid::Uuid) -> Result<Asset, AppError> {
        self.asset_repo
            .find_by_id(asset_id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Asset {} not found", asset_id)))
    }

    /// Upload a document for an asset
    /// 
    /// Validates:
    /// - File format is allowed (PDF, DOCX, JPG, PNG) (Requirement 1.2)
    /// - File size is within limits (max 10MB)
    /// - Asset exists
    /// 
    /// Process:
    /// 1. Validate file format and size
    /// 2. Encrypt document using AES-256-GCM
    /// 3. Upload encrypted document to IPFS
    /// 4. Store document metadata in database
    /// 
    /// Requirements 1.2: Platform SHALL verify file formats and store securely with encryption
    pub async fn upload_document(
        &self,
        asset_id: uuid::Uuid,
        filename: &str,
        file_data: &[u8],
    ) -> Result<AssetDocument, AppError> {
        // Verify asset exists
        let _asset = self.get_asset(asset_id).await?;

        // Validate file format
        self.validate_file_format(filename)?;

        // Validate file size (max 10MB)
        self.validate_file_size(file_data.len())?;

        // Encrypt the document
        let encrypted = self.encryption_service.encrypt(file_data)?;

        // Upload encrypted document to IPFS
        let ipfs_cid = self.ipfs_service.upload(&encrypted.encrypted_data).await?;

        // Generate encryption key hash for storage
        let key_material = self
            .encryption_service
            .serialize_key_material(&encrypted.encryption_key, &encrypted.nonce);
        let encryption_key_hash = self.encryption_service.hash_key(&key_material);

        // Determine file type from extension
        let file_type = self.get_file_type(filename)?;

        // Store document metadata in database
        let document = self
            .document_repo
            .create(
                asset_id,
                filename,
                file_type,
                file_data.len() as i64,
                &ipfs_cid,
                &encryption_key_hash,
            )
            .await?;

        tracing::info!(
            "Document uploaded for asset {}: {} (IPFS CID: {})",
            asset_id,
            filename,
            ipfs_cid
        );

        Ok(document)
    }

    /// Get all documents for an asset
    pub async fn get_asset_documents(
        &self,
        asset_id: uuid::Uuid,
    ) -> Result<Vec<AssetDocument>, AppError> {
        // Verify asset exists
        let _asset = self.get_asset(asset_id).await?;

        self.document_repo.find_by_asset_id(asset_id).await
    }

    /// Validate file format
    /// 
    /// Requirements 1.2: Platform SHALL verify file formats
    /// Allowed formats: PDF, DOCX, JPG, PNG
    fn validate_file_format(&self, filename: &str) -> Result<(), AppError> {
        let path = Path::new(filename);
        let extension = path
            .extension()
            .and_then(|ext| ext.to_str())
            .ok_or_else(|| {
                AppError::ValidationError("File must have a valid extension".to_string())
            })?;

        if !AllowedFileType::is_extension_allowed(extension) {
            return Err(AppError::ValidationError(format!(
                "File format '{}' is not allowed. Allowed formats: PDF, DOCX, JPG, PNG",
                extension
            )));
        }

        Ok(())
    }

    /// Validate file size
    /// 
    /// Maximum file size: 10MB
    fn validate_file_size(&self, size: usize) -> Result<(), AppError> {
        const MAX_FILE_SIZE: usize = 10 * 1024 * 1024; // 10MB

        if size == 0 {
            return Err(AppError::ValidationError(
                "File cannot be empty".to_string(),
            ));
        }

        if size > MAX_FILE_SIZE {
            return Err(AppError::ValidationError(format!(
                "File size ({} bytes) exceeds maximum allowed size ({} bytes / 10MB)",
                size, MAX_FILE_SIZE
            )));
        }

        Ok(())
    }

    /// Get file type from filename extension
    fn get_file_type(&self, filename: &str) -> Result<&'static str, AppError> {
        let path = Path::new(filename);
        let extension = path
            .extension()
            .and_then(|ext| ext.to_str())
            .ok_or_else(|| {
                AppError::ValidationError("File must have a valid extension".to_string())
            })?;

        AllowedFileType::from_extension(extension)
            .map(|ft| ft.as_str())
            .ok_or_else(|| {
                AppError::ValidationError(format!("Unsupported file type: {}", extension))
            })
    }

    /// Initiate verification for an asset
    /// 
    /// Requirements 1.4: Platform SHALL initiate third-party verification process
    pub async fn initiate_verification(
        &self,
        asset_id: Uuid,
        verification_type: VerificationType,
    ) -> Result<VerificationRequest, AppError> {
        let verification_service = self
            .verification_service
            .as_ref()
            .ok_or_else(|| AppError::InternalError("Verification service not configured".to_string()))?;

        let request = CreateVerificationRequest {
            asset_id,
            verification_type,
        };

        verification_service.initiate_verification(request).await
    }

    /// Submit verification to provider
    pub async fn submit_verification(
        &self,
        verification_id: Uuid,
    ) -> Result<VerificationRequest, AppError> {
        let verification_service = self
            .verification_service
            .as_ref()
            .ok_or_else(|| AppError::InternalError("Verification service not configured".to_string()))?;

        verification_service.submit_to_provider(verification_id).await
    }

    /// Check verification status
    pub async fn check_verification_status(
        &self,
        verification_id: Uuid,
    ) -> Result<VerificationRequest, AppError> {
        let verification_service = self
            .verification_service
            .as_ref()
            .ok_or_else(|| AppError::InternalError("Verification service not configured".to_string()))?;

        verification_service.check_verification_status(verification_id).await
    }

    /// Get verification report for an asset
    /// 
    /// Requirements 13.3: Platform SHALL publish verification report to potential co-owners
    pub async fn get_verification_report(
        &self,
        asset_id: Uuid,
    ) -> Result<Option<VerificationReport>, AppError> {
        let verification_service = self
            .verification_service
            .as_ref()
            .ok_or_else(|| AppError::InternalError("Verification service not configured".to_string()))?;

        verification_service.get_verification_report(asset_id).await
    }

    /// Get all verification requests for an asset
    pub async fn get_asset_verifications(
        &self,
        asset_id: Uuid,
    ) -> Result<Vec<VerificationRequest>, AppError> {
        let verification_service = self
            .verification_service
            .as_ref()
            .ok_or_else(|| AppError::InternalError("Verification service not configured".to_string()))?;

        verification_service.get_asset_verifications(asset_id).await
    }

    /// Cancel a verification request
    pub async fn cancel_verification(
        &self,
        verification_id: Uuid,
    ) -> Result<VerificationRequest, AppError> {
        let verification_service = self
            .verification_service
            .as_ref()
            .ok_or_else(|| AppError::InternalError("Verification service not configured".to_string()))?;

        verification_service.cancel_verification(verification_id).await
    }

    /// Calculate listing fee for an asset
    /// 
    /// Requirements 1.6: Calculate listing fee based on valuation according to fee schedule
    pub fn calculate_listing_fee(&self, valuation: Decimal) -> Result<Decimal, AppError> {
        self.fee_schedule
            .calculate_fee(valuation)
            .map_err(|e| AppError::ValidationError(e))
    }

    /// Get listing fee payment information for an asset
    /// 
    /// Requirements 1.6: Provide listing fee details to asset owner
    pub fn get_listing_fee_payment(
        &self,
        asset_id: Uuid,
        valuation: Decimal,
    ) -> Result<ListingFeePayment, AppError> {
        ListingFeePayment::new(asset_id, valuation, &self.fee_schedule)
            .map_err(|e| AppError::ValidationError(e))
    }

    /// Set listing fee for an asset
    /// 
    /// Requirements 1.6: Store calculated listing fee
    pub async fn set_listing_fee(
        &self,
        asset_id: Uuid,
    ) -> Result<Asset, AppError> {
        // Get asset to retrieve valuation
        let asset = self.get_asset(asset_id).await?;

        // Calculate fee
        let fee_amount = self.calculate_listing_fee(asset.valuation)?;

        // Store fee in database
        let updated_asset = self.asset_repo.set_listing_fee(asset_id, fee_amount).await?;

        tracing::info!(
            "Listing fee set for asset {}: ${} ({}% of ${})",
            asset_id,
            fee_amount,
            self.fee_schedule.get_tier(asset.valuation)
                .map(|t| t.fee_percentage.to_string())
                .unwrap_or_else(|| "unknown".to_string()),
            asset.valuation
        );

        Ok(updated_asset)
    }

    /// Mark listing fee as paid
    /// 
    /// Requirements 1.7: Record listing fee payment
    pub async fn mark_listing_fee_paid(
        &self,
        asset_id: Uuid,
    ) -> Result<Asset, AppError> {
        let asset = self.asset_repo.mark_listing_fee_paid(asset_id).await?;

        tracing::info!(
            "Listing fee marked as paid for asset {}: ${}",
            asset_id,
            asset.listing_fee_amount.unwrap_or(Decimal::ZERO)
        );

        Ok(asset)
    }

    /// Publish asset to marketplace after fee payment
    /// 
    /// Requirements 1.7: Publish listing after payment confirmation
    pub async fn publish_asset(
        &self,
        asset_id: Uuid,
    ) -> Result<Asset, AppError> {
        // Get asset to verify it's ready for publication
        let asset = self.get_asset(asset_id).await?;

        // Verify asset is ready for publication (verified and fee paid)
        if !asset.is_ready_for_publication() {
            return Err(AppError::ValidationError(
                "Asset is not ready for publication. Must be verified and listing fee must be paid.".to_string()
            ));
        }

        // Publish asset
        let published_asset = self.asset_repo.publish_asset(asset_id).await?;

        tracing::info!(
            "Asset {} published to marketplace: {}",
            asset_id,
            published_asset.title
        );

        Ok(published_asset)
    }

    /// Process listing fee payment and publish asset
    /// 
    /// This is a convenience method that combines marking fee as paid and publishing
    /// 
    /// Requirements 1.7: Publish listing after payment confirmation
    pub async fn process_listing_fee_payment(
        &self,
        asset_id: Uuid,
    ) -> Result<Asset, AppError> {
        // Mark fee as paid
        let asset = self.mark_listing_fee_paid(asset_id).await?;

        // If asset is verified, publish it immediately
        if asset.is_ready_for_publication() {
            self.publish_asset(asset_id).await
        } else {
            tracing::info!(
                "Asset {} fee paid but not yet verified. Will publish after verification.",
                asset_id
            );
            Ok(asset)
        }
    }

    /// Get assets awaiting listing fee payment
    pub async fn get_assets_awaiting_fee_payment(&self) -> Result<Vec<Asset>, AppError> {
        self.asset_repo.get_awaiting_fee_payment().await
    }

    /// Get published assets
    pub async fn get_published_assets(
        &self,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Asset>, AppError> {
        self.asset_repo.get_published(limit, offset).await
    }

    /// Search and filter assets
    /// 
    /// Supports:
    /// - Filtering by asset type, verification status, valuation range, location
    /// - Full-text search on title and description
    /// - Pagination with limit and offset
    /// - Sorting by various fields
    /// 
    /// Requirements: Asset discovery
    pub async fn search_assets(
        &self,
        filters: crate::models::asset::AssetFilters,
    ) -> Result<Vec<Asset>, AppError> {
        self.asset_repo.search(filters).await
    }

    /// Count assets matching the given filters
    /// 
    /// Used for pagination to determine total number of results
    pub async fn count_assets(
        &self,
        filters: &crate::models::asset::AssetFilters,
    ) -> Result<i64, AppError> {
        self.asset_repo.count_filtered(filters).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;
    use std::path::PathBuf;
    use tempfile::TempDir;

    fn create_test_service() -> AssetService {
        let pool = sqlx::PgPool::connect_lazy("postgres://localhost/test").unwrap();
        let asset_repo = AssetRepository::new(pool.clone());
        let document_repo = DocumentRepository::new(pool);
        let encryption_service = EncryptionService::new();
        let temp_dir = TempDir::new().unwrap();
        let ipfs_service = IpfsService::new(temp_dir.path().to_path_buf());
        
        AssetService::new(asset_repo, document_repo, encryption_service, ipfs_service)
    }

    fn create_valid_request() -> CreateAssetRequest {
        CreateAssetRequest {
            asset_type: AssetType::RealEstate,
            title: "Luxury Apartment in Manhattan".to_string(),
            description: "A beautiful 2-bedroom apartment with stunning city views".to_string(),
            valuation: dec!(1000000.00),
            location: Location {
                country: Some("US".to_string()),
                state: Some("NY".to_string()),
                city: Some("New York".to_string()),
            },
            fraction_count: 100,
        }
    }

    #[test]
    fn test_validate_required_fields_success() {
        let service = create_test_service();
        let request = create_valid_request();
        assert!(service.validate_required_fields(&request).is_ok());
    }

    #[test]
    fn test_validate_required_fields_empty_title() {
        let service = create_test_service();
        let mut request = create_valid_request();
        request.title = "".to_string();
        
        let result = service.validate_required_fields(&request);
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::ValidationError(_)));
    }

    #[test]
    fn test_validate_required_fields_whitespace_title() {
        let service = create_test_service();
        let mut request = create_valid_request();
        request.title = "   ".to_string();
        
        let result = service.validate_required_fields(&request);
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::ValidationError(_)));
    }

    #[test]
    fn test_validate_required_fields_empty_description() {
        let service = create_test_service();
        let mut request = create_valid_request();
        request.description = "".to_string();
        
        let result = service.validate_required_fields(&request);
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::ValidationError(_)));
    }

    #[test]
    fn test_validate_required_fields_missing_country() {
        let service = create_test_service();
        let mut request = create_valid_request();
        request.location.country = None;
        
        let result = service.validate_required_fields(&request);
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::ValidationError(_)));
    }

    #[test]
    fn test_validate_required_fields_empty_country() {
        let service = create_test_service();
        let mut request = create_valid_request();
        request.location.country = Some("".to_string());
        
        let result = service.validate_required_fields(&request);
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::ValidationError(_)));
    }

    #[test]
    fn test_validate_fraction_structure_positive() {
        let service = create_test_service();
        assert!(service.validate_fraction_structure(100).is_ok());
        assert!(service.validate_fraction_structure(1000).is_ok());
        assert!(service.validate_fraction_structure(1).is_ok());
    }

    #[test]
    fn test_validate_fraction_structure_zero() {
        let service = create_test_service();
        let result = service.validate_fraction_structure(0);
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::ValidationError(_)));
    }

    #[test]
    fn test_validate_fraction_structure_negative() {
        let service = create_test_service();
        let result = service.validate_fraction_structure(-10);
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::ValidationError(_)));
    }

    #[test]
    fn test_validate_file_format_pdf() {
        let service = create_test_service();
        assert!(service.validate_file_format("document.pdf").is_ok());
        assert!(service.validate_file_format("document.PDF").is_ok());
    }

    #[test]
    fn test_validate_file_format_docx() {
        let service = create_test_service();
        assert!(service.validate_file_format("document.docx").is_ok());
        assert!(service.validate_file_format("document.DOCX").is_ok());
    }

    #[test]
    fn test_validate_file_format_jpg() {
        let service = create_test_service();
        assert!(service.validate_file_format("image.jpg").is_ok());
        assert!(service.validate_file_format("image.jpeg").is_ok());
        assert!(service.validate_file_format("image.JPG").is_ok());
    }

    #[test]
    fn test_validate_file_format_png() {
        let service = create_test_service();
        assert!(service.validate_file_format("image.png").is_ok());
        assert!(service.validate_file_format("image.PNG").is_ok());
    }

    #[test]
    fn test_validate_file_format_invalid() {
        let service = create_test_service();
        assert!(service.validate_file_format("document.txt").is_err());
        assert!(service.validate_file_format("document.exe").is_err());
        assert!(service.validate_file_format("document.zip").is_err());
    }

    #[test]
    fn test_validate_file_format_no_extension() {
        let service = create_test_service();
        assert!(service.validate_file_format("document").is_err());
    }

    #[test]
    fn test_validate_file_size_valid() {
        let service = create_test_service();
        assert!(service.validate_file_size(1024).is_ok()); // 1KB
        assert!(service.validate_file_size(1024 * 1024).is_ok()); // 1MB
        assert!(service.validate_file_size(5 * 1024 * 1024).is_ok()); // 5MB
        assert!(service.validate_file_size(10 * 1024 * 1024).is_ok()); // 10MB (max)
    }

    #[test]
    fn test_validate_file_size_zero() {
        let service = create_test_service();
        let result = service.validate_file_size(0);
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::ValidationError(_)));
    }

    #[test]
    fn test_validate_file_size_too_large() {
        let service = create_test_service();
        let result = service.validate_file_size(11 * 1024 * 1024); // 11MB
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::ValidationError(_)));
    }

    #[test]
    fn test_get_file_type() {
        let service = create_test_service();
        assert_eq!(service.get_file_type("doc.pdf").unwrap(), "PDF");
        assert_eq!(service.get_file_type("doc.docx").unwrap(), "DOCX");
        assert_eq!(service.get_file_type("img.jpg").unwrap(), "JPG");
        assert_eq!(service.get_file_type("img.jpeg").unwrap(), "JPG");
        assert_eq!(service.get_file_type("img.png").unwrap(), "PNG");
    }

    #[test]
    fn test_get_file_type_invalid() {
        let service = create_test_service();
        assert!(service.get_file_type("doc.txt").is_err());
        assert!(service.get_file_type("noextension").is_err());
    }

    #[test]
    fn test_calculate_listing_fee() {
        let fee_schedule = ListingFeeSchedule::default();
        
        // Test tier 1: $50,000 at 1.0% = $500
        let fee = fee_schedule.calculate_fee(dec!(50000)).unwrap();
        assert_eq!(fee, dec!(500.00));
        
        // Test tier 2: $500,000 at 0.75% = $3,750
        let fee = fee_schedule.calculate_fee(dec!(500000)).unwrap();
        assert_eq!(fee, dec!(3750.00));
        
        // Test tier 3: $5,000,000 at 0.5% = $25,000
        let fee = fee_schedule.calculate_fee(dec!(5000000)).unwrap();
        assert_eq!(fee, dec!(25000.00));
        
        // Test tier 4: $20,000,000 at 0.25% = $50,000
        let fee = fee_schedule.calculate_fee(dec!(20000000)).unwrap();
        assert_eq!(fee, dec!(50000.00));
    }

    #[test]
    fn test_calculate_listing_fee_zero_valuation() {
        let fee_schedule = ListingFeeSchedule::default();
        let result = fee_schedule.calculate_fee(dec!(0));
        assert!(result.is_err());
    }

    #[test]
    fn test_calculate_listing_fee_negative_valuation() {
        let fee_schedule = ListingFeeSchedule::default();
        let result = fee_schedule.calculate_fee(dec!(-1000));
        assert!(result.is_err());
    }

    #[test]
    fn test_get_listing_fee_payment() {
        let fee_schedule = ListingFeeSchedule::default();
        let asset_id = uuid::Uuid::new_v4();
        
        let payment = ListingFeePayment::new(asset_id, dec!(100000), &fee_schedule).unwrap();
        
        assert_eq!(payment.asset_id, asset_id);
        assert_eq!(payment.valuation, dec!(100000));
        assert_eq!(payment.fee_amount, dec!(750.00));
        assert_eq!(payment.fee_percentage, dec!(0.75));
        assert!(payment.payment_required);
    }
}
