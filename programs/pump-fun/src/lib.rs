use anchor_lang::prelude::*;

declare_id!("551Jk6TEoDiGoT9mBsQeL4R5HgHzsmrgXLPwDpVmfWgm");

#[program]
pub mod pump_fun {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
