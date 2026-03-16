// Repository pattern for database access using sqlx
// Provides abstraction layer between business logic and database

pub mod user;
pub mod asset;
pub mod payment;
pub mod proposal;
pub mod ownership;
pub mod revenue;
pub mod compliance;
pub mod document;
pub mod verification;
pub mod spv;
pub mod price_history;
pub mod notification;
pub mod market;
pub mod booking;
pub mod accredited_investor;
pub mod investment_limits;
pub mod risk_profile;
pub mod damage;
pub mod boi;
pub mod securities_exemption;
pub mod sar;
pub mod disclosure;
pub mod tax;
pub mod blue_sky;
pub mod waitlist;

// Re-export repositories
pub use user::UserRepository;
pub use asset::AssetRepository;
pub use payment::PaymentRepository;
pub use proposal::ProposalRepository;
pub use ownership::OwnershipRepository;
pub use revenue::RevenueRepository;
pub use compliance::ComplianceRepository;
pub use verification::VerificationRepository;
pub use spv::SpvRepository;
pub use price_history::PriceHistoryRepository;
pub use notification::NotificationRepository;
pub use market::MarketRepository;
pub use booking::BookingRepository;
pub use accredited_investor::AccreditedInvestorRepository;
pub use investment_limits::InvestmentLimitsRepository;
pub use risk_profile::RiskProfileRepository;
pub use damage::DamageRepository;
pub use securities_exemption::SecuritiesExemptionRepository;
pub use tax::TaxRepository;
pub use blue_sky::BlueSkyRepository;
pub use waitlist::WaitlistRepository;

use sqlx::PgPool;

/// Database connection pool wrapper
#[derive(Clone)]
pub struct Database {
    pool: PgPool,
}

impl Database {
    /// Create a new database instance
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Get a reference to the connection pool
    pub fn pool(&self) -> &PgPool {
        &self.pool
    }

    /// Create all repositories
    pub fn repositories(&self) -> Repositories {
        Repositories {
            users: UserRepository::new(self.pool.clone()),
            assets: AssetRepository::new(self.pool.clone()),
            payments: PaymentRepository::new(self.pool.clone()),
            proposals: ProposalRepository::new(self.pool.clone()),
            ownership: OwnershipRepository::new(self.pool.clone()),
            revenue: RevenueRepository::new(self.pool.clone()),
            compliance: ComplianceRepository::new(self.pool.clone()),
            spvs: SpvRepository::new(self.pool.clone()),
            price_history: PriceHistoryRepository::new(self.pool.clone()),
            notifications: NotificationRepository::new(self.pool.clone()),
            market: MarketRepository::new(self.pool.clone()),
            bookings: BookingRepository::new(self.pool.clone()),
            accredited_investor: AccreditedInvestorRepository::new(self.pool.clone()),
            investment_limits: InvestmentLimitsRepository::new(self.pool.clone()),
            risk_profiles: RiskProfileRepository::new(self.pool.clone()),
            damage: DamageRepository::new(self.pool.clone()),
            securities_exemption: SecuritiesExemptionRepository::new(self.pool.clone()),
            waitlist: WaitlistRepository::new(self.pool.clone()),
        }
    }
}

/// Collection of all repositories
pub struct Repositories {
    pub users: UserRepository,
    pub assets: AssetRepository,
    pub payments: PaymentRepository,
    pub proposals: ProposalRepository,
    pub ownership: OwnershipRepository,
    pub revenue: RevenueRepository,
    pub compliance: ComplianceRepository,
    pub spvs: SpvRepository,
    pub price_history: PriceHistoryRepository,
    pub notifications: NotificationRepository,
    pub market: MarketRepository,
    pub bookings: BookingRepository,
    pub accredited_investor: AccreditedInvestorRepository,
    pub investment_limits: InvestmentLimitsRepository,
    pub risk_profiles: RiskProfileRepository,
    pub damage: DamageRepository,
    pub securities_exemption: SecuritiesExemptionRepository,
    pub waitlist: WaitlistRepository,
}
