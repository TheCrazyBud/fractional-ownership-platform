// Service modules will be added here as they are implemented
pub mod user;
pub mod asset;
pub mod payment;
pub mod governance;
pub mod compliance;
pub mod auth;
pub mod jurisdiction;
pub mod sanctions;
pub mod encryption;
pub mod ipfs;
pub mod verification;
pub mod spv;
pub mod oracle;
pub mod notification;
pub mod market;
pub mod revenue;
pub mod booking;
pub mod accredited_investor;
pub mod investment_limits;
pub mod risk_scoring;
pub mod anomaly_detection;
pub mod device_fingerprinting;
pub mod liveness_detection;
pub mod anti_phishing;
pub mod withdrawal;
pub mod wallet_whitelisting;
pub mod damage_reporting;
pub mod liability_scoring;
pub mod boi_reporting;
pub mod deposit_calculation;
pub mod deposit_lifecycle;
pub mod deposit_payment;
pub mod securities_exemption;
pub mod sar_detection;
pub mod sar_filing;
pub mod tax_reporting;
pub mod disclosure;
pub mod disclosure_templates;
pub mod blue_sky_compliance;
pub mod waitlist;

#[cfg(test)]
mod oracle_test;

#[cfg(test)]
mod payment_test;
