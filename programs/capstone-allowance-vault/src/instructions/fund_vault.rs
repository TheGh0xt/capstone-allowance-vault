use crate::errors::AllowanceError;
use crate::state::Vault;
use anchor_lang::prelude::*;
use anchor_lang::system_program::{transfer, Transfer};

#[derive(Accounts)]
pub struct FundVault<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(
        mut,
        seeds = [b"vault", owner.key().as_ref()],
        bump = vault.bump,
    )]
    pub vault: Account<'info, Vault>,
    pub system_program: Program<'info, System>,
}

impl<'info> FundVault<'info> {
    pub fn fund_vault(&mut self, amount: u64) -> Result<()> {
        require_gt!(amount, 0, AllowanceError::InvalidAmount);

        let cpi_accounts = Transfer {
            from: self.owner.to_account_info(),
            to: self.vault.to_account_info(),
        };
        let cpi_program = self.system_program.to_account_info();
        let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);
        transfer(cpi_ctx, amount)?;
        Ok(())
    }
}
