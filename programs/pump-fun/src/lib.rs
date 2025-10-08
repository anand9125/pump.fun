use anchor_lang::prelude::*;
pub mod errors;
pub mod consts;
pub mod instructions;
pub mod states;
 use crate::instructions::*;

declare_id!("Cu3ZCXsVh7xC64gWH23vjDeytWC6ZGcMRVYZAka92QTq");

#[program]
pub mod pump {
    use super::*;

    pub fn configure(ctx: Context<Configure>, new_config: states::Config) -> Result<()> {
        ctx.accounts.process(new_config)
    }

    pub fn launch<'info>(
        ctx: Context<Launch>,
        name: String,
        symbol: String,
        uri: String,
    ) -> Result<()> {
        ctx.accounts.process(name, symbol, uri ,&ctx.bumps)
    }
   

    pub fn buy<'info>(
        ctx: Context<Buy>,
        amount: u64,
    ) -> Result<()> {
        ctx.accounts.process(amount);
        Ok(())
    }
    pub fn sell<'info>(
        ctx: Context<Sell>,
        amount: u64,
    ) -> Result<()> {
        Ok(())
    }
  
}
