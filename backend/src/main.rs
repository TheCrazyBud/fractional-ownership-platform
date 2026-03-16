use actix_web::{web, App, HttpResponse, HttpServer, Responder};
use sqlx::postgres::PgPoolOptions;
use tracing::{info, Level};
use tracing_subscriber::FmtSubscriber;

mod config;
mod clients;
mod services;
mod models;
mod repositories;
mod middleware;
mod error;
mod handlers;
mod jobs;

use repositories::user::UserRepository;
use repositories::compliance::ComplianceRepository;
use repositories::asset::AssetRepository;
use repositories::document::DocumentRepository;
use repositories::proposal::ProposalRepository;
use repositories::revenue::RevenueRepository;
use repositories::notification::NotificationRepository;
use repositories::ownership::OwnershipRepository;
use repositories::risk_profile::RiskProfileRepository;
use repositories::damage::DamageRepository;
use repositories::booking::BookingRepository;
use repositories::market::MarketRepository;
use repositories::spv::SpvRepository;
use repositories::accredited_investor::AccreditedInvestorRepository;
use repositories::investment_limits::InvestmentLimitsRepository;
use repositories::securities_exemption::SecuritiesExemptionRepository;
use repositories::waitlist::WaitlistRepository;
use services::user::UserService;
use services::auth::AuthService;
use services::compliance::ComplianceService;
use services::asset::AssetService;
use services::encryption::EncryptionService;
use services::ipfs::IpfsService;
use services::governance::GovernanceService;
use services::notification::NotificationService;
use services::revenue::RevenueService;
use services::risk_scoring::RiskScoringService;
use services::anomaly_detection::AnomalyDetectionService;
use services::withdrawal::WithdrawalService;
use services::wallet_whitelisting::WalletWhitelistingService;
use services::damage_reporting::DamageReportingService;
use services::liability_scoring::LiabilityScoringService;
use services::deposit_calculation::DepositCalculationService;
use services::deposit_lifecycle::DepositLifecycleService;
use services::deposit_payment::DepositPaymentService;
use services::booking::BookingService;
use services::market::MarketService;
use services::spv::SpvService;
use services::accredited_investor::AccreditedInvestorService;
use services::investment_limits::InvestmentLimitsService;
use services::waitlist::WaitlistService;
use jobs::VoteTallyingJob;
use std::sync::Arc;

async fn health_check() -> impl Responder {
    HttpResponse::Ok().json(serde_json::json!({
        "status": "healthy",
        "service": "co-ownership-marketplace-backend",
        "version": env!("CARGO_PKG_VERSION")
    }))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Load environment variables
    dotenv::dotenv().ok();

    // Initialize tracing
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .with_target(false)
        .json()
        .finish();
    tracing::subscriber::set_global_default(subscriber)
        .expect("Failed to set tracing subscriber");

    // Initialize Sentry for error tracking
    let _guard = sentry::init((
        std::env::var("SENTRY_DSN").unwrap_or_default(),
        sentry::ClientOptions {
            release: sentry::release_name!(),
            ..Default::default()
        },
    ));

    info!("Starting Co-Ownership Marketplace Backend");

    // Load configuration
    let config = config::Config::from_env()
        .expect("Failed to load configuration");

    let bind_address = format!("{}:{}", config.server.host, config.server.port);
    info!("Server will bind to {}", bind_address);

    // Initialize database connection pool
    info!("Connecting to database...");
    let db_pool = PgPoolOptions::new()
        .max_connections(config.database.max_connections)
        .connect(&config.database.url)
        .await
        .expect("Failed to connect to database");
    info!("Database connection established");

    // Initialize repositories
    let user_repo = UserRepository::new(db_pool.clone());
    let compliance_repo = ComplianceRepository::new(db_pool.clone());
    let asset_repo = AssetRepository::new(db_pool.clone());
    let document_repo = DocumentRepository::new(db_pool.clone());
    let proposal_repo = ProposalRepository::new(db_pool.clone());
    let revenue_repo = RevenueRepository::new(db_pool.clone());
    let risk_profile_repo = RiskProfileRepository::new(db_pool.clone());
    let damage_repo = DamageRepository::new(db_pool.clone());
    let booking_repo = BookingRepository::new(db_pool.clone());
    let market_repo = MarketRepository::new(db_pool.clone());
    let spv_repo = SpvRepository::new(db_pool.clone());
    let accredited_investor_repo = AccreditedInvestorRepository::new(db_pool.clone());
    let payment_repo = repositories::payment::PaymentRepository::new(db_pool.clone());
    let investment_limits_repo = repositories::investment_limits::InvestmentLimitsRepository::new(db_pool.clone());
    let securities_exemption_repo = repositories::securities_exemption::SecuritiesExemptionRepository::new(db_pool.clone());
    let waitlist_repo = WaitlistRepository::new(db_pool.clone());

    // Initialize encryption and IPFS services
    let encryption_service = EncryptionService::new();
    let ipfs_dir = std::path::PathBuf::from("./data/ipfs");
    std::fs::create_dir_all(&ipfs_dir).expect("Failed to create IPFS directory");
    let ipfs_service = IpfsService::new(ipfs_dir);

    // Initialize notification service
    let notification_repo = NotificationRepository::new(db_pool.clone());
    let notification_service = NotificationService::new(
        notification_repo.clone(),
        user_repo.clone(),
        config.solana.rpc_url.clone(),
        config.solana.ownership_program_id.clone(),
    );
    
    // Create another notification service instance for deposit lifecycle
    let notification_service_for_deposits = NotificationService::new(
        notification_repo.clone(),
        user_repo.clone(),
        config.solana.rpc_url.clone(),
        config.solana.ownership_program_id.clone(),
    );
    
    // Create another notification service instance for damage reporting
    let notification_service_for_damage = NotificationService::new(
        notification_repo,
        user_repo.clone(),
        config.solana.rpc_url.clone(),
        config.solana.ownership_program_id.clone(),
    );

    // Initialize services
    let user_service = web::Data::new(UserService::new(user_repo.clone()));
    let auth_service = web::Data::new(
        AuthService::new(user_repo.clone())
            .expect("Failed to create AuthService")
    );
    let compliance_service = web::Data::new(
        ComplianceService::new(compliance_repo, user_repo.clone())
            .expect("Failed to create ComplianceService")
    );
    let asset_service = web::Data::new(AssetService::new(
        asset_repo.clone(),
        document_repo,
        encryption_service,
        ipfs_service,
    ));

    // Initialize revenue service
    let ownership_repo = OwnershipRepository::new(db_pool.clone());
    let revenue_service = web::Data::new(RevenueService::new(
        revenue_repo,
        asset_repo.clone(),
        ownership_repo.clone(),
    ));

    // Initialize governance service
    let governance_service = Arc::new(
        GovernanceService::new(
            proposal_repo,
            asset_repo.clone(),
            notification_service.expect("Failed to create NotificationService"),
            config.solana.rpc_url.clone(),
            config.solana.governance_program_id.clone(),
            config.solana.payer_keypair(),
        )
        .expect("Failed to create GovernanceService")
    );

    // Initialize oracle service
    let price_history_repo = repositories::price_history::PriceHistoryRepository::new(db_pool.clone());
    let oracle_service = services::oracle::OracleService::new_with_history(
        &config.blockchain.solana_rpc_url,
        price_history_repo,
    ).expect("Failed to create OracleService");

    // Initialize payment service
    let payment_service = Arc::new(services::payment::PaymentService::new(
        payment_repo.clone(),
        &config.solana.rpc_url,
        &config.solana.ownership_program_id,
        &config.blockchain.ethereum_rpc_url,
        &config.blockchain.bitcoin_rpc_url,
        "", // Bitcoin RPC user (empty for now)
        "", // Bitcoin RPC password (empty for now)
        oracle_service,
    ).expect("Failed to create PaymentService"));

    // Initialize risk management services
    let risk_scoring_service = web::Data::new(RiskScoringService::new(
        risk_profile_repo.clone(),
        user_repo.clone(),
        payment_repo.clone(),
    ));
    let anomaly_detection_service = web::Data::new(AnomalyDetectionService::new(
        risk_profile_repo.clone(),
        payment_repo.clone(),
    ));

    // Initialize withdrawal services
    let withdrawal_service = web::Data::new(WithdrawalService::new(
        risk_profile_repo.clone(),
        risk_scoring_service.get_ref().clone(),
    ));
    let wallet_whitelisting_service = web::Data::new(WalletWhitelistingService::new(
        risk_profile_repo.clone(),
        risk_scoring_service.get_ref().clone(),
    ));

    // Initialize damage and liability services
    let damage_reporting_service = web::Data::new(DamageReportingService::new(
        damage_repo.clone(),
        booking_repo.clone(),
        asset_repo.clone(),
        notification_service_for_damage.expect("Failed to create NotificationService for damage"),
    ));
    let liability_scoring_service = web::Data::new(LiabilityScoringService::new(
        damage_repo.clone(),
        booking_repo.clone(),
    ));
    let deposit_calculation_service = DepositCalculationService::new(
        asset_repo.clone(),
        booking_repo.clone(),
        risk_scoring_service.get_ref().clone(),
    );
    let deposit_calculation_service_data = web::Data::new(deposit_calculation_service.clone());
    let deposit_lifecycle_service = web::Data::new(DepositLifecycleService::new(
        damage_repo.clone(),
        booking_repo.clone(),
        notification_service_for_deposits.expect("Failed to create NotificationService for deposits"),
    ));
    let deposit_payment_service = web::Data::new(DepositPaymentService::new(
        damage_repo.clone(),
        payment_service.as_ref().clone(),
        deposit_calculation_service,
    ));

    // Initialize booking service
    let booking_service = web::Data::new(BookingService::new(
        booking_repo,
        ownership_repo.clone(),
        asset_repo.clone(),
    ));

    // Initialize market service
    let market_service = web::Data::new(Arc::new(MarketService::new(
        market_repo,
        asset_repo.clone(),
        ownership_repo.clone(),
        user_repo.clone(),
        Arc::new(compliance_service.get_ref().clone()),
        Arc::clone(&payment_service),
        config.solana.rpc_url.clone(),
        config.solana.escrow_program_id.clone(),
        config.solana.ownership_program_id.clone(),
        250, // 2.5% platform fee
    ).expect("Failed to create MarketService")));

    // Initialize SPV service
    let spv_service = web::Data::new(SpvService::new(spv_repo, asset_repo.clone()));

    // Initialize accredited investor service
    let accredited_investor_service = web::Data::new(AccreditedInvestorService::new(
        accredited_investor_repo,
    ));

    // Initialize investment limits service
    let investment_limits_service = web::Data::new(InvestmentLimitsService::new(
        investment_limits_repo,
        securities_exemption_repo,
    ));

    // Initialize waitlist service
    let waitlist_service = web::Data::new(WaitlistService::new(waitlist_repo));

    // Start vote tallying background job
    // Check for proposals needing tallying every 5 minutes (300 seconds)
    let vote_tallying_job = VoteTallyingJob::new(
        Arc::clone(&governance_service),
        300,
    );
    
    tokio::spawn(async move {
        vote_tallying_job.start().await;
    });
    
    info!("Vote tallying background job started");

    // Wrap governance service for Actix-web
    let governance_service_data = web::Data::from(governance_service);

    // Start HTTP server
    HttpServer::new(move || {
        App::new()
            .wrap(actix_cors::Cors::permissive())
            .app_data(user_service.clone())
            .app_data(auth_service.clone())
            .app_data(compliance_service.clone())
            .app_data(asset_service.clone())
            .app_data(governance_service_data.clone())
            .app_data(revenue_service.clone())
            .app_data(risk_scoring_service.clone())
            .app_data(anomaly_detection_service.clone())
            .app_data(withdrawal_service.clone())
            .app_data(wallet_whitelisting_service.clone())
            .app_data(damage_reporting_service.clone())
            .app_data(liability_scoring_service.clone())
            .app_data(deposit_calculation_service_data.clone())
            .app_data(deposit_lifecycle_service.clone())
            .app_data(deposit_payment_service.clone())
            .app_data(booking_service.clone())
            .app_data(market_service.clone())
            .app_data(spv_service.clone())
            .app_data(accredited_investor_service.clone())
            .app_data(investment_limits_service.clone())
            .app_data(payment_service.clone())
            .app_data(waitlist_service.clone())
            .route("/health", web::get().to(health_check))
            .configure(handlers::user::configure)
            .configure(handlers::auth::configure)
            .configure(handlers::compliance::configure)
            .configure(handlers::asset::configure)
            .configure(handlers::governance::configure)
            .configure(handlers::revenue::configure)
            .configure(handlers::risk_management::configure)
            .configure(handlers::withdrawal::configure)
            .configure(handlers::damage::configure)
            .configure(handlers::booking::configure)
            .configure(handlers::market::configure_routes)
            .configure(handlers::spv::configure)
            .configure(handlers::accredited_investor::configure)
            .configure(handlers::payment::configure)
            .configure(handlers::waitlist::configure)
    })
    .bind(&bind_address)?
    .run()
    .await
}
