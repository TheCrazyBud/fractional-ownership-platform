use crate::error::AppError;
use crate::middleware::auth::ClaimsExt;
use crate::models::booking::{CancelBookingRequest, CreateBookingRequest, GetAllocationRequest};
use crate::services::booking::BookingService;
use actix_web::{delete, get, post, web, HttpRequest, HttpResponse};
use uuid::Uuid;

/// Create a new usage booking
/// POST /api/assets/:id/bookings
/// Requirements: 7.1, 7.2, 7.3
#[post("/api/assets/{asset_id}/bookings")]
pub async fn create_booking(
    req: HttpRequest,
    asset_id: web::Path<Uuid>,
    request: web::Json<CreateBookingRequest>,
    booking_service: web::Data<BookingService>,
) -> Result<HttpResponse, AppError> {
    // Get claims from request (set by auth middleware)
    let claims = req
        .claims()
        .ok_or_else(|| AppError::Unauthorized("Authentication required".to_string()))?;

    let mut booking_request = request.into_inner();
    booking_request.asset_id = *asset_id;

    let user_id = uuid::Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::InternalError("Invalid user ID in claims".to_string()))?;

    let response = booking_service
        .create_booking(user_id, &claims.wallet_address, booking_request)
        .await?;

    Ok(HttpResponse::Created().json(response))
}

/// Get a booking by ID
/// GET /api/bookings/:id
#[get("/api/bookings/{booking_id}")]
pub async fn get_booking(
    _req: HttpRequest,
    booking_id: web::Path<Uuid>,
    booking_service: web::Data<BookingService>,
) -> Result<HttpResponse, AppError> {
    let booking = booking_service.get_booking(*booking_id).await?;
    Ok(HttpResponse::Ok().json(booking))
}

/// Get all bookings for an asset
/// GET /api/assets/:id/bookings
#[get("/api/assets/{asset_id}/bookings")]
pub async fn get_asset_bookings(
    _req: HttpRequest,
    asset_id: web::Path<Uuid>,
    booking_service: web::Data<BookingService>,
) -> Result<HttpResponse, AppError> {
    let bookings = booking_service.get_bookings_by_asset(*asset_id).await?;
    Ok(HttpResponse::Ok().json(bookings))
}

/// Get all bookings for the authenticated user
/// GET /api/users/me/bookings
#[get("/api/users/me/bookings")]
pub async fn get_user_bookings(
    req: HttpRequest,
    booking_service: web::Data<BookingService>,
) -> Result<HttpResponse, AppError> {
    let claims = req
        .claims()
        .ok_or_else(|| AppError::Unauthorized("Authentication required".to_string()))?;

    let user_id = uuid::Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::InternalError("Invalid user ID in claims".to_string()))?;

    let bookings = booking_service.get_bookings_by_user(user_id).await?;
    Ok(HttpResponse::Ok().json(bookings))
}

/// Cancel a booking
/// DELETE /api/bookings/:id
/// Requirements: 7.8
#[delete("/api/bookings/{booking_id}")]
pub async fn cancel_booking(
    req: HttpRequest,
    booking_id: web::Path<Uuid>,
    request: web::Json<CancelBookingRequest>,
    booking_service: web::Data<BookingService>,
) -> Result<HttpResponse, AppError> {
    let claims = req
        .claims()
        .ok_or_else(|| AppError::Unauthorized("Authentication required".to_string()))?;

    let user_id = uuid::Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::InternalError("Invalid user ID in claims".to_string()))?;

    let response = booking_service
        .cancel_booking(*booking_id, user_id, request.reason.clone())
        .await?;

    Ok(HttpResponse::Ok().json(response))
}

/// Get upcoming bookings for an asset
/// GET /api/assets/:id/bookings/upcoming
#[get("/api/assets/{asset_id}/bookings/upcoming")]
pub async fn get_upcoming_bookings(
    _req: HttpRequest,
    asset_id: web::Path<Uuid>,
    booking_service: web::Data<BookingService>,
) -> Result<HttpResponse, AppError> {
    let bookings = booking_service
        .get_upcoming_bookings(*asset_id, 10)
        .await?;
    Ok(HttpResponse::Ok().json(bookings))
}

/// Get active bookings for an asset
/// GET /api/assets/:id/bookings/active
#[get("/api/assets/{asset_id}/bookings/active")]
pub async fn get_active_bookings(
    _req: HttpRequest,
    asset_id: web::Path<Uuid>,
    booking_service: web::Data<BookingService>,
) -> Result<HttpResponse, AppError> {
    let bookings = booking_service.get_active_bookings(*asset_id).await?;
    Ok(HttpResponse::Ok().json(bookings))
}

/// Get usage day allocation for authenticated user
/// GET /api/assets/:id/allocations/:year
/// Requirement 7.6: Calculate annual usage days per co-owner
#[get("/api/assets/{asset_id}/allocations/{year}")]
pub async fn get_user_allocation(
    req: HttpRequest,
    path: web::Path<(Uuid, i32)>,
    booking_service: web::Data<BookingService>,
) -> Result<HttpResponse, AppError> {
    let claims = req
        .claims()
        .ok_or_else(|| AppError::Unauthorized("Authentication required".to_string()))?;

    let user_id = uuid::Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::InternalError("Invalid user ID in claims".to_string()))?;

    let (asset_id, year) = path.into_inner();

    let request = GetAllocationRequest { asset_id, year };

    let response = booking_service
        .get_allocation(user_id, &claims.wallet_address, request)
        .await?;

    Ok(HttpResponse::Ok().json(response))
}

/// Get allocation summary for an asset
/// GET /api/assets/:id/allocations/:year/summary
/// Requirement 7.6: Track used vs available days
#[get("/api/assets/{asset_id}/allocations/{year}/summary")]
pub async fn get_asset_allocation_summary(
    _req: HttpRequest,
    path: web::Path<(Uuid, i32)>,
    booking_service: web::Data<BookingService>,
) -> Result<HttpResponse, AppError> {
    let (asset_id, year) = path.into_inner();

    let summary = booking_service
        .get_allocation_summary(asset_id, year)
        .await?;

    Ok(HttpResponse::Ok().json(summary))
}

/// Configure booking routes
pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(create_booking)
        .service(get_booking)
        .service(get_asset_bookings)
        .service(get_user_bookings)
        .service(cancel_booking)
        .service(get_upcoming_bookings)
        .service(get_active_bookings)
        .service(get_user_allocation)
        .service(get_asset_allocation_summary);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_handler_configuration() {
        // Placeholder test to ensure module compiles
    }
}
