pub use anchor_lang::{prelude::*,system_program};
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{ self, Mint, Token, TokenAccount},
};

use crate::{errors::PumpError, states::{BondingCurve, Config}};
#[derive(Accounts)]
pub struct SwapTokenForSol<'info> {
    #[account(mut)]
    pub buyer: Signer<'info>,
    #[account(
        mut,
        seeds = [Config::SEED_PREFIX.as_bytes()],
        bump
    )]
    pub global_config: Box<Account<'info, Config>>,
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
    #[account(
        init_if_needed,
        payer = buyer,
        associated_token::mint = token_mint,
        associated_token::authority = buyer,
    )]
    pub buyer_token_ata: Box<Account<'info, TokenAccount>>,
    #[account(
        mut,
        address = global_config.fee_recipient
    )]
    pub fee_recipient: SystemAccount<'info>,
    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
}

impl<'info> SwapTokenForSol<'info> {
   // min_tokens_out: slippage safety (u64 tokens, token decimals accounted)
    pub fn process(&mut self, token_in: u64,min_sol_out:u64) -> Result<()> {
        require!(token_in > 0, PumpError::InvalidAmount);
        let bounding_curve_info = self.bonding_curve.to_account_info();
        let token_program = self.token_program.to_account_info();

        let global_config = &self.global_config;
        let system_program = &self.system_program;
        let curve = &mut self.bonding_curve;
        token::transfer(
            CpiContext::new(
                token_program,
                token::Transfer{
                    from: self.buyer_token_ata.to_account_info(),
                    to: self.curve_token_account.to_account_info(),
                    authority: self.buyer.to_account_info(),
                }
            ),token_in
        )?;
        //compute sol out using constant product formula
        let rt = curve.real_token_reserves as u128;
        let rs = curve.real_sol_reserves as u128;
        let vt = curve.virtual_token_reserves as u128;
        let vs = curve.virtual_sol_reserves as u128;
        let dx = token_in as u128;

        let token_effective = rt.checked_add(vt).ok_or(PumpError::MathOverflow)?;
        let sol_effective = rs.checked_add(vs).ok_or(PumpError::MathOverflow)?;

        let new_token_effective = token_effective.checked_add(dx).ok_or(PumpError::MathOverflow)?;

        let numerator = token_effective.checked_mul(sol_effective).ok_or(PumpError::MathOverflow)?;
        let new_sol_effective = numerator.checked_div(new_token_effective).ok_or(PumpError::MathOverflow)?;
        let dy = sol_effective.checked_sub(new_sol_effective).ok_or(PumpError::MathOverflow)?;

        let sol_out = dy as u64;

        let fee = sol_out
            .checked_mul(global_config.fee_basis_point as u64)
            .ok_or(PumpError::MathOverflow)?
            .checked_div(10000)
            .ok_or(PumpError::MathOverflow)?;

        let sol_out_after_fee = sol_out
            .checked_sub(fee)
            .ok_or(PumpError::MathOverflow)?;
        require!(sol_out_after_fee >= min_sol_out, PumpError::SlippageExceeded);
        require!(sol_out <= curve.real_sol_reserves, PumpError::InsufficientSol);

        //tranfer sol to buyer and fee to fee_recipient
       let signer_seeds: &[&[&[u8]]] = &[&[
            BondingCurve::SEED_PREFIX.as_bytes(),
            &self.token_mint.key().to_bytes(),
            &[curve.bump],
        ]];

        system_program::transfer(
            CpiContext::new_with_signer(
                system_program.to_account_info(),
                system_program::Transfer {
                    from: bounding_curve_info.clone(),
                    to: self.buyer.to_account_info(),
                },
                signer_seeds,
            ),
            sol_out_after_fee,
        )?;

        if fee > 0 {
            system_program::transfer(
                CpiContext::new_with_signer(
                    system_program.to_account_info(),
                    system_program::Transfer {
                        from: bounding_curve_info.clone(),
                        to: self.fee_recipient.to_account_info(),
                    },
                    signer_seeds
                ),
                fee,
            )?;
        }
        //update reserves
        curve.real_token_reserves = curve
            .real_token_reserves
            .checked_add(token_in)
            .ok_or(PumpError::MathOverflow)?;
        curve.real_sol_reserves = curve
            .real_sol_reserves
            .checked_sub(sol_out)
            .ok_or(PumpError::MathOverflow)?;
       
        Ok(())

    }
}

        