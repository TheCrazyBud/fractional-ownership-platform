// Input validation and sanitization middleware
use actix_web::{
    body::EitherBody,
    dev::{forward_ready, Service, ServiceRequest, ServiceResponse, Transform},
    Error, HttpResponse,
};
use futures_util::future::LocalBoxFuture;
use regex::Regex;
use serde_json::Value;
use std::{
    future::{ready, Ready},
    rc::Rc,
};

/// Middleware for input validation and sanitization
pub struct InputValidation {
    /// Maximum allowed JSON payload size (in bytes)
    max_json_size: usize,
    /// Whether to sanitize HTML/script tags
    sanitize_html: bool,
    /// Whether to validate SQL injection patterns
    check_sql_injection: bool,
}

impl Default for InputValidation {
    fn default() -> Self {
        Self {
            max_json_size: 1024 * 1024, // 1MB
            sanitize_html: true,
            check_sql_injection: true,
        }
    }
}

impl InputValidation {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn max_json_size(mut self, size: usize) -> Self {
        self.max_json_size = size;
        self
    }

    pub fn sanitize_html(mut self, enable: bool) -> Self {
        self.sanitize_html = enable;
        self
    }

    pub fn check_sql_injection(mut self, enable: bool) -> Self {
        self.check_sql_injection = enable;
        self
    }
}

impl<S, B> Transform<S, ServiceRequest> for InputValidation
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<EitherBody<B>>;
    type Error = Error;
    type InitError = ();
    type Transform = InputValidationMiddleware<S>;
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(InputValidationMiddleware {
            service: Rc::new(service),
            max_json_size: self.max_json_size,
            sanitize_html: self.sanitize_html,
            check_sql_injection: self.check_sql_injection,
        }))
    }
}

pub struct InputValidationMiddleware<S> {
    service: Rc<S>,
    max_json_size: usize,
    sanitize_html: bool,
    check_sql_injection: bool,
}

impl<S, B> Service<ServiceRequest> for InputValidationMiddleware<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<EitherBody<B>>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    forward_ready!(service);

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let service = self.service.clone();
        let sanitize_html = self.sanitize_html;
        let check_sql_injection = self.check_sql_injection;

        Box::pin(async move {
            // Validate query parameters
            let query_string = req.query_string();
            if !query_string.is_empty() {
                if let Err(e) = validate_query_string(query_string, sanitize_html, check_sql_injection) {
                    let resp = HttpResponse::BadRequest()
                        .json(serde_json::json!({
                            "error": "Invalid query parameters",
                            "details": e
                        }));
                    return Ok(req.into_response(resp).map_into_right_body());
                }
            }

            // Validate path parameters
            let path = req.path();
            if let Err(e) = validate_path(path) {
                let resp = HttpResponse::BadRequest()
                    .json(serde_json::json!({
                        "error": "Invalid path",
                        "details": e
                    }));
                return Ok(req.into_response(resp).map_into_right_body());
            }

            // Continue with the request
            service.call(req).await.map(|res| res.map_into_left_body())
        })
    }
}

/// Validate query string for malicious patterns
fn validate_query_string(query: &str, sanitize_html: bool, check_sql: bool) -> Result<(), String> {
    if sanitize_html && contains_html_tags(query) {
        return Err("Query parameters contain HTML/script tags".to_string());
    }

    if check_sql && contains_sql_injection(query) {
        return Err("Query parameters contain potential SQL injection".to_string());
    }

    Ok(())
}

/// Validate path for directory traversal and other attacks
fn validate_path(path: &str) -> Result<(), String> {
    // Check for directory traversal
    if path.contains("..") || path.contains("./") || path.contains("\\") {
        return Err("Path contains directory traversal attempt".to_string());
    }

    // Check for null bytes
    if path.contains('\0') {
        return Err("Path contains null bytes".to_string());
    }

    Ok(())
}

/// Check if string contains HTML/script tags
fn contains_html_tags(input: &str) -> bool {
    lazy_static::lazy_static! {
        static ref HTML_REGEX: Regex = Regex::new(
            r"(?i)<\s*(script|iframe|object|embed|applet|meta|link|style|img|svg|form|input|button)[^>]*>"
        ).unwrap();
    }
    HTML_REGEX.is_match(input)
}

