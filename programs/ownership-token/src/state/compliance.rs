use anchor_lang::prelude::*;

#[account]
pub struct ComplianceRecord {
    /// The user this compliance record belongs to
    pub user: Pubkey,
    /// Whether the user is an accredited investor
    pub is_accredited: bool,
    /// KYC verification status
    pub kyc_verified: bool,
    /// Timestamp when record was created
    pub created_at: i64,
    /// Timestamp when record expires
    pub expires_at: i64,
    /// PDA bump seed
    pub bump: u8,
}

impl ComplianceRecord {
    pub const INIT_SPACE: usize = 32 + // user
        1 + // is_accredited
        1 + // kyc_verified
        8 + // created_at
        8 + // expires_at
        1; // bump
}
