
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

    pub fn launch<'info>(ctx: Context<Launch>,name: String,symbol: String,uri: String)->Result<()> {
        ctx.accounts.process(name, symbol, uri ,&ctx.bumps)
    }
   
    pub fn buy<'info>(ctx: Context<Buy>,amount: u64) -> Result<()>{
        ctx.accounts.process(amount)
    }
    pub fn sell<'info>(ctx: Context<Sell>,amount: u64,) -> Result<()> {
        ctx.accounts.process(amount)
    }

    pub fn create_pool<'info>(ctx: Context<CreatePool>) -> Result<()> {
        ctx.accounts.process()
    } 
    pub fn swapsol_fortoken<'info>(ctx: Context<SwapSolForToken>,amount: u64,min_token_out:u64) -> Result<()> {
        ctx.accounts.process(amount,min_token_out)
      
    }
    pub fn swaptoken_forsol<'info>(ctx: Context<SwapTokenForSol>,amount: u64,min_sol_out:u64) -> Result<()> {
        ctx.accounts.process(amount,min_sol_out)
    }
  
}
