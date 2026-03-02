pub mod errors;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;
use instructions::*;

declare_id!("AQz8NW75kyFJDW3hFacodx3HsL7muvkaymV4DbStfSZM");

#[program]
pub mod capstone_allowance_vault {
    use super::*;

    pub fn initialize_vault(ctx: Context<InitializeVault>) -> Result<()> {
        ctx.accounts.initialize_vault(ctx.bumps.vault)
    }

    pub fn fund_vault(ctx: Context<FundVault>, amount: u64) -> Result<()> {
        ctx.accounts.fund_vault(amount)
    }

    pub fn create_allowance(
        ctx: Context<CreateAllowance>,
        max_amount: u64,
        expires_at: Option<i64>,
        per_withdraw_limit: Option<u64>,
        max_per_period: Option<u64>,
        period_seconds: Option<i64>,
    ) -> Result<()> {
        ctx.accounts.create_allowance(
            max_amount,
            expires_at,
            per_withdraw_limit,
            max_per_period,
            period_seconds,
            ctx.bumps.allowance,
        )
    }

    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        ctx.accounts.withdraw(amount)
    }

    pub fn revoke_allowance(ctx: Context<RevokeAllowance>) -> Result<()> {
        ctx.accounts.revoke_allowance()
    }

    pub fn owner_withdraw(ctx: Context<OwnerWithdraw>, amount: u64) -> Result<()> {
        ctx.accounts.owner_withdraw(amount)
    }
}
