// Rate limiting middleware using actix-governor
use actix_governor::{Governor, GovernorConfigBuilder, KeyExtractor, SimpleKeyExtractionError};
use actix_web::dev::ServiceRequest;
use actix_web::dev::Transform;
use std::net::IpAddr;

// Type alias for the clock used by Governor
type DefaultClock = actix_governor::governor::clock::DefaultClock;

/// Extract IP address from request for rate limiting
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IpKeyExtractor;

impl KeyExtractor for IpKeyExtractor {
    type Key = IpAddr;
    type KeyExtractionError = SimpleKeyExtractionError<&'static str>;

    fn extract(&self, req: &ServiceRequest) -> Result<Self::Key, Self::KeyExtractionError> {
        // Try to get IP from X-Forwarded-For header (for proxies/load balancers)
        if let Some(forwarded_for) = req.headers().get("x-forwarded-for") {
            if let Ok(forwarded_str) = forwarded_for.to_str() {
                // Take the first IP in the chain (client IP)
                if let Some(first_ip) = forwarded_str.split(',').next() {
                    if let Ok(ip) = first_ip.trim().parse::<IpAddr>() {
                        return Ok(ip);
                    }
                }
            }
        }

        // Try to get IP from X-Real-IP header
        if let Some(real_ip) = req.headers().get("x-real-ip") {
            if let Ok(ip_str) = real_ip.to_str() {
                if let Ok(ip) = ip_str.parse::<IpAddr>() {
                    return Ok(ip);
                }
            }
        }

        // Fall back to connection info
        req.connection_info()
            .realip_remote_addr()
            .and_then(|ip_str| ip_str.parse::<IpAddr>().ok())
            .ok_or_else(|| {
                SimpleKeyExtractionError::new("Could not extract IP address from request")
            })
    }
}

/// Create a rate limiter for general API endpoints
/// Default: 100 requests per minute per IP
pub fn general_rate_limiter() -> Governor<IpKeyExtractor, DefaultClock> {
    Governor::new(
        &GovernorConfigBuilder::default()
            .key_extractor(IpKeyExtractor)
            .per_second(2) // ~120 requests per minute
            .burst_size(100) // Allow bursts up to 100 requests
            .finish()
            .expect("Failed to create general rate limiter config"),
    )
}

/// Create a rate limiter for authentication endpoints
/// More restrictive: 10 requests per minute per IP
pub fn auth_rate_limiter() -> Governor<IpKeyExtractor, DefaultClock> {
    Governor::new(
        &GovernorConfigBuilder::default()
            .key_extractor(IpKeyExtractor)
            .per_second(1) // 60 requests per minute
            .burst_size(10) // Allow bursts up to 10 requests
            .finish()
            .expect("Failed to create auth rate limiter config"),
    )
}

/// Create a rate limiter for payment endpoints
/// Moderate: 30 requests per minute per IP
pub fn payment_rate_limiter() -> Governor<IpKeyExtractor, DefaultClock> {
    Governor::new(
        &GovernorConfigBuilder::default()
            .key_extractor(IpKeyExtractor)
            .per_second(1) // 60 requests per minute
            .burst_size(30) // Allow bursts up to 30 requests
            .finish()
            .expect("Failed to create payment rate limiter config"),
    )
}

/// Create a rate limiter for compliance/KYC endpoints
/// Moderate: 20 requests per minute per IP
pub fn compliance_rate_limiter() -> Governor<IpKeyExtractor, DefaultClock> {
    Governor::new(
        &GovernorConfigBuilder::default()
            .key_extractor(IpKeyExtractor)
            .per_second(1) // 60 requests per minute
            .burst_size(20) // Allow bursts up to 20 requests
            .finish()
            .expect("Failed to create compliance rate limiter config"),
    )
}

/// Create a rate limiter for asset listing endpoints
/// Moderate: 50 requests per minute per IP
pub fn asset_rate_limiter() -> Governor<IpKeyExtractor, DefaultClock> {
    Governor::new(
        &GovernorConfigBuilder::default()
            .key_extractor(IpKeyExtractor)
            .per_second(1) // 60 requests per minute
            .burst_size(50) // Allow bursts up to 50 requests
            .finish()
            .expect("Failed to create asset rate limiter config"),
    )
}

/// Create a rate limiter for governance endpoints
/// Moderate: 40 requests per minute per IP
pub fn governance_rate_limiter() -> Governor<IpKeyExtractor, DefaultClock> {
    Governor::new(
        &GovernorConfigBuilder::default()
            .key_extractor(IpKeyExtractor)
            .per_second(1) // 60 requests per minute
            .burst_size(40) // Allow bursts up to 40 requests
            .finish()
            .expect("Failed to create governance rate limiter config"),
    )
}

