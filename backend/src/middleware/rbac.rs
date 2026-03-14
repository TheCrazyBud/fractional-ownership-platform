// Role-Based Access Control (RBAC) middleware
use actix_web::{
    body::EitherBody,
    dev::{forward_ready, Service, ServiceRequest, ServiceResponse, Transform},
    Error, HttpMessage, HttpResponse,
};
use futures_util::future::LocalBoxFuture;
use std::{
    collections::HashSet,
    future::{ready, Ready},
    rc::Rc,
};

use crate::models::auth::Claims;

/// User roles in the system
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Role {
    /// Regular user - can view and purchase assets
    User,
    /// Asset owner - can list assets
    AssetOwner,
    /// Platform administrator - full access
    Admin,
    /// Compliance officer - can review KYC/AML
    ComplianceOfficer,
    /// Auditor - read-only access to all data
    Auditor,
}

impl Role {
    /// Parse role from string
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "user" => Some(Role::User),
            "asset_owner" => Some(Role::AssetOwner),
            "admin" => Some(Role::Admin),
            "compliance_officer" => Some(Role::ComplianceOfficer),
            "auditor" => Some(Role::Auditor),
            _ => None,
        }
    }

    /// Convert role to string
    pub fn as_str(&self) -> &'static str {
        match self {
            Role::User => "user",
            Role::AssetOwner => "asset_owner",
            Role::Admin => "admin",
            Role::ComplianceOfficer => "compliance_officer",
            Role::Auditor => "auditor",
        }
    }
}

/// RBAC middleware that checks if user has required roles
pub struct RequireRole {
    required_roles: HashSet<Role>,
}

impl RequireRole {
    /// Create middleware that requires any of the specified roles
    pub fn any_of(roles: Vec<Role>) -> Self {
        Self {
            required_roles: roles.into_iter().collect(),
        }
    }

    /// Create middleware that requires admin role
    pub fn admin() -> Self {
        Self::any_of(vec![Role::Admin])
    }

    /// Create middleware that requires asset owner or admin role
    pub fn asset_owner() -> Self {
        Self::any_of(vec![Role::AssetOwner, Role::Admin])
    }

    /// Create middleware that requires compliance officer or admin role
    pub fn compliance_officer() -> Self {
        Self::any_of(vec![Role::ComplianceOfficer, Role::Admin])
    }

    /// Create middleware that requires auditor, compliance officer, or admin role
    pub fn auditor() -> Self {
        Self::any_of(vec![Role::Auditor, Role::ComplianceOfficer, Role::Admin])
    }
}

impl<S, B> Transform<S, ServiceRequest> for RequireRole
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<EitherBody<B>>;
    type Error = Error;
    type InitError = ();
    type Transform = RequireRoleMiddleware<S>;
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(RequireRoleMiddleware {
            service: Rc::new(service),
            required_roles: self.required_roles.clone(),
        }))
    }
}

pub struct RequireRoleMiddleware<S> {
    service: Rc<S>,
    required_roles: HashSet<Role>,
}

impl<S, B> Service<ServiceRequest> for RequireRoleMiddleware<S>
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
        let required_roles = self.required_roles.clone();

        Box::pin(async move {
            // Get claims from request extensions (set by AuthMiddleware)
            let claims = req.extensions().get::<Claims>().cloned();

            if let Some(claims) = claims {
                // Get user roles from claims
                let user_roles = get_user_roles(&claims);

                // Check if user has any of the required roles
                let has_required_role = required_roles
                    .iter()
                    .any(|required_role| user_roles.contains(required_role));

                if has_required_role {
                    // User has required role, proceed
                    return service.call(req).await.map(|res| res.map_into_left_body());
                } else {
                    // User doesn't have required role
                    let resp = HttpResponse::Forbidden()
                        .json(serde_json::json!({
                            "error": "Insufficient permissions",
                            "required_roles": required_roles
                                .iter()
                                .map(|r| r.as_str())
                                .collect::<Vec<_>>()
                        }));
                    return Ok(req.into_response(resp).map_into_right_body());
                }
            }

            // No claims found (user not authenticated)
            let resp = HttpResponse::Unauthorized()
                .json(serde_json::json!({
                    "error": "Authentication required"
                }));
            Ok(req.into_response(resp).map_into_right_body())
        })
    }
}

/// Get user roles from claims
/// 
/// In a real implementation, this would query the database or cache
/// For now, we'll use a simple role assignment based on email domain
fn get_user_roles(claims: &Claims) -> HashSet<Role> {
    let mut roles = HashSet::new();

    // All authenticated users have User role
    roles.insert(Role::User);

    // Check for admin role (example: admin@platform.com)
    if claims.email.ends_with("@admin.platform.com") {
        roles.insert(Role::Admin);
    }

    // Check for compliance officer role
    if claims.email.ends_with("@compliance.platform.com") {
        roles.insert(Role::ComplianceOfficer);
    }

    // Check for auditor role
    if claims.email.ends_with("@audit.platform.com") {
        roles.insert(Role::Auditor);
    }

    // In production, roles should be stored in database and cached
    // Example query:
    // SELECT role FROM user_roles WHERE user_id = claims.sub

    roles
}

