use anchor_lang::{prelude::*};
use anchor_spl::{
  
    token::{ Mint, TokenAccount},
};

use crate::{errors::PumpError, states::{BondingCurve, Config}};
//Appporch =>Reuse your bonding_curve PDA as the AMM pool account.
#[derive(Accounts)]
pub struct CreatePool<'info>{
    #[account(mut)]
    pub token_mint: Box<Account<'info, Mint>>,
    #[account(
        mut,
        seeds = [BondingCurve::SEED_PREFIX.as_bytes(), &token_mint.key().to_bytes()],
        bump,
    )]
    pub bonding_curve: Box<Account<'info, BondingCurve>>,
    #[account(
        mut,
        associated_token::mint = token_mint,
        associated_token::authority = bonding_curve,
    )]
    pub curve_token_account: Box<Account<'info, TokenAccount>>,
    pub system_program: Program<'info, System>,
}

impl <'info>CreatePool<'info>{
    pub fn process(&mut self) -> Result<()> {
        let curve = &self.bonding_curve;
        require!(!curve.is_completed,PumpError::CurveAlreadyCompleted);
        
        //  require!(!curve.is_pool, PumpError::AlreadyPool);
        let actual_token_balance = self.curve_token_account.amount;
        if actual_token_balance !=curve.real_token_reserves {
        // either set to actual, or revert. Safer to set from on-chain truth:
            return Err(PumpError::InvalidAmount.into());
        }

        let actual_sol_balance = **self.bonding_curve.to_account_info().lamports.borrow();

        if actual_sol_balance != curve.real_sol_reserves {
            //TODO: revert
            return Err(PumpError::InvalidAmount.into());
        }

        //TODO:
        //   // mark pool
        // curve.is_pool = true;
        // curve.migrated = true;

        emit!(PoolCreated{
            token_mint: self.token_mint.key(),
            pool:self.bonding_curve.key(),
            token_reserves:curve.real_token_reserves,
            sol_reserves:curve.real_sol_reserves,
            // is_pool:true,
            // is_migrated:true,
        });
        Ok(())
    }
}
#[event]
pub struct PoolCreated {
    pub token_mint: Pubkey,
    pub pool: Pubkey,
    pub token_reserves: u64,
    pub sol_reserves: u64,
}