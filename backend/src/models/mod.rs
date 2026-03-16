// Data models for Co-Ownership Marketplace Platform
// These models map to the database schema and include serde for serialization

pub mod user;
pub mod asset;
pub mod payment;
pub mod proposal;
pub mod ownership;
pub mod revenue;
pub mod compliance;
pub mod auth;
pub mod document;
pub mod verification;
pub mod spv;
pub mod fee;
pub mod price_history;
pub mod notification;
pub mod market;
pub mod booking;
pub mod accredited_investor;
pub mod securities_exemption;
pub mod investment_limits;
pub mod risk_profile;
pub mod damage;
pub mod boi;
pub mod sar;
pub mod disclosure;
pub mod tax;
pub mod blue_sky;
pub mod waitlist;

// Re-export commonly used types
pub use user::{User, WalletAddress, KycStatus};
pub use asset::{Asset, AssetType, VerificationStatus, Location};
pub use payment::{Payment, PaymentChain, PaymentStatus, CryptoPrices};
pub use proposal::{Proposal, Vote, ProposalType, ProposalStatus};
pub use ownership::OwnershipRecord;
pub use revenue::{RevenueDistribution, DistributionStatus};
pub use compliance::{ComplianceRecord, ComplianceRecordType};
pub use verification::{VerificationRequest, VerificationType, VerificationRequestStatus};
pub use spv::{Spv, SpvEntityType, SpvStatus};
pub use fee::{ListingFeeSchedule, ListingFeePayment, FeeTier};
pub use price_history::{PriceHistory, CreatePriceHistory, PriceHistoryQuery, PriceStatistics};
pub use notification::{Notification, NotificationType, NotificationChannel, NotificationStatus, SendNotificationRequest, NotificationDeliveryResult};
pub use market::{MarketOrder, OrderStatus, CreateSellOrderRequest, CreateSellOrderResponse, MarketOrderDetails};
pub use booking::{UsageBooking, BookingStatus, CreateBookingRequest, CreateBookingResponse, CancelBookingRequest, CancelBookingResponse, BookingConflict};
pub use accredited_investor::{AccreditedInvestorVerification, VerificationMethod, VerificationStatus as AccreditedVerificationStatus};
pub use securities_exemption::{SecuritiesExemption, ExemptionType, ExemptionStatus};
pub use investment_limits::{InvestmentLimit, InvestmentLimitTracking, InvestmentRecord, EligibilityResult};
pub use risk_profile::{UserRiskProfile, RiskLevel, TransactionAnomaly, AnomalyType, AnomalyStatus, DeviceFingerprint, WhitelistedWallet, WalletStatus, WithdrawalRequest, WithdrawalStatus};
pub use damage::{DamageReport, DamageType, DamageSeverity, DamageStatus, DamageInvestigation, LiabilityType, DamageLiabilityAllocation, PaymentStatus as DamagePaymentStatus, SecurityDeposit, DepositStatus};
pub use boi::{BeneficialOwner, BOIReport, BOIReportType, BOIReportStatus, CreateBeneficialOwnerRequest, CreateBOIReportRequest, BOIReportData, BeneficialOwnerInfo, Address, IdentificationDocument, OwnershipChange};
pub use sar::{SuspiciousActivity, SARFiling, ActivityType, SuspiciousActivityStatus, SARFilingStatus, ReviewAction, Transaction, SARFormData, SubjectInformation, SuspiciousActivityInformation, CreateSuspiciousActivityRequest, ReviewSuspiciousActivityRequest};
pub use disclosure::{DisclosureDocument, MaterialEvent, DocumentType, DisclosureStatus, MaterialEventType, FormCData, OfferingCircularData, PeriodicReportData, MaterialEventDisclosureData, CreateDisclosureRequest, RecordMaterialEventRequest, DisclosureResponse};
pub use waitlist::{WaitlistEntry, InvestorType, WaitlistStatus, UTMParameters, CreateWaitlistRequest, WaitlistResponse, WaitlistAnalytics};
