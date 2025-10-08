pub use anchor_lang::{prelude::*,system_program};
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{ self, Mint, Token, TokenAccount},
};

use crate::{errors::PumpError, states::{BondingCurve, Config}};
#[derive(Accounts)]
pub struct SwapSolForToken<'info> {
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

impl<'info> SwapSolForToken<'info> {
   // min_tokens_out: slippage safety (u64 tokens, token decimals accounted)
    pub fn process(&mut self, amount_in: u64,min_tokens_out:u64) -> Result<()> {
        require!(amount_in > 0, PumpError::InvalidAmount);
       let bounding_curve_info = self.bonding_curve.to_account_info();
        let global_config = &self.global_config;
        let system_program = &self.system_program;
        let curve = &mut self.bonding_curve;

        //calculate fee on sol input(basis point)
        let fee_amount = amount_in
            .checked_mul(global_config.fee_basis_point as u64)
            .ok_or(PumpError::MathOverflow)?
            .checked_div(10000)
            .ok_or(PumpError::MathOverflow)?;

        let amount_after_fee = amount_in.checked_sub(fee_amount).ok_or(PumpError::MathOverflow)?;

        system_program::transfer(
            CpiContext::new(
                system_program.to_account_info(),
                system_program::Transfer {
                    from: self.buyer.to_account_info(),
                    to: bounding_curve_info.clone(),
                },
            ),
            amount_after_fee,
        )?;
        if fee_amount > 0 {
            system_program::transfer(
                CpiContext::new(
                    system_program.to_account_info(),
                    system_program::Transfer {
                        from: self.buyer.to_account_info(),
                        to: self.fee_recipient.to_account_info(),
                    },
                ),
                fee_amount,
            )?;
        }
        //calculate token out using constant product wih virtual reservs
        
        let rt = curve.real_token_reserves as u128;
        let rs = curve.real_sol_reserves as u128;
        let vs = curve.virtual_sol_reserves as u128;
        let vt = curve.virtual_token_reserves as u128;
        let dy = amount_after_fee as u128;
      
        //combine reserver :token effective = Rt+vt and sol effective = Rs+vs
        let token_effective = rt.checked_add(vt).ok_or(PumpError::MathOverflow)?;
        let sol_effective = rs.checked_add(vs).ok_or(PumpError::MathOverflow)?;

        //dx = token_effective-(token_effective*sol_effective/sol_effective+dy)
        let numerator = token_effective.checked_mul(sol_effective).ok_or(PumpError::MathOverflow)?;
        let denom = sol_effective.checked_add(dy).ok_or(PumpError::MathOverflow)?;
        let new_token_effective = numerator.checked_div(denom).ok_or(PumpError::MathOverflow)?;
        let dx = token_effective.checked_sub(new_token_effective).ok_or(PumpError::MathOverflow)?;

        let token_out = dx as u64;

        require!(token_out>=min_tokens_out,PumpError::SlippageExceeded);

        let signer_seeds: &[&[&[u8]]] = &[&[
            BondingCurve::SEED_PREFIX.as_bytes(),
            &self.token_mint.key().to_bytes(),
            &[curve.bump],
        ]];
        token::transfer(
            CpiContext::new_with_signer(
                self.token_program.to_account_info(),
                token::Transfer {
                    from: self.curve_token_account.to_account_info(),
                    to: self.buyer_token_ata.to_account_info(),
                    authority: curve.to_account_info(),
                },
                signer_seeds,
            ),
            token_out,
        )?;
        //update reserves(only real reserves)
        curve.real_token_reserves = curve
            .real_token_reserves
            .checked_add(token_out)
            .ok_or(PumpError::MathOverflow)?;
        curve.real_sol_reserves = curve
            .real_sol_reserves
            .checked_sub(amount_after_fee)
            .ok_or(PumpError::MathOverflow)?;
        emit!(TradeEvent {
            user: self.buyer.key(),
            mint: self.token_mint.key(),
            sol_amount: amount_after_fee,
            token_amount: token_out,
            is_buy: true,
            virtual_sol_reserves: curve.virtual_sol_reserves,
            virtual_token_reserves: curve.virtual_token_reserves,
            real_sol_reserves: curve.real_sol_reserves,
        });

        Ok(()) 
    }

}
#[event]
pub struct TradeEvent {
    pub user: Pubkey,
    pub mint: Pubkey,
    pub sol_amount: u64,
    pub token_amount: u64,
    pub is_buy: bool,
    pub virtual_sol_reserves: u64,
    pub virtual_token_reserves: u64,
    pub real_sol_reserves: u64,
}