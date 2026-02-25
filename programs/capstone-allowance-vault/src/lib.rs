use anchor_lang::prelude::*;

declare_id!("AQz8NW75kyFJDW3hFacodx3HsL7muvkaymV4DbStfSZM");

#[program]
pub mod capstone_allowance_vault {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
