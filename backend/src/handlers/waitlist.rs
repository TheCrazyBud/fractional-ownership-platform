use crate::error::AppError;
use crate::models::waitlist::{CreateWaitlistRequest, WaitlistEntry, WaitlistResponse, WaitlistAnalytics};
use crate::services::waitlist::WaitlistService;
use actix_web::{web, HttpRequest, HttpResponse, Responder};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Response for waitlist entry
#[derive(Debug, Serialize, Deserialize)]
pub struct WaitlistEntryResponse {
    pub id: String,
    pub email: String,
    pub full_name: String,
    pub investor_type: String,
    pub interests: Vec<String>,
    pub status: String,
    pub created_at: String,
}

impl From<WaitlistEntry> for WaitlistEntryResponse {
    fn from(entry: WaitlistEntry) -> Self {
        Self {
            id: entry.id.to_string(),
            email: entry.email,
            full_name: entry.full_name,
            investor_type: entry.investor_type,
            interests: entry.interests,
            status: entry.status,
            created_at: entry.created_at.to_rfc3339(),
        }
    }
}

/// POST /api/waitlist/register
/// 
/// Register a new waitlist entry from the landing page.
/// Captures email, name, investor type, interests, and marketing attribution data.
/// 
/// Request body:
/// ```json
/// {
///   "email": "investor@example.com",
///   "full_name": "John Doe",
///   "investor_type": "individual",
///   "interests": ["real-estate", "yachts"],
///   "referral_source": "Google",
///   "utm_params": {
///     "source": "google",
///     "medium": "cpc",
///     "campaign": "launch"
///   }
/// }
/// ```
pub async fn register(
    waitlist_service: web::Data<WaitlistService>,
    request: web::Json<CreateWaitlistRequest>,
    http_request: HttpRequest,
) -> Result<impl Responder, AppError> {
    // Extract IP address
    let ip_address = http_request
        .connection_info()
        .realip_remote_addr()
        .map(|s| s.to_string());

    // Extract user agent
    let user_agent = http_request
        .headers()
        .get("user-agent")
        .and_then(|h| h.to_str().ok())
        .map(|s| s.to_string());

    let response = waitlist_service
        .register(request.into_inner(), ip_address, user_agent)
        .await?;

    Ok(HttpResponse::Created().json(response))
}

/// GET /api/waitlist/entries
/// 
/// List all waitlist entries with pagination (admin only)
/// 
/// Query parameters:
/// - limit: Number of entries per page (default: 50, max: 100)
/// - offset: Number of entries to skip (default: 0)
/// - status: Filter by status (optional)
pub async fn list_entries(
    waitlist_service: web::Data<WaitlistService>,
    query: web::Query<ListEntriesQuery>,
) -> Result<impl Responder, AppError> {
    let entries = if let Some(ref status) = query.status {
        waitlist_service
            .list_by_status(status, query.limit, query.offset)
            .await?
    } else {
        waitlist_service.list(query.limit, query.offset).await?
    };

    let response: Vec<WaitlistEntryResponse> = entries
        .into_iter()
        .map(WaitlistEntryResponse::from)
        .collect();

    Ok(HttpResponse::Ok().json(response))
}

#[derive(Debug, Deserialize)]
pub struct ListEntriesQuery {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
    pub status: Option<String>,
}

/// GET /api/waitlist/analytics
/// 
/// Get waitlist analytics and statistics (admin only)
/// 
/// Returns:
/// - Total signups
/// - Signups by date (last 30 days)
/// - Signups by source
/// - Signups by investor type
/// - Conversion rate
/// - Top interests
pub async fn get_analytics(
    waitlist_service: web::Data<WaitlistService>,
) -> Result<impl Responder, AppError> {
    let analytics = waitlist_service.get_analytics().await?;
    Ok(HttpResponse::Ok().json(analytics))
}

/// GET /api/waitlist/count
/// 
/// Get total count of waitlist entries
pub async fn get_count(
    waitlist_service: web::Data<WaitlistService>,
) -> Result<impl Responder, AppError> {
    let count = waitlist_service.count().await?;
    
    #[derive(Serialize)]
    struct CountResponse {
        count: i64,
    }
    
    Ok(HttpResponse::Ok().json(CountResponse { count }))
}

/// PUT /api/waitlist/entries/:id/status
/// 
/// Update waitlist entry status (admin only)
/// 
/// Request body:
/// ```json
/// {
///   "status": "confirmed"
/// }
/// ```
/// 
/// Valid statuses: pending, confirmed, invited, converted
pub async fn update_status(
    waitlist_service: web::Data<WaitlistService>,
    entry_id: web::Path<Uuid>,
    request: web::Json<UpdateStatusRequest>,
) -> Result<impl Responder, AppError> {
    let entry = waitlist_service
        .update_status(entry_id.into_inner(), &request.status)
        .await?;

    let response = WaitlistEntryResponse::from(entry);
    Ok(HttpResponse::Ok().json(response))
}

#[derive(Debug, Deserialize)]
pub struct UpdateStatusRequest {
    pub status: String,
}

/// GET /api/waitlist/entries/:email
/// 
/// Get waitlist entry by email
pub async fn get_by_email(
    waitlist_service: web::Data<WaitlistService>,
    email: web::Path<String>,
) -> Result<impl Responder, AppError> {
    let entry = waitlist_service
        .get_by_email(&email.into_inner())
        .await?
        .ok_or_else(|| AppError::NotFound("Waitlist entry not found".to_string()))?;

    let response = WaitlistEntryResponse::from(entry);
    Ok(HttpResponse::Ok().json(response))
}

/// Configure waitlist routes
pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/waitlist")
            .route("/register", web::post().to(register))
            .route("/entries", web::get().to(list_entries))
            .route("/analytics", web::get().to(get_analytics))
            .route("/count", web::get().to(get_count))
            .route("/entries/{id}/status", web::put().to(update_status))
            .route("/entries/{email}", web::get().to(get_by_email)),
    );
}
