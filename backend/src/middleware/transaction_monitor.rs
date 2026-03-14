use crate::error::AppError;
use crate::services::anomaly_detection::AnomalyDetectionService;
use crate::services::risk_scoring::RiskScoringService;
use actix_web::{
    dev::{forward_ready, Service, ServiceRequest, ServiceResponse, Transform},
    Error, HttpMessage,
};
use chrono::Utc;
use futures_util::future::LocalBoxFuture;
use rust_decimal::Decimal;
use std::future::{ready, Ready};
use std::rc::Rc;
use uuid::Uuid;

/// Middleware for real-time transaction monitoring
pub struct TransactionMonitor {
    anomaly_service: Rc<AnomalyDetectionService>,
    risk_service: Rc<RiskScoringService>,
}

impl TransactionMonitor {
    pub fn new(
        anomaly_service: AnomalyDetectionService,
        risk_service: RiskScoringService,
    ) -> Self {
        Self {
            anomaly_service: Rc::new(anomaly_service),
            risk_service: Rc::new(risk_service),
        }
    }
}

impl<S, B> Transform<S, ServiceRequest> for TransactionMonitor
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type InitError = ();
    type Transform = TransactionMonitorMiddleware<S>;
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(TransactionMonitorMiddleware {
            service: Rc::new(service),
            anomaly_service: self.anomaly_service.clone(),
            risk_service: self.risk_service.clone(),
        }))
    }
}

pub struct TransactionMonitorMiddleware<S> {
    service: Rc<S>,
    anomaly_service: Rc<AnomalyDetectionService>,
    risk_service: Rc<RiskScoringService>,
}

impl<S, B> Service<ServiceRequest> for TransactionMonitorMiddleware<S>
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
        let anomaly_service = self.anomaly_service.clone();
        let risk_service = self.risk_service.clone();

        Box::pin(async move {
            // Check if this is a transaction endpoint
            let path = req.path();
            let is_transaction = path.contains("/payment") || 
                                path.contains("/market/buy") || 
                                path.contains("/market/sell");

            if is_transaction {
                // Extract user_id from request extensions (set by auth middleware)
                if let Some(user_id) = req.extensions().get::<Uuid>().copied() {
                    // Check user's risk level before processing
                    match risk_service.should_block_user(user_id).await {
                        Ok(should_block) => {
                            if should_block {
                                return Err(actix_web::error::ErrorForbidden(
                                    "Transaction blocked due to high risk level"
                                ));
                            }
                        }
                        Err(e) => {
                            // Log error but don't block transaction
                            eprintln!("Error checking user risk: {:?}", e);
                            // Continue processing - don't block on error
                        }
                    }
                }
            }

            // Process the request
            let res = service.call(req).await?;

            Ok(res)
        })
    }
}

/// Helper function to monitor a transaction after it's created
pub async fn monitor_transaction(
    anomaly_service: &AnomalyDetectionService,
    risk_service: &RiskScoringService,
    transaction_id: Uuid,
    user_id: Uuid,
    amount: Decimal,
    currency: &str,
) -> Result<(), AppError> {
    // Analyze transaction for anomalies
    let anomalies = anomaly_service.analyze_transaction(
        transaction_id,
        user_id,
        amount,
        currency,
        Utc::now(),
    ).await?;

    // Check if transaction should be blocked
    if anomaly_service.should_block_transaction(user_id, &anomalies).await? {
        return Err(AppError::ValidationError(
            "Transaction blocked due to suspicious activity".to_string()
        ));
    }

    // Update user's risk score if anomalies detected
    if !anomalies.is_empty() {
        risk_service.calculate_risk_score(user_id).await?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_transaction_endpoint_detection() {
        assert!(is_transaction_endpoint("/api/payment/create"));
        assert!(is_transaction_endpoint("/api/market/buy"));
        assert!(is_transaction_endpoint("/api/market/sell"));
        assert!(!is_transaction_endpoint("/api/user/profile"));
    }

    fn is_transaction_endpoint(path: &str) -> bool {
        path.contains("/payment") || 
        path.contains("/market/buy") || 
        path.contains("/market/sell")
    }
}
