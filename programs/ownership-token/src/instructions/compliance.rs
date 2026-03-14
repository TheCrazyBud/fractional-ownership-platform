use anchor_lang::prelude::*;
use crate::state::ComplianceRecord;

#[derive(Accounts)]
pub struct InitializeCompliance<'info> {
    #[account(
        init,
        payer = authority,
        space = 8 + ComplianceRecord::INIT_SPACE,
        seeds = [b"compliance", user.key().as_ref()],
        bump
    )]
    pub compliance_record: Account<'info, ComplianceRecord>,

    /// CHECK: The user this compliance record is for
    pub user: AccountInfo<'info>,

    #[account(mut)]
    pub authority: Signer<'info>,

    pub system_program: Program<'info, System>,
}

pub fn initialize_compliance(
    ctx: Context<InitializeCompliance>,
    is_accredited: bool,
    kyc_verified: bool,
    expires_at: i64,
) -> Result<()> {
    let compliance = &mut ctx.accounts.compliance_record;
    let clock = Clock::get()?;

    compliance.user = ctx.accounts.user.key();
    compliance.is_accredited = is_accredited;
    compliance.kyc_verified = kyc_verified;
    compliance.created_at = clock.unix_timestamp;
    compliance.expires_at = expires_at;
    compliance.bump = ctx.bumps.compliance_record;

    Ok(())
}