/// Check if string contains SQL injection patterns
fn contains_sql_injection(input: &str) -> bool {
    lazy_static::lazy_static! {
        static ref SQL_REGEX: Regex = Regex::new(
            r"(?i)(union\s+select|insert\s+into|delete\s+from|drop\s+table|update\s+\w+\s+set|exec\s*\(|execute\s*\(|--|\bor\b\s+\d+\s*=\s*\d+|\band\b\s+\d+\s*=\s*\d+)"
        ).unwrap();
    }
    SQL_REGEX.is_match(input)
}

/// Sanitize a string value by removing/escaping dangerous characters
pub fn sanitize_string(input: &str) -> String {
    // Remove HTML tags
    let without_html = strip_html_tags(input);
    
    // Escape special characters
    without_html
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#x27;")
        .replace('&', "&amp;")
}

/// Strip HTML tags from string
fn strip_html_tags(input: &str) -> String {
    lazy_static::lazy_static! {
        static ref TAG_REGEX: Regex = Regex::new(r"<[^>]*>").unwrap();
    }
    TAG_REGEX.replace_all(input, "").to_string()
}

/// Sanitize JSON value recursively
pub fn sanitize_json_value(value: &mut Value) {
    match value {
        Value::String(s) => {
            *s = sanitize_string(s);
        }
        Value::Array(arr) => {
            for item in arr.iter_mut() {
                sanitize_json_value(item);
            }
        }
        Value::Object(obj) => {
            for (_, v) in obj.iter_mut() {
                sanitize_json_value(v);
            }
        }
        _ => {}
    }
}

/// Validate email format
pub fn validate_email(email: &str) -> Result<(), String> {
    lazy_static::lazy_static! {
        static ref EMAIL_REGEX: Regex = Regex::new(
            r"^[a-zA-Z0-9.!#$%&'*+/=?^_`{|}~-]+@[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?(?:\.[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?)*$"
        ).unwrap();
    }
    
    if !EMAIL_REGEX.is_match(email) {
        return Err("Invalid email format".to_string());
    }
    
    if email.len() > 254 {
        return Err("Email too long".to_string());
    }
    
    Ok(())
}

/// Validate wallet address format (basic check)
pub fn validate_wallet_address(address: &str, chain: &str) -> Result<(), String> {
    match chain.to_lowercase().as_str() {
        "solana" => {
            // Solana addresses are base58 encoded, 32-44 characters
            if address.len() < 32 || address.len() > 44 {
                return Err("Invalid Solana address length".to_string());
            }
            // Check if it's valid base58
            if bs58::decode(address).into_vec().is_err() {
                return Err("Invalid Solana address format".to_string());
            }
        }
        "ethereum" => {
            // Ethereum addresses are 42 characters (0x + 40 hex chars)
            if !address.starts_with("0x") || address.len() != 42 {
                return Err("Invalid Ethereum address format".to_string());
            }
            // Check if it's valid hex
            if hex::decode(&address[2..]).is_err() {
                return Err("Invalid Ethereum address hex".to_string());
            }
        }
        "bitcoin" => {
            // Bitcoin addresses vary in length (26-35 characters typically)
            if address.len() < 26 || address.len() > 62 {
                return Err("Invalid Bitcoin address length".to_string());
            }
            // Basic format check (starts with 1, 3, or bc1)
            if !address.starts_with('1') && !address.starts_with('3') && !address.starts_with("bc1") {
                return Err("Invalid Bitcoin address format".to_string());
            }
        }
        _ => return Err(format!("Unsupported chain: {}", chain)),
    }
    
    Ok(())
}

/// Validate UUID format
pub fn validate_uuid(uuid_str: &str) -> Result<(), String> {
    uuid::Uuid::parse_str(uuid_str)
        .map(|_| ())
        .map_err(|_| "Invalid UUID format".to_string())
}

