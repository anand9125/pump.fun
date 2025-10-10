use crate::{errors::PumpError, states::Config};
use anchor_lang::{prelude::*, system_program};

#[derive(Accounts)]
pub struct Configure<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(
        init_if_needed,
        payer = admin,
        seeds = [Config::SEED_PREFIX.as_bytes()],
        space = 8 + Config::LEN,
        bump,
    )]
    pub global_config: Account<'info, Config>,
      
    #[account(address = system_program::ID)]
    pub system_program: Program<'info, System>,
}

impl<'info> Configure<'info> {
    pub fn process(&mut self, new_config: Config) -> Result<()> {
        require!(
            self.global_config.authority == Pubkey::default()
                || self.global_config.authority == self.admin.key(),
            PumpError::NotAuthorized
        );

        self.global_config.set_inner(new_config);

        Ok(())
    }
}
