use anchor_lang::{prelude::*, system_program};
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{self, Mint, Token, TokenAccount},
};

use crate::{errors::PumpError, states::{BondingCurve, Config}};

#[derive(Accounts)]
pub struct Buy<'info> {
    #[account(mut)]
    pub buyer: Signer<'info>,

    #[account(
        seeds = [Config::SEED_PREFIX.as_bytes()],
        bump,
    )]
    pub global_config: Box<Account<'info, Config>>,

    #[account(mut)]
    pub token_mint: Box<Account<'info, Mint>>,

    #[account(
        init_if_needed,
        payer = buyer,
        associated_token::mint = token_mint,
        associated_token::authority = buyer,
    )]
    pub buyer_token_ata: Box<Account<'info, TokenAccount>>,

    #[account(
        mut,
        seeds = [BondingCurve::SEED_PREFIX.as_bytes(), &token_mint.key().to_bytes()],
        bump
    )]
    pub bounding_curve: Box<Account<'info, BondingCurve>>,

    #[account(
        mut,
        associated_token::mint = token_mint,
        associated_token::authority = bounding_curve,
    )]
    pub curve_token_account: Box<Account<'info, TokenAccount>>,

    #[account(
        mut,
        address = global_config.fee_recipient
    )]
    pub fee_recipient: SystemAccount<'info>,

    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}
impl  <'info>Buy<'info>{
    pub fn process(&mut self, sol_amount: u64) -> Result<()> {

        let bonding_curve_info = self.bounding_curve.to_account_info(); 
        let token_program_info = self.token_program.to_account_info();
        let buyer_info = self.buyer.to_account_info();
        let system_program_info = self.system_program.to_account_info();
        let fee_recipient_info = self.fee_recipient.to_account_info();
        let curve_token_account_info = self.curve_token_account.to_account_info();
        let buyer_token_ata_info = self.buyer_token_ata.to_account_info();

        let bounding_curve = &mut self.bounding_curve;
        let global_config = &self.global_config;

        require!(!bounding_curve.is_completed, PumpError::CurveAlreadyCompleted);

        let fee_amount = sol_amount
            .checked_mul(global_config.fee_basis_point as u64)
            .ok_or(PumpError::MathOverflow)?
            .checked_div(10000)
            .ok_or(PumpError::MathOverflow)?;

        let sol_amount_after_fee = sol_amount.checked_sub(fee_amount).ok_or(PumpError::MathOverflow)?;
        let token_out = bounding_curve.calculate_token_out(sol_amount_after_fee);

        require!(
            token_out <= bounding_curve.real_token_reserves,
            PumpError::InsufficientTokens
        );

        system_program::transfer(
            CpiContext::new(
                system_program_info.clone(),
                system_program::Transfer {
                    from: buyer_info.clone(),
                    to: bonding_curve_info.clone(),
                },
            ), 
            sol_amount_after_fee,
        )?;

        if fee_amount > 0 {
            system_program::transfer(
                CpiContext::new(
                    system_program_info.clone(),
                    system_program::Transfer {
                        from: buyer_info.clone(),
                        to: fee_recipient_info.clone(),
                    },
                ),
                fee_amount,
            )?;
        }

        // signer seeds
        let signer_seeds: &[&[&[u8]]] = &[&[
            BondingCurve::SEED_PREFIX.as_bytes(), 
            &self.token_mint.key().to_bytes(),
            &[bounding_curve.bump], 
        ]];

        token::transfer(
            CpiContext::new_with_signer(
                token_program_info,
                token::Transfer {
                    from: curve_token_account_info,
                    to: buyer_token_ata_info,
                    authority: bonding_curve_info.clone(),
                },
                signer_seeds,
            ),
            token_out,
        )?;

        // update fields
        bounding_curve.real_token_reserves = bounding_curve
            .real_token_reserves
            .checked_sub(token_out)
            .ok_or(PumpError::MathOverflow)?;

        bounding_curve.real_sol_reserves = bounding_curve
            .real_sol_reserves
            .checked_add(sol_amount_after_fee)
            .ok_or(PumpError::MathOverflow)?;

        bounding_curve.virtual_sol_reserves = bounding_curve
            .virtual_sol_reserves
            .checked_add(sol_amount_after_fee)
            .ok_or(PumpError::MathOverflow)?;

        bounding_curve.virtual_token_reserves = bounding_curve
            .virtual_token_reserves
            .checked_add(token_out)
            .ok_or(PumpError::MathOverflow)?;

        if bounding_curve.real_sol_reserves >= global_config.migration_threshold_sol {
            bounding_curve.is_completed = true;
        }
        emit!(TradeEvent {
            user: self.buyer.key(),
            mint: self.token_mint.key(),
            sol_amount: sol_amount_after_fee,
            token_amount: token_out,
            is_buy: true,
            virtual_sol_reserves: bounding_curve.virtual_sol_reserves,
            virtual_token_reserves: bounding_curve.virtual_token_reserves,
            real_sol_reserves: bounding_curve.real_sol_reserves,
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

    
