use crate::error::AppError;
use crate::middleware::auth::ClaimsExt;
use crate::models::spv::{CreateSpvRequest, Spv, SpvEntityType, SpvStatus, UpdateSpvRequest};
use crate::services::spv::SpvService;
use actix_web::{web, HttpRequest, HttpResponse, Responder};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Response for SPV creation and retrieval
#[derive(Debug, Serialize, Deserialize)]
pub struct SpvResponse {
    pub id: String,
    pub asset_id: String,
    pub entity_name: String,
    pub entity_type: String,
    pub jurisdiction: String,
    pub registration_number: Option<String>,
    pub legal_address: Option<String>,
    pub formation_date: Option<String>,
    pub status: String,
    pub provider_id: Option<String>,
    pub provider_reference: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl From<Spv> for SpvResponse {
    fn from(spv: Spv) -> Self {
        Self {
            id: spv.id.to_string(),
            asset_id: spv.asset_id.to_string(),
            entity_name: spv.entity_name,
            entity_type: spv.entity_type.to_string(),
            jurisdiction: spv.jurisdiction,
            registration_number: spv.registration_number,
            legal_address: spv.legal_address,
            formation_date: spv.formation_date.map(|d| d.to_rfc3339()),
            status: spv.status.to_string(),
            provider_id: spv.provider_id,
            provider_reference: spv.provider_reference,
            created_at: spv.created_at.to_rfc3339(),
            updated_at: spv.updated_at.to_rfc3339(),
        }
    }
}

/// POST /api/spvs
/// 
/// Create a new SPV entity for an asset (authenticated users only)
/// 
/// Requirements 1.5: Platform SHALL create an SPV legal structure mapped to the Asset
/// 
/// Process:
/// 1. Validate asset exists
/// 2. Check if SPV already exists for asset
/// 3. Create SPV entity in database
/// 4. Submit formation request to legal service provider
/// 5. Update SPV with provider details
/// 6. Link SPV to asset
/// 
/// Request body:
/// ```json
/// {
///   "asset_id": "123e4567-e89b-12d3-a456-426614174000",
///   "entity_name": "Property SPV LLC",
///   "entity_type": "LLC",
///   "jurisdiction": "Delaware",
///   "legal_address": "123 Main St, Wilmington, DE 19801"
/// }
/// ```
/// 
/// Response:
/// - 201 Created: SPV successfully created
/// - 400 Bad Request: Validation error (asset not found, SPV already exists, etc.)
/// - 401 Unauthorized: Authentication required
pub async fn create_spv(
    req: HttpRequest,
    spv_service: web::Data<SpvService>,
    request: web::Json<CreateSpvRequest>,
) -> Result<impl Responder, AppError> {
    // Verify user is authenticated
    let _claims = req.claims().ok_or_else(|| {
        AppError::Unauthorized("Authentication required".to_string())
    })?;

    // Create SPV
    let spv = spv_service.create_spv(request.into_inner()).await?;

    // Convert to response
    let response = SpvResponse::from(spv);

    Ok(HttpResponse::Created().json(response))
}

/// GET /api/spvs/{spv_id}
/// 
/// Get SPV by ID
/// 
/// Response:
/// - 200 OK: SPV details
/// - 404 Not Found: SPV not found
pub async fn get_spv(
    spv_service: web::Data<SpvService>,
    path: web::Path<Uuid>,
) -> Result<impl Responder, AppError> {
    let spv_id = path.into_inner();
    let spv = spv_service.get_spv(spv_id).await?;
    let response = SpvResponse::from(spv);
    Ok(HttpResponse::Ok().json(response))
}

/// GET /api/assets/{asset_id}/spv
/// 
/// Get SPV for an asset
/// 
/// Response:
/// - 200 OK: SPV details
/// - 404 Not Found: SPV not found for asset
pub async fn get_spv_by_asset(
    spv_service: web::Data<SpvService>,
    path: web::Path<Uuid>,
) -> Result<impl Responder, AppError> {
    let asset_id = path.into_inner();
    let spv = spv_service.get_spv_by_asset(asset_id).await?;
    
    match spv {
        Some(spv) => {
            let response = SpvResponse::from(spv);
            Ok(HttpResponse::Ok().json(response))
        }
        None => Err(AppError::NotFound(format!(
            "No SPV found for asset {}",
            asset_id
        ))),
    }
}

/// PATCH /api/spvs/{spv_id}
/// 
/// Update SPV entity (authenticated users only)
/// 
/// Request body:
/// ```json
/// {
///   "entity_name": "Updated SPV LLC",
///   "registration_number": "12345678",
///   "legal_address": "456 New St, Wilmington, DE 19801",
///   "status": "ACTIVE"
/// }
/// ```
/// 
/// Response:
/// - 200 OK: SPV successfully updated
/// - 400 Bad Request: Validation error
/// - 401 Unauthorized: Authentication required
/// - 404 Not Found: SPV not found
pub async fn update_spv(
    req: HttpRequest,
    spv_service: web::Data<SpvService>,
    path: web::Path<Uuid>,
    request: web::Json<UpdateSpvRequest>,
) -> Result<impl Responder, AppError> {
    // Verify user is authenticated
    let _claims = req.claims().ok_or_else(|| {
        AppError::Unauthorized("Authentication required".to_string())
    })?;

    let spv_id = path.into_inner();
    let spv = spv_service.update_spv(spv_id, request.into_inner()).await?;
    let response = SpvResponse::from(spv);
    Ok(HttpResponse::Ok().json(response))
}

/// POST /api/spvs/{spv_id}/check-status
/// 
/// Check SPV formation status with legal service provider (authenticated users only)
/// 
/// Response:
/// - 200 OK: SPV status updated from provider
/// - 400 Bad Request: Provider not configured or SPV has no provider reference
/// - 401 Unauthorized: Authentication required
/// - 404 Not Found: SPV not found
pub async fn check_formation_status(
    req: HttpRequest,
    spv_service: web::Data<SpvService>,
    path: web::Path<Uuid>,
) -> Result<impl Responder, AppError> {
    // Verify user is authenticated
    let _claims = req.claims().ok_or_else(|| {
        AppError::Unauthorized("Authentication required".to_string())
    })?;

    let spv_id = path.into_inner();
    let spv = spv_service.check_formation_status(spv_id).await?;
    let response = SpvResponse::from(spv);
    Ok(HttpResponse::Ok().json(response))
}

/// GET /api/spvs
/// 
/// List all SPVs with pagination
/// 
/// Query parameters:
/// - limit: Maximum number of results (default: 50)
/// - offset: Number of results to skip (default: 0)
/// 
/// Response:
/// - 200 OK: List of SPVs
pub async fn list_spvs(
    spv_service: web::Data<SpvService>,
    query: web::Query<PaginationQuery>,
) -> Result<impl Responder, AppError> {
    let limit = query.limit.unwrap_or(50);
    let offset = query.offset.unwrap_or(0);
    
    let spvs = spv_service.list_spvs(limit, offset).await?;
    let responses: Vec<SpvResponse> = spvs.into_iter().map(SpvResponse::from).collect();
    
    Ok(HttpResponse::Ok().json(responses))
}

/// GET /api/spvs/status/{status}
/// 
/// List SPVs by status
/// 
/// Response:
/// - 200 OK: List of SPVs with the specified status
pub async fn list_spvs_by_status(
    spv_service: web::Data<SpvService>,
    path: web::Path<String>,
) -> Result<impl Responder, AppError> {
    let status_str = path.into_inner();
    
    // Parse status string
    let status = match status_str.to_uppercase().as_str() {
        "PENDING" => SpvStatus::Pending,
        "IN_FORMATION" => SpvStatus::InFormation,
        "ACTIVE" => SpvStatus::Active,
        "SUSPENDED" => SpvStatus::Suspended,
        "DISSOLVED" => SpvStatus::Dissolved,
        _ => {
            return Err(AppError::ValidationError(format!(
                "Invalid status: {}. Valid values: PENDING, IN_FORMATION, ACTIVE, SUSPENDED, DISSOLVED",
                status_str
            )));
        }
    };
    
    let spvs = spv_service.list_spvs_by_status(status).await?;
    let responses: Vec<SpvResponse> = spvs.into_iter().map(SpvResponse::from).collect();
    
    Ok(HttpResponse::Ok().json(responses))
}

#[derive(Debug, Deserialize)]
pub struct PaginationQuery {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

/// Configure SPV routes
pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api")
            .route("/spvs", web::post().to(create_spv))
            .route("/spvs", web::get().to(list_spvs))
            .route("/spvs/{spv_id}", web::get().to(get_spv))
            .route("/spvs/{spv_id}", web::patch().to(update_spv))
            .route("/spvs/{spv_id}/check-status", web::post().to(check_formation_status))
            .route("/spvs/status/{status}", web::get().to(list_spvs_by_status))
            .route("/assets/{asset_id}/spv", web::get().to(get_spv_by_asset)),
    );
}
