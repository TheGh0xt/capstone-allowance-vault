use crate::errors::AllowanceError;
use crate::state::Vault;
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct OwnerWithdraw<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(
        mut,
        seeds = [b"vault", owner.key().as_ref()],
        bump = vault.bump,
        has_one = owner,
    )]
    pub vault: Account<'info, Vault>,
    pub system_program: Program<'info, System>,
}

impl<'info> OwnerWithdraw<'info> {
    pub fn owner_withdraw(&mut self, amount: u64) -> Result<()> {
        require!(
            self.vault.to_account_info().lamports() >= amount,
            AllowanceError::InsufficientVaultFunds
        );

        require!(
            self.owner.key() == self.vault.owner,
            AllowanceError::Unauthorized
        );

        **self.vault.to_account_info().try_borrow_mut_lamports()? = self
            .vault
            .to_account_info()
            .lamports()
            .checked_sub(amount)
            .ok_or(AllowanceError::MathOverflow)?;

        **self.owner.to_account_info().try_borrow_mut_lamports()? = self
            .owner
            .to_account_info()
            .lamports()
            .checked_add(amount)
            .ok_or(AllowanceError::MathOverflow)?;

        Ok(())
    }
}
