use crate::error::AppError;
use crate::services::withdrawal::WithdrawalService;
use crate::services::wallet_whitelisting::WalletWhitelistingService;
use actix_web::{web, HttpResponse};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Create withdrawal request
#[derive(Debug, Deserialize)]
pub struct CreateWithdrawalRequest {
    pub amount: Decimal,
    pub currency: String,
    pub destination_wallet: String,
    pub chain: String,
}

pub async fn create_withdrawal(
    user_id: web::ReqData<Uuid>,
    request: web::Json<CreateWithdrawalRequest>,
    withdrawal_service: web::Data<WithdrawalService>,
) -> Result<HttpResponse, AppError> {
    let withdrawal = withdrawal_service.create_withdrawal_request(
        *user_id,
        request.amount,
        &request.currency,
        &request.destination_wallet,
        &request.chain,
    ).await?;

    Ok(HttpResponse::Ok().json(withdrawal))
}

/// Get user's withdrawal requests
#[derive(Debug, Deserialize)]
pub struct WithdrawalListQuery {
    #[serde(default = "default_limit")]
    limit: i64,
}

fn default_limit() -> i64 {
    50
}

pub async fn get_user_withdrawals(
    user_id: web::ReqData<Uuid>,
    query: web::Query<WithdrawalListQuery>,
    withdrawal_service: web::Data<WithdrawalService>,
) -> Result<HttpResponse, AppError> {
    let withdrawals = withdrawal_service.get_user_withdrawals(*user_id, query.limit).await?;
    Ok(HttpResponse::Ok().json(withdrawals))
}

/// Get withdrawal statistics
pub async fn get_withdrawal_stats(
    user_id: web::ReqData<Uuid>,
    withdrawal_service: web::Data<WithdrawalService>,
) -> Result<HttpResponse, AppError> {
    let stats = withdrawal_service.get_withdrawal_stats(*user_id).await?;
    Ok(HttpResponse::Ok().json(stats))
}

/// Approve withdrawal (admin only)
pub async fn approve_withdrawal(
    withdrawal_id: web::Path<Uuid>,
    withdrawal_service: web::Data<WithdrawalService>,
) -> Result<HttpResponse, AppError> {
    let withdrawal = withdrawal_service.approve_withdrawal(*withdrawal_id).await?;
    Ok(HttpResponse::Ok().json(withdrawal))
}

/// Reject withdrawal (admin only)
#[derive(Debug, Deserialize)]
pub struct RejectWithdrawalRequest {
    pub reason: String,
}

pub async fn reject_withdrawal(
    withdrawal_id: web::Path<Uuid>,
    request: web::Json<RejectWithdrawalRequest>,
    withdrawal_service: web::Data<WithdrawalService>,
) -> Result<HttpResponse, AppError> {
    let withdrawal = withdrawal_service.reject_withdrawal(
        *withdrawal_id,
        &request.reason,
    ).await?;
    Ok(HttpResponse::Ok().json(withdrawal))
}

/// Complete withdrawal (admin only)
#[derive(Debug, Deserialize)]
pub struct CompleteWithdrawalRequest {
    pub transaction_hash: String,
}

pub async fn complete_withdrawal(
    withdrawal_id: web::Path<Uuid>,
    request: web::Json<CompleteWithdrawalRequest>,
    withdrawal_service: web::Data<WithdrawalService>,
) -> Result<HttpResponse, AppError> {
    let withdrawal = withdrawal_service.complete_withdrawal(
        *withdrawal_id,
        &request.transaction_hash,
    ).await?;
    Ok(HttpResponse::Ok().json(withdrawal))
}

/// Add wallet to whitelist
#[derive(Debug, Deserialize)]
pub struct AddWalletRequest {
    pub wallet_address: String,
    pub chain: String,
    pub label: Option<String>,
}

pub async fn add_wallet(
    user_id: web::ReqData<Uuid>,
    request: web::Json<AddWalletRequest>,
    wallet_service: web::Data<WalletWhitelistingService>,
) -> Result<HttpResponse, AppError> {
    let wallet = wallet_service.add_wallet(
        *user_id,
        &request.wallet_address,
        &request.chain,
        request.label.clone(),
    ).await?;

    Ok(HttpResponse::Ok().json(wallet))
}

/// Get user's whitelisted wallets
pub async fn get_user_wallets(
    user_id: web::ReqData<Uuid>,
    wallet_service: web::Data<WalletWhitelistingService>,
) -> Result<HttpResponse, AppError> {
    let wallets = wallet_service.get_user_wallets(*user_id).await?;
    Ok(HttpResponse::Ok().json(wallets))
}

/// Remove wallet from whitelist
pub async fn remove_wallet(
    wallet_id: web::Path<Uuid>,
    user_id: web::ReqData<Uuid>,
    wallet_service: web::Data<WalletWhitelistingService>,
) -> Result<HttpResponse, AppError> {
    let wallet = wallet_service.remove_wallet(*wallet_id, *user_id).await?;
    Ok(HttpResponse::Ok().json(wallet))
}

/// Get wallet activation status
pub async fn get_wallet_status(
    wallet_id: web::Path<Uuid>,
    wallet_service: web::Data<WalletWhitelistingService>,
) -> Result<HttpResponse, AppError> {
    let status = wallet_service.get_wallet_status(*wallet_id).await?;
    Ok(HttpResponse::Ok().json(status))
}

/// Get wallet statistics
pub async fn get_wallet_statistics(
    user_id: web::ReqData<Uuid>,
    wallet_service: web::Data<WalletWhitelistingService>,
) -> Result<HttpResponse, AppError> {
    let stats = wallet_service.get_wallet_statistics(*user_id).await?;
    Ok(HttpResponse::Ok().json(stats))
}

/// Configure withdrawal and wallet routes
pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api/withdrawals")
            .route("", web::post().to(create_withdrawal))
            .route("", web::get().to(get_user_withdrawals))
            .route("/stats", web::get().to(get_withdrawal_stats))
            .route("/{withdrawal_id}/approve", web::post().to(approve_withdrawal))
            .route("/{withdrawal_id}/reject", web::post().to(reject_withdrawal))
            .route("/{withdrawal_id}/complete", web::post().to(complete_withdrawal))
    )
    .service(
        web::scope("/api/wallets")
            .route("", web::post().to(add_wallet))
            .route("", web::get().to(get_user_wallets))
            .route("/{wallet_id}", web::delete().to(remove_wallet))
            .route("/{wallet_id}/status", web::get().to(get_wallet_status))
            .route("/stats", web::get().to(get_wallet_statistics))
    );
}
