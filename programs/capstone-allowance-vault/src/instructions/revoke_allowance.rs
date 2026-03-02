use crate::state::{Allowance, Vault};
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct RevokeAllowance<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    /// CHECK: Spender is used for seed derivation.
    pub spender: UncheckedAccount<'info>,
    #[account(
        seeds = [b"vault", owner.key().as_ref()],
        bump = vault.bump,
        has_one = owner,
    )]
    pub vault: Account<'info, Vault>,
    #[account(
        mut,
        close = owner,
        seeds = [b"allowance", owner.key().as_ref(), spender.key().as_ref()],
        bump = allowance.bump,
        has_one = owner,
        has_one = spender,
    )]
    pub allowance: Account<'info, Allowance>,
    pub system_program: Program<'info, System>,
}

impl<'info> RevokeAllowance<'info> {
    pub fn revoke_allowance(&mut self) -> Result<()> {
        Ok(())
    }
}