/// Extension trait to check user roles in handlers
pub trait RoleExt {
    fn has_role(&self, role: Role) -> bool;
    fn has_any_role(&self, roles: &[Role]) -> bool;
    fn is_admin(&self) -> bool;
}

impl RoleExt for actix_web::HttpRequest {
    fn has_role(&self, role: Role) -> bool {
        if let Some(claims) = self.extensions().get::<Claims>() {
            let user_roles = get_user_roles(claims);
            user_roles.contains(&role)
        } else {
            false
        }
    }

    fn has_any_role(&self, roles: &[Role]) -> bool {
        if let Some(claims) = self.extensions().get::<Claims>() {
            let user_roles = get_user_roles(claims);
            roles.iter().any(|role| user_roles.contains(role))
        } else {
            false
        }
    }

    fn is_admin(&self) -> bool {
        self.has_role(Role::Admin)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::auth::Claims;
    use actix_web::{test, web, App, HttpResponse};

    async fn test_handler() -> HttpResponse {
        HttpResponse::Ok().json(serde_json::json!({"status": "ok"}))
    }

    fn create_claims(email: &str) -> Claims {
        Claims {
            sub: "550e8400-e29b-41d4-a716-446655440000".to_string(),
            email: email.to_string(),
            wallet_address: "DYw8jCTfwHNRJhhmFcbXvVDTqWMEVFBX6ZKUmG5CNSKK".to_string(),
            iat: 1234567890,
            exp: 1234567890 + 3600,
        }
    }

    #[actix_web::test]
    async fn test_admin_role_allows_access() {
        let app = test::init_service(
            App::new()
                .route(
                    "/admin",
                    web::get()
                        .to(test_handler)
                        .wrap(RequireRole::admin()),
                ),
        )
        .await;

        let claims = create_claims("admin@admin.platform.com");
        let req = test::TestRequest::get()
            .uri("/admin")
            .insert_header(("content-type", "application/json"))
            .to_request();

        // Manually insert claims into extensions
        req.extensions_mut().insert(claims);

        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200);
    }

    #[actix_web::test]
    async fn test_non_admin_role_denies_access() {
        let app = test::init_service(
            App::new()
                .route(
                    "/admin",
                    web::get()
                        .to(test_handler)
                        .wrap(RequireRole::admin()),
                ),
        )
        .await;

        let claims = create_claims("user@example.com");
        let req = test::TestRequest::get()
            .uri("/admin")
            .insert_header(("content-type", "application/json"))
            .to_request();

        req.extensions_mut().insert(claims);

        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 403);
    }

    #[actix_web::test]
    async fn test_no_claims_returns_unauthorized() {
        let app = test::init_service(
            App::new()
                .route(
                    "/admin",
                    web::get()
                        .to(test_handler)
                        .wrap(RequireRole::admin()),
                ),
        )
        .await;

        let req = test::TestRequest::get()
            .uri("/admin")
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 401);
    }

    #[actix_web::test]
    async fn test_any_of_roles_allows_multiple_roles() {
        let app = test::init_service(
            App::new()
                .route(
                    "/compliance",
                    web::get()
                        .to(test_handler)
                        .wrap(RequireRole::any_of(vec![
                            Role::ComplianceOfficer,
                            Role::Admin,
                        ])),
                ),
        )
        .await;

        // Test with compliance officer
        let claims = create_claims("officer@compliance.platform.com");
        let req = test::TestRequest::get()
            .uri("/compliance")
            .to_request();
        req.extensions_mut().insert(claims);
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200);

        // Test with admin
        let claims = create_claims("admin@admin.platform.com");
        let req = test::TestRequest::get()
            .uri("/compliance")
            .to_request();
        req.extensions_mut().insert(claims);
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200);
    }

    #[actix_web::test]
    async fn test_role_from_str() {
        assert_eq!(Role::from_str("user"), Some(Role::User));
        assert_eq!(Role::from_str("admin"), Some(Role::Admin));
        assert_eq!(Role::from_str("asset_owner"), Some(Role::AssetOwner));
        assert_eq!(Role::from_str("compliance_officer"), Some(Role::ComplianceOfficer));
        assert_eq!(Role::from_str("auditor"), Some(Role::Auditor));
        assert_eq!(Role::from_str("invalid"), None);
    }

    #[actix_web::test]
    async fn test_role_as_str() {
        assert_eq!(Role::User.as_str(), "user");
        assert_eq!(Role::Admin.as_str(), "admin");
        assert_eq!(Role::AssetOwner.as_str(), "asset_owner");
        assert_eq!(Role::ComplianceOfficer.as_str(), "compliance_officer");
        assert_eq!(Role::Auditor.as_str(), "auditor");
    }

    #[actix_web::test]
    async fn test_get_user_roles() {
        let claims = create_claims("user@example.com");
        let roles = get_user_roles(&claims);
        assert!(roles.contains(&Role::User));
        assert!(!roles.contains(&Role::Admin));

        let claims = create_claims("admin@admin.platform.com");
        let roles = get_user_roles(&claims);
        assert!(roles.contains(&Role::User));
        assert!(roles.contains(&Role::Admin));

        let claims = create_claims("officer@compliance.platform.com");
        let roles = get_user_roles(&claims);
        assert!(roles.contains(&Role::User));
        assert!(roles.contains(&Role::ComplianceOfficer));
    }
}
