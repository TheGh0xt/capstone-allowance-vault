use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct Vault {
    pub owner: Pubkey,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct Allowance {
    pub owner: Pubkey,
    pub spender: Pubkey,
    pub max_amount: u64,
    pub withdrawn: u64,
    pub expires_at: Option<i64>,
    pub per_withdraw_limit: Option<u64>,
    pub max_per_period: Option<u64>,
    pub period_seconds: Option<i64>,
    pub last_reset: Option<i64>,
    pub withdrawn_in_period: Option<u64>,
    pub bump: u8,
}