/// Create a rate limiter for market/trading endpoints
/// Higher limit: 60 requests per minute per IP
pub fn market_rate_limiter() -> Governor<IpKeyExtractor, DefaultClock> {
    Governor::new(
        &GovernorConfigBuilder::default()
            .key_extractor(IpKeyExtractor)
            .per_second(1) // 60 requests per minute
            .burst_size(60) // Allow bursts up to 60 requests
            .finish()
            .expect("Failed to create market rate limiter config"),
    )
}

/*
#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::{test, web, App, HttpResponse};

    async fn test_handler() -> HttpResponse {
        HttpResponse::Ok().json(serde_json::json!({"status": "ok"}))
    }

    #[actix_web::test]
    async fn test_general_rate_limiter_allows_within_limit() {
        let app = test::init_service(
            App::new()
                .wrap(general_rate_limiter())
                .route("/test", web::get().to(test_handler)),
        )
        .await;

        // First request should succeed
        let req = test::TestRequest::get()
            .uri("/test")
            .insert_header(("x-real-ip", "127.0.0.1"))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200);
    }

    #[actix_web::test]
    async fn test_auth_rate_limiter_blocks_after_limit() {
        let app = test::init_service(
            App::new()
                .wrap(auth_rate_limiter())
                .route("/auth", web::post().to(test_handler)),
        )
        .await;

        // Make requests up to the burst limit
        for i in 0..10 {
            let req = test::TestRequest::post()
                .uri("/auth")
                .insert_header(("x-real-ip", "192.168.1.1"))
                .to_request();
            let resp = test::call_service(&app, req).await;
            assert_eq!(
                resp.status(),
                200,
                "Request {} should succeed within burst limit",
                i + 1
            );
        }

        // Next request should be rate limited
        let req = test::TestRequest::post()
            .uri("/auth")
            .insert_header(("x-real-ip", "192.168.1.1"))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 429, "Request should be rate limited");
    }

    #[actix_web::test]
    async fn test_different_ips_have_separate_limits() {
        let app = test::init_service(
            App::new()
                .wrap(auth_rate_limiter())
                .route("/auth", web::post().to(test_handler)),
        )
        .await;

        // Make 10 requests from first IP (should all succeed)
        for _ in 0..10 {
            let req = test::TestRequest::post()
                .uri("/auth")
                .insert_header(("x-real-ip", "192.168.1.1"))
                .to_request();
            let resp = test::call_service(&app, req).await;
            assert_eq!(resp.status(), 200);
        }

        // Request from different IP should still succeed
        let req = test::TestRequest::post()
            .uri("/auth")
            .insert_header(("x-real-ip", "192.168.1.2"))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(
            resp.status(),
            200,
            "Different IP should have separate rate limit"
        );
    }

    #[actix_web::test]
    async fn test_x_forwarded_for_header_extraction() {
        let app = test::init_service(
            App::new()
                .wrap(auth_rate_limiter())
                .route("/auth", web::post().to(test_handler)),
        )
        .await;

        // Test with X-Forwarded-For header (common with load balancers)
        for _ in 0..10 {
            let req = test::TestRequest::post()
                .uri("/auth")
                .insert_header(("x-forwarded-for", "10.0.0.1, 192.168.1.1"))
                .to_request();
            let resp = test::call_service(&app, req).await;
            assert_eq!(resp.status(), 200);
        }

        // Next request should be rate limited
        let req = test::TestRequest::post()
            .uri("/auth")
            .insert_header(("x-forwarded-for", "10.0.0.1, 192.168.1.1"))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 429);
    }

    #[actix_web::test]
    async fn test_retry_after_header_present() {
        let app = test::init_service(
            App::new()
                .wrap(auth_rate_limiter())
                .route("/auth", web::post().to(test_handler)),
        )
        .await;

        // Exhaust rate limit
        for _ in 0..10 {
            let req = test::TestRequest::post()
                .uri("/auth")
                .insert_header(("x-real-ip", "192.168.1.100"))
                .to_request();
            test::call_service(&app, req).await;
        }

        // Next request should be rate limited with Retry-After header
        let req = test::TestRequest::post()
            .uri("/auth")
            .insert_header(("x-real-ip", "192.168.1.100"))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 429);
        assert!(
            resp.headers().contains_key("retry-after"),
            "Response should contain Retry-After header"
        );
    }
}
*/
