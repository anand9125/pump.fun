use anchor_lang::prelude::*;

use crate::{error::PumpFunError, states::GlobalConfig};

#[derive(Accounts)]

pub struct Configure<'info> {
    #[account(mut)]
    admin :Signer<'info>,
    #[account(
       init_if_needed,
       payer = admin,
       space = 8 + GlobalConfig::LEN,
       seeds = [GlobalConfig::SEED_PREFIX.as_bytes()],
       bump
    )]
    global_config :Account<'info, GlobalConfig>,
    pub system_program: Program<'info, System>,
}

impl <'info> Configure<'info> {
    pub fn process(&mut self,new_config:GlobalConfig)->Result<()>{
        require!(self.global_config.authority.eq(&Pubkey::default())|| 
        self.global_config.authority.eq(&self.admin.key()),PumpFunError::NotAuthorized);
        self.global_config.set_inner(new_config);
        Ok(())
    }
}
