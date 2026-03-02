use crate::state::{Allowance, Vault};
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct CreateAllowance<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    /// CHECK: Spender is not necessarily a signer here, but it's the target for the allowance.
    pub spender: UncheckedAccount<'info>,
    #[account(
        seeds = [b"vault", owner.key().as_ref()],
        bump = vault.bump,
        has_one = owner,
    )]
    pub vault: Account<'info, Vault>,
    #[account(
        init_if_needed,
        payer = owner,
        space = 8 + Allowance::INIT_SPACE,
        seeds = [b"allowance", owner.key().as_ref(), spender.key().as_ref()],
        bump
    )]
    pub allowance: Account<'info, Allowance>,
    pub system_program: Program<'info, System>,
}

impl<'info> CreateAllowance<'info> {
    pub fn create_allowance(
        &mut self,
        max_amount: u64,
        expires_at: Option<i64>,
        per_withdraw_limit: Option<u64>,
        max_per_period: Option<u64>,
        period_seconds: Option<i64>,
        bump: u8,
    ) -> Result<()> {
        let clock = Clock::get()?;

        self.allowance.set_inner(Allowance {
            owner: self.owner.key(),
            spender: self.spender.key(),
            max_amount,
            withdrawn: 0,
            expires_at,
            per_withdraw_limit,
            max_per_period,
            period_seconds,
            last_reset: if max_per_period.is_some() {
                Some(clock.unix_timestamp)
            } else {
                None
            },
            withdrawn_in_period: if max_per_period.is_some() {
                Some(0)
            } else {
                None
            },
            bump,
        });

        Ok(())
    }
}
