use anchor_lang::prelude::*;
pub mod instruction;
pub mod states;
pub use states::*;
pub mod error;
use instruction::*;
pub mod  consts;
declare_id!("551Jk6TEoDiGoT9mBsQeL4R5HgHzsmrgXLPwDpVmfWgm");

#[program]
pub mod pump_fun {
    use super::*;

    pub fn admin_configure(ctx: Context<Configure>, new_config: GlobalConfig) -> Result<()> {
       ctx.accounts.process(new_config)
    }
    pub fn token_launch(ctx:Context<Launch>,name:String,symbol:String,uri:String)->Result<()>{
        ctx.accounts.process(name, symbol, uri,ctx.bumps.global_config);
        Ok(())
      
    }
}