/// Validate numeric range
pub fn validate_numeric_range<T: PartialOrd + std::fmt::Display>(
    value: T,
    min: T,
    max: T,
    field_name: &str,
) -> Result<(), String> {
    if value < min || value > max {
        return Err(format!(
            "{} must be between {} and {}",
            field_name, min, max
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::{test, web, App, HttpResponse};

    async fn test_handler() -> HttpResponse {
        HttpResponse::Ok().json(serde_json::json!({"status": "ok"}))
    }

    #[actix_web::test]
    async fn test_contains_html_tags() {
        assert!(contains_html_tags("<script>alert('xss')</script>"));
        assert!(contains_html_tags("<img src=x onerror=alert(1)>"));
        assert!(contains_html_tags("<iframe src='evil.com'></iframe>"));
        assert!(!contains_html_tags("normal text"));
        assert!(!contains_html_tags("email@example.com"));
    }

    #[actix_web::test]
    async fn test_contains_sql_injection() {
        assert!(contains_sql_injection("1' OR '1'='1"));
        assert!(contains_sql_injection("'; DROP TABLE users--"));
        assert!(contains_sql_injection("UNION SELECT * FROM passwords"));
        assert!(!contains_sql_injection("normal query text"));
        assert!(!contains_sql_injection("user@example.com"));
    }

    #[actix_web::test]
    async fn test_sanitize_string() {
        assert_eq!(
            sanitize_string("<script>alert('xss')</script>"),
            "alert('xss')"
        );
        assert_eq!(sanitize_string("normal text"), "normal text");
        assert_eq!(
            sanitize_string("<b>bold</b> text"),
            "bold text"
        );
    }

    #[actix_web::test]
    async fn test_validate_email() {
        assert!(validate_email("user@example.com").is_ok());
        assert!(validate_email("test.user+tag@example.co.uk").is_ok());
        assert!(validate_email("invalid.email").is_err());
        assert!(validate_email("@example.com").is_err());
        assert!(validate_email("user@").is_err());
    }

    #[actix_web::test]
    async fn test_validate_wallet_address() {
        // Solana address (base58)
        assert!(validate_wallet_address(
            "DYw8jCTfwHNRJhhmFcbXvVDTqWMEVFBX6ZKUmG5CNSKK",
            "solana"
        )
        .is_ok());

        // Ethereum address
        assert!(validate_wallet_address(
            "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb",
            "ethereum"
        )
        .is_err()); // Invalid length

        assert!(validate_wallet_address(
            "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEbC",
            "ethereum"
        )
        .is_ok());

        // Bitcoin address
        assert!(validate_wallet_address(
            "1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa",
            "bitcoin"
        )
        .is_ok());

        assert!(validate_wallet_address("bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq", "bitcoin").is_ok());
    }

    #[actix_web::test]
    async fn test_validate_uuid() {
        assert!(validate_uuid("550e8400-e29b-41d4-a716-446655440000").is_ok());
        assert!(validate_uuid("invalid-uuid").is_err());
        assert!(validate_uuid("").is_err());
    }

    #[actix_web::test]
    async fn test_validate_numeric_range() {
        assert!(validate_numeric_range(50, 0, 100, "value").is_ok());
        assert!(validate_numeric_range(0, 0, 100, "value").is_ok());
        assert!(validate_numeric_range(100, 0, 100, "value").is_ok());
        assert!(validate_numeric_range(-1, 0, 100, "value").is_err());
        assert!(validate_numeric_range(101, 0, 100, "value").is_err());
    }

    #[actix_web::test]
    async fn test_validate_path() {
        assert!(validate_path("/api/users/123").is_ok());
        assert!(validate_path("/api/assets").is_ok());
        assert!(validate_path("/api/../etc/passwd").is_err());
        assert!(validate_path("/api/./secret").is_err());
        assert!(validate_path("/api\\windows\\system32").is_err());
    }

    #[actix_web::test]
    async fn test_middleware_blocks_xss_in_query() {
        let app = test::init_service(
            App::new()
                .wrap(InputValidation::new())
                .route("/test", web::get().to(test_handler)),
        )
        .await;

        let req = test::TestRequest::get()
            .uri("/test?name=<script>alert('xss')</script>")
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 400);
    }

    #[actix_web::test]
    async fn test_middleware_blocks_sql_injection_in_query() {
        let app = test::init_service(
            App::new()
                .wrap(InputValidation::new())
                .route("/test", web::get().to(test_handler)),
        )
        .await;

        let req = test::TestRequest::get()
            .uri("/test?id=1' OR '1'='1")
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 400);
    }

    #[actix_web::test]
    async fn test_middleware_blocks_directory_traversal() {
        let app = test::init_service(
            App::new()
                .wrap(InputValidation::new())
                .route("/test/{path}", web::get().to(test_handler)),
        )
        .await;

        let req = test::TestRequest::get()
            .uri("/test/../etc/passwd")
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 400);
    }

    #[actix_web::test]
    async fn test_middleware_allows_valid_requests() {
        let app = test::init_service(
            App::new()
                .wrap(InputValidation::new())
                .route("/test", web::get().to(test_handler)),
        )
        .await;

        let req = test::TestRequest::get()
            .uri("/test?name=john&age=30")
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200);
    }
}
