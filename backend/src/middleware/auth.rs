use crate::models::auth::Claims;
use crate::services::auth::AuthService;
use actix_web::{
    dev::{forward_ready, Service, ServiceRequest, ServiceResponse, Transform},
    Error, HttpMessage,
};
use futures_util::future::LocalBoxFuture;
use std::future::{ready, Ready};
use std::rc::Rc;

/// Authentication middleware that validates JWT tokens
pub struct AuthMiddleware;

impl<S, B> Transform<S, ServiceRequest> for AuthMiddleware
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type InitError = ();
    type Transform = AuthMiddlewareService<S>;
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(AuthMiddlewareService {
            service: Rc::new(service),
        }))
    }
}

pub struct AuthMiddlewareService<S> {
    service: Rc<S>,
}

impl<S, B> Service<ServiceRequest> for AuthMiddlewareService<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    forward_ready!(service);

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let service = self.service.clone();

        Box::pin(async move {
            // Extract Authorization header
            let auth_header = req
                .headers()
                .get("Authorization")
                .and_then(|h| h.to_str().ok());

            if let Some(auth_header) = auth_header {
                // Check if it's a Bearer token
                if let Some(token) = auth_header.strip_prefix("Bearer ") {
                    // Get AuthService from app data
                    if let Some(auth_service) = req.app_data::<actix_web::web::Data<AuthService>>()
                    {
                        // Verify token
                        match auth_service.verify_token(token) {
                            Ok(claims) => {
                                // Store claims in request extensions for handlers to access
                                req.extensions_mut().insert(claims);

                                // Call the next service
                                return service.call(req).await;
                            }
                            Err(e) => {
                                return Err(actix_web::error::ErrorUnauthorized(e.to_string()));
                            }
                        }
                    }
                }
            }

            // No valid token found
            Err(actix_web::error::ErrorUnauthorized(
                "Missing or invalid authorization token",
            ))
        })
    }
}

/// Extension trait to extract claims from request
pub trait ClaimsExt {
    fn claims(&self) -> Option<Claims>;
}

impl ClaimsExt for actix_web::HttpRequest {
    fn claims(&self) -> Option<Claims> {
        self.extensions().get::<Claims>().cloned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bearer_token_extraction() {
        let auth_header = "Bearer eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9";
        let token = auth_header.strip_prefix("Bearer ");
        assert_eq!(
            token,
            Some("eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9")
        );
    }

    #[test]
    fn test_invalid_bearer_token() {
        let auth_header = "Basic dXNlcjpwYXNz";
        let token = auth_header.strip_prefix("Bearer ");
        assert_eq!(token, None);
    }
}
