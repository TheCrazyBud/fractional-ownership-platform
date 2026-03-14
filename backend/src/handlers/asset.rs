use crate::error::AppError;
use crate::middleware::auth::ClaimsExt;
use crate::models::asset::{Asset, AssetType, CreateAssetRequest, Location, VerificationStatus};
use crate::models::document::DocumentResponse;
use crate::services::asset::AssetService;
use actix_multipart::Multipart;
use actix_web::{web, HttpRequest, HttpResponse, Responder};
use futures_util::StreamExt;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Response for asset creation and retrieval
#[derive(Debug, Serialize, Deserialize)]
pub struct AssetResponse {
    pub id: String,
    pub asset_type: String,
    pub title: String,
    pub description: Option<String>,
    pub valuation: String,
    pub location: LocationResponse,
    pub fraction_count: i32,
    pub available_fractions: i32,
    pub ownership_contract_address: Option<String>,
    pub ownership_chain: Option<String>,
    pub spv_entity_id: Option<String>,
    pub verification_status: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LocationResponse {
    pub country: Option<String>,
    pub state: Option<String>,
    pub city: Option<String>,
}

impl From<Asset> for AssetResponse {
    fn from(asset: Asset) -> Self {
        Self {
            id: asset.id.to_string(),
            asset_type: asset.asset_type.to_string(),
            title: asset.title,
            description: asset.description,
            valuation: asset.valuation.to_string(),
            location: LocationResponse {
                country: asset.location_country,
                state: asset.location_state,
                city: asset.location_city,
            },
            fraction_count: asset.fraction_count,
            available_fractions: asset.available_fractions,
            ownership_contract_address: asset.ownership_contract_address,
            ownership_chain: asset.ownership_chain,
            spv_entity_id: asset.spv_entity_id,
            verification_status: asset.verification_status.to_string(),
            created_at: asset.created_at.to_rfc3339(),
            updated_at: asset.updated_at.to_rfc3339(),
        }
    }
}

/// POST /api/assets
/// 
/// Create a new asset listing (authenticated users only)
/// 
/// Validates:
/// - Required fields are present and non-empty (Requirement 1.1)
/// - Fraction structure sums to 100% (Requirement 1.3)
/// - Valuation is positive
/// - Location information is provided
/// 
/// Request body:
/// ```json
/// {
///   "asset_type": "REAL_ESTATE",
///   "title": "Luxury Apartment in Manhattan",
///   "description": "A beautiful 2-bedroom apartment with stunning city views",
///   "valuation": "1000000.00",
///   "location": {
///     "country": "US",
///     "state": "NY",
///     "city": "New York"
///   },
///   "fraction_count": 100
/// }
/// ```
/// 
/// Response:
/// - 201 Created: Asset successfully created with PENDING verification status
/// - 400 Bad Request: Validation error (missing fields, invalid fraction count, etc.)
/// - 401 Unauthorized: Authentication required
pub async fn create_asset(
    req: HttpRequest,
    asset_service: web::Data<AssetService>,
    request: web::Json<CreateAssetRequest>,
) -> Result<impl Responder, AppError> {
    // Verify user is authenticated
    let _claims = req.claims().ok_or_else(|| {
        AppError::Unauthorized("Authentication required to create asset listings".to_string())
    })?;

    // Create asset listing
    let asset = asset_service
        .create_asset_listing(request.into_inner())
        .await?;

    let response = AssetResponse::from(asset);

    Ok(HttpResponse::Created().json(response))
}

/// GET /api/assets/:id
/// 
/// Get asset details by ID (public endpoint)
/// 
/// Response:
/// - 200 OK: Asset details
/// - 404 Not Found: Asset does not exist
pub async fn get_asset(
    asset_service: web::Data<AssetService>,
    asset_id: web::Path<Uuid>,
) -> Result<impl Responder, AppError> {
    let asset = asset_service.get_asset(asset_id.into_inner()).await?;
    let response = AssetResponse::from(asset);

    Ok(HttpResponse::Ok().json(response))
}

/// Query parameters for asset search
#[derive(Debug, Deserialize)]
pub struct AssetSearchQuery {
    pub asset_type: Option<String>,
    pub verification_status: Option<String>,
    pub min_valuation: Option<String>,
    pub max_valuation: Option<String>,
    pub location_country: Option<String>,
    pub location_state: Option<String>,
    pub location_city: Option<String>,
    pub has_available_fractions: Option<bool>,
    pub published_only: Option<bool>,
    pub search: Option<String>,
    pub sort_by: Option<String>,
    pub sort_order: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

/// Response for asset search with pagination metadata
#[derive(Debug, Serialize)]
pub struct AssetSearchResponse {
    pub assets: Vec<AssetResponse>,
    pub pagination: PaginationMetadata,
}

#[derive(Debug, Serialize)]
pub struct PaginationMetadata {
    pub total: i64,
    pub limit: i64,
    pub offset: i64,
    pub has_more: bool,
}

/// GET /api/assets
/// 
/// Search and filter assets (public endpoint)
/// 
/// Query parameters:
/// - asset_type: Filter by asset type (REAL_ESTATE, VEHICLE, MACHINERY, ART, BUSINESS, DIGITAL)
/// - verification_status: Filter by verification status (PENDING, IN_PROGRESS, VERIFIED, REJECTED)
/// - min_valuation: Minimum asset valuation
/// - max_valuation: Maximum asset valuation
/// - location_country: Filter by country code (e.g., "US")
/// - location_state: Filter by state/province
/// - location_city: Filter by city
/// - has_available_fractions: Filter assets with available fractions (true/false)
/// - published_only: Show only published assets (default: true)
/// - search: Full-text search on title and description
/// - sort_by: Sort field (created_at, updated_at, published_at, valuation, title, available_fractions)
/// - sort_order: Sort order (asc, desc)
/// - limit: Number of results per page (default: 20, max: 100)
/// - offset: Number of results to skip (default: 0)
/// 
/// Response:
/// - 200 OK: List of assets matching filters with pagination metadata
/// - 400 Bad Request: Invalid query parameters
/// 
/// Example:
/// GET /api/assets?asset_type=REAL_ESTATE&location_country=US&min_valuation=100000&max_valuation=5000000&search=luxury&sort_by=valuation&sort_order=desc&limit=20&offset=0
pub async fn search_assets(
    asset_service: web::Data<AssetService>,
    query: web::Query<AssetSearchQuery>,
) -> Result<impl Responder, AppError> {
    use crate::models::asset::{AssetFilters, AssetSortField, AssetType, SortOrder, VerificationStatus};
    use rust_decimal::Decimal;
    use std::str::FromStr;

    // Parse asset type
    let asset_type = if let Some(ref type_str) = query.asset_type {
        Some(match type_str.to_uppercase().as_str() {
            "REAL_ESTATE" => AssetType::RealEstate,
            "VEHICLE" => AssetType::Vehicle,
            "MACHINERY" => AssetType::Machinery,
            "ART" => AssetType::Art,
            "BUSINESS" => AssetType::Business,
            "DIGITAL" => AssetType::Digital,
            _ => return Err(AppError::ValidationError(format!("Invalid asset_type: {}", type_str))),
        })
    } else {
        None
    };

    // Parse verification status
    let verification_status = if let Some(ref status_str) = query.verification_status {
        Some(match status_str.to_uppercase().as_str() {
            "PENDING" => VerificationStatus::Pending,
            "IN_PROGRESS" => VerificationStatus::InProgress,
            "VERIFIED" => VerificationStatus::Verified,
            "REJECTED" => VerificationStatus::Rejected,
            _ => return Err(AppError::ValidationError(format!("Invalid verification_status: {}", status_str))),
        })
    } else {
        None
    };

    // Parse min valuation
    let min_valuation = if let Some(ref val_str) = query.min_valuation {
        Some(Decimal::from_str(val_str).map_err(|_| {
            AppError::ValidationError(format!("Invalid min_valuation: {}", val_str))
        })?)
    } else {
        None
    };

    // Parse max valuation
    let max_valuation = if let Some(ref val_str) = query.max_valuation {
        Some(Decimal::from_str(val_str).map_err(|_| {
            AppError::ValidationError(format!("Invalid max_valuation: {}", val_str))
        })?)
    } else {
        None
    };

    // Parse sort field
    let sort_by = if let Some(ref sort_str) = query.sort_by {
        Some(match sort_str.to_lowercase().as_str() {
            "created_at" => AssetSortField::CreatedAt,
            "updated_at" => AssetSortField::UpdatedAt,
            "published_at" => AssetSortField::PublishedAt,
            "valuation" => AssetSortField::Valuation,
            "title" => AssetSortField::Title,
            "available_fractions" => AssetSortField::AvailableFractions,
            _ => return Err(AppError::ValidationError(format!("Invalid sort_by: {}", sort_str))),
        })
    } else {
        None
    };

    // Parse sort order
    let sort_order = if let Some(ref order_str) = query.sort_order {
        Some(match order_str.to_lowercase().as_str() {
            "asc" => SortOrder::Asc,
            "desc" => SortOrder::Desc,
            _ => return Err(AppError::ValidationError(format!("Invalid sort_order: {}", order_str))),
        })
    } else {
        None
    };

    // Validate and cap limit
    let limit = query.limit.unwrap_or(20).min(100).max(1);
    let offset = query.offset.unwrap_or(0).max(0);

    // Build filters
    let filters = AssetFilters {
        asset_type,
        verification_status,
        min_valuation,
        max_valuation,
        location_country: query.location_country.clone(),
        location_state: query.location_state.clone(),
        location_city: query.location_city.clone(),
        has_available_fractions: query.has_available_fractions,
        published_only: query.published_only.or(Some(true)), // Default to published only
        search_query: query.search.clone(),
        sort_by,
        sort_order,
        limit: Some(limit),
        offset: Some(offset),
    };

    // Get total count for pagination
    let total = asset_service.count_assets(&filters).await?;

    // Search assets
    let assets = asset_service.search_assets(filters).await?;

    // Convert to response format
    let asset_responses: Vec<AssetResponse> = assets
        .into_iter()
        .map(AssetResponse::from)
        .collect();

    // Build pagination metadata
    let has_more = offset + limit < total;
    let pagination = PaginationMetadata {
        total,
        limit,
        offset,
        has_more,
    };

    let response = AssetSearchResponse {
        assets: asset_responses,
        pagination,
    };

    Ok(HttpResponse::Ok().json(response))
}

/// POST /api/assets/:id/documents
/// 
/// Upload a document for an asset (authenticated users only)
/// 
/// Validates:
/// - File format is allowed (PDF, DOCX, JPG, PNG) (Requirement 1.2)
/// - File size is within limits (max 10MB)
/// - User is authenticated
/// 
/// Process:
/// 1. Validate file format and size
/// 2. Encrypt document using AES-256-GCM
/// 3. Upload encrypted document to IPFS
/// 4. Store document metadata in database
/// 
/// Request: multipart/form-data with file field
/// 
/// Response:
/// - 201 Created: Document successfully uploaded
/// - 400 Bad Request: Invalid file format or size
/// - 401 Unauthorized: Authentication required
/// - 404 Not Found: Asset does not exist
/// 
/// Requirements 1.2: Platform SHALL verify file formats and store securely with encryption
pub async fn upload_document(
    req: HttpRequest,
    asset_service: web::Data<AssetService>,
    asset_id: web::Path<Uuid>,
    mut payload: Multipart,
) -> Result<impl Responder, AppError> {
    // Verify user is authenticated
    let _claims = req.claims().ok_or_else(|| {
        AppError::Unauthorized("Authentication required to upload documents".to_string())
    })?;

    let asset_id = asset_id.into_inner();

    // Process multipart form data
    let mut filename: Option<String> = None;
    let mut file_data: Vec<u8> = Vec::new();

    while let Some(field) = payload.next().await {
        let mut field = field.map_err(|e| {
            AppError::ValidationError(format!("Failed to read multipart field: {}", e))
        })?;

        let content_disposition = field.content_disposition();
        
        // Get field name
        let field_name = content_disposition
            .get_name()
            .ok_or_else(|| AppError::ValidationError("Missing field name".to_string()))?;

        if field_name == "file" {
            // Get filename from content disposition
            filename = content_disposition
                .get_filename()
                .map(|s| s.to_string());

            // Read file data
            while let Some(chunk) = field.next().await {
                let chunk = chunk.map_err(|e| {
                    AppError::ValidationError(format!("Failed to read file chunk: {}", e))
                })?;
                file_data.extend_from_slice(&chunk);
            }
        }
    }

    // Validate we received a file
    let filename = filename.ok_or_else(|| {
        AppError::ValidationError("No file provided in request".to_string())
    })?;

    if file_data.is_empty() {
        return Err(AppError::ValidationError("File is empty".to_string()));
    }

    // Upload document
    let document = asset_service
        .upload_document(asset_id, &filename, &file_data)
        .await?;

    let response = DocumentResponse::from(document);

    Ok(HttpResponse::Created().json(response))
}

/// GET /api/assets/:id/documents
/// 
/// Get all documents for an asset (public endpoint)
/// 
/// Response:
/// - 200 OK: List of documents
/// - 404 Not Found: Asset does not exist
pub async fn get_asset_documents(
    asset_service: web::Data<AssetService>,
    asset_id: web::Path<Uuid>,
) -> Result<impl Responder, AppError> {
    let documents = asset_service
        .get_asset_documents(asset_id.into_inner())
        .await?;

    let responses: Vec<DocumentResponse> = documents
        .into_iter()
        .map(DocumentResponse::from)
        .collect();

    Ok(HttpResponse::Ok().json(responses))
}

/// Configure asset routes
pub fn configure(cfg: &mut web::ServiceConfig) {
    use crate::middleware::auth::AuthMiddleware;

    cfg.service(
        web::scope("/api/assets")
            // Protected routes (require authentication)
            .service(
                web::resource("")
                    .wrap(AuthMiddleware)
                    .route(web::post().to(create_asset))
            )
            .service(
                web::resource("/{id}/documents")
                    .wrap(AuthMiddleware)
                    .route(web::post().to(upload_document))
            )
            // Public routes
            .route("", web::get().to(search_assets))
            .route("/{id}", web::get().to(get_asset))
            .route("/{id}/documents", web::get().to(get_asset_documents)),
    );
}
