use anchor_lang::prelude::*;

#[error_code]
pub enum AllowanceError {
    #[msg("The allowance has expired.")]
    AllowanceExpired,
    #[msg("Insufficient funds in the vault.")]
    InsufficientVaultFunds,
    #[msg("The requested withdrawal amount exceeds the remaining allowance.")]
    ExceededAllowance,
    #[msg("The requested withdrawal amount exceeds the per-withdrawal limit.")]
    ExceededPerWithdrawLimit,
    #[msg("Unauthorized access.")]
    Unauthorized,
    #[msg("Math overflow.")]
    MathOverflow,
    #[msg("Invalid owner.")]
    InvalidOwner,
    #[msg("Invalid spender.")]
    InvalidSpender,
    #[msg("Invalid amount.")]
    InvalidAmount,
}
