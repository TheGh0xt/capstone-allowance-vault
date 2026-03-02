use crate::errors::AllowanceError;
use crate::state::{Allowance, Vault};
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut)]
    pub spender: Signer<'info>,
    /// CHECK: Owner is used for seed derivation.
    pub owner: UncheckedAccount<'info>,
    #[account(
        mut,
        seeds = [b"vault", owner.key().as_ref()],
        bump = vault.bump,
        has_one = owner,
    )]
    pub vault: Account<'info, Vault>,
    #[account(
        mut,
        seeds = [b"allowance", owner.key().as_ref(), spender.key().as_ref()],
        bump = allowance.bump,
        has_one = owner,
        has_one = spender,
    )]
    pub allowance: Account<'info, Allowance>,
    pub system_program: Program<'info, System>,
}

impl<'info> Withdraw<'info> {
    pub fn withdraw(&mut self, amount: u64) -> Result<()> {
        let clock = Clock::get()?;
        let current_time = clock.unix_timestamp;

        if let Some(expiry) = self.allowance.expires_at {
            require_gt!(expiry, current_time, AllowanceError::AllowanceExpired);
        }

        if let Some(limit) = self.allowance.per_withdraw_limit {
            require_gte!(limit, amount, AllowanceError::ExceededPerWithdrawLimit);
        }

        if let (
            Some(max_per_period),
            Some(period_seconds),
            Some(last_reset),
            Some(mut withdrawn_in_period),
        ) = (
            self.allowance.max_per_period,
            self.allowance.period_seconds,
            self.allowance.last_reset,
            self.allowance.withdrawn_in_period,
        ) {
            if current_time - last_reset >= period_seconds {
                self.allowance.last_reset = Some(current_time);
                withdrawn_in_period = 0;
            }

            require_gte!(
                max_per_period,
                withdrawn_in_period
                    .checked_add(amount)
                    .ok_or(AllowanceError::MathOverflow)?,
                AllowanceError::ExceededAllowance
            );
            self.allowance.withdrawn_in_period = Some(
                withdrawn_in_period
                    .checked_add(amount)
                    .ok_or(AllowanceError::MathOverflow)?,
            );
        }

        require_gte!(
            self.allowance.max_amount,
            self.allowance
                .withdrawn
                .checked_add(amount)
                .ok_or(AllowanceError::MathOverflow)?,
            AllowanceError::ExceededAllowance
        );

        if self.vault.to_account_info().lamports() < amount {
            return Err(AllowanceError::InsufficientVaultFunds.into());
        }

        self.allowance.withdrawn = self
            .allowance
            .withdrawn
            .checked_add(amount)
            .ok_or(AllowanceError::MathOverflow)?;

        **self.vault.to_account_info().try_borrow_mut_lamports()? = self
            .vault
            .to_account_info()
            .lamports()
            .checked_sub(amount)
            .ok_or(AllowanceError::MathOverflow)?;

        **self.spender.to_account_info().try_borrow_mut_lamports()? = self
            .spender
            .to_account_info()
            .lamports()
            .checked_add(amount)
            .ok_or(AllowanceError::MathOverflow)?;

        Ok(())
    }
}
