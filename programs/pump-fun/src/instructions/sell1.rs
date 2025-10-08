// use anchor_lang::{prelude::*, system_program};
// use anchor_spl::{
//     associated_token::AssociatedToken,
//     token::{self, Mint, Token, TokenAccount},
// };

// use crate::{errors::PumpError, states::{BondingCurve, Config}};

// #[derive(Accounts)]
// pub struct Sell<'info> {
//     #[account(mut)]
//     pub seller: Signer<'info>,

//     #[account(
//         seeds = [Config::SEED_PREFIX.as_bytes()],
//         bump,
//     )]
//     pub global_config: Box<Account<'info, Config>>,

//     #[account(mut)]
//     pub token_mint: Box<Account<'info, Mint>>,

//     #[account(
//         mut,
//         associated_token::mint = token_mint,
//         associated_token::authority = seller,
//     )]
//     pub seller_token_ata: Box<Account<'info, TokenAccount>>,

//     #[account(
//         mut,
//         seeds = [BondingCurve::SEED_PREFIX.as_bytes(), &token_mint.key().to_bytes()],
//         bump
//     )]
//     pub bonding_curve: Box<Account<'info, BondingCurve>>,

//     #[account(
//         mut,
//         associated_token::mint = token_mint,
//         associated_token::authority = bonding_curve,
//     )]
//     pub curve_token_account: Box<Account<'info, TokenAccount>>,

//     #[account(
//         mut,
//         address = global_config.fee_recipient
//     )]
//     pub fee_recipient: SystemAccount<'info>,

//     pub token_program: Program<'info, Token>,
//     pub associated_token_program: Program<'info, AssociatedToken>,
//     pub system_program: Program<'info, System>,
// }

// impl<'info> Sell<'info> {
//     pub fn process(&mut self, token_amount: u64) -> Result<()> {
        
//         let bonding_curve_info = self.bonding_curve.to_account_info();
//         let token_program_info = self.token_program.to_account_info();
//         let seller_info = self.seller.to_account_info();
//         let system_program_info = self.system_program.to_account_info();
//         let fee_recipient_info = self.fee_recipient.to_account_info();
//         let curve_token_account_info = self.curve_token_account.to_account_info();
//         let seller_token_ata_info = self.seller_token_ata.to_account_info();

//         let bonding_curve = &mut self.bonding_curve;
//         let global_config = &self.global_config;

//         require!(!bonding_curve.is_completed, PumpError::CurveAlreadyCompleted);
//         require!(token_amount > 0, PumpError::InvalidAmount);

//         // Check seller has enough tokens
//         require!(
//             self.seller_token_ata.amount >= token_amount,
//             PumpError::InsufficientTokens
//         );

//         // Calculate SOL out using pump.fun formula (reverse of buy)
//         let sol_out = bonding_curve.calculate_sol_out(token_amount)?;

//         // Calculate fee
//         let fee_amount = sol_out
//             .checked_mul(global_config.fee_basis_point as u64)
//             .ok_or(PumpError::MathOverflow)?
//             .checked_div(10000)
//             .ok_or(PumpError::MathOverflow)?;

//         let sol_out_after_fee = sol_out
//             .checked_sub(fee_amount)
//             .ok_or(PumpError::MathOverflow)?;

//         // Check bonding curve has enough SOL
//         require!(
//             sol_out <= bonding_curve.real_sol_reserves,
//             PumpError::InsufficientSolReserves
//         );

//         // Transfer tokens from seller to bonding curve
//         token::transfer(
//             CpiContext::new(
//                 token_program_info,
//                 token::Transfer {
//                     from: seller_token_ata_info,
//                     to: curve_token_account_info,
//                     authority: seller_info.clone(),
//                 },
//             ),
//             token_amount,
//         )?;

//         // Transfer SOL from bonding curve to seller (after fee)
//         // Using signer seeds for PDA
//         let signer_seeds: &[&[&[u8]]] = &[&[
//             BondingCurve::SEED_PREFIX.as_bytes(),
//             &self.token_mint.key().to_bytes(),
//             &[bonding_curve.bump],
//         ]];

//         // Direct lamport transfer from PDA to seller
//         **bonding_curve_info.try_borrow_mut_lamports()? -= sol_out_after_fee;
//         **seller_info.try_borrow_mut_lamports()? += sol_out_after_fee;

//         // Transfer fee to fee recipient if any
//         if fee_amount > 0 {
//             **bonding_curve_info.try_borrow_mut_lamports()? -= fee_amount;
//             **fee_recipient_info.try_borrow_mut_lamports()? += fee_amount;
//         }

//         // Update bonding curve state
//         bonding_curve.real_token_reserves = bonding_curve
//             .real_token_reserves
//             .checked_add(token_amount)
//             .ok_or(PumpError::MathOverflow)?;

//         bonding_curve.real_sol_reserves = bonding_curve
//             .real_sol_reserves
//             .checked_sub(sol_out)
//             .ok_or(PumpError::MathOverflow)?;

//         bonding_curve.virtual_sol_reserves = bonding_curve
//             .virtual_sol_reserves
//             .checked_sub(sol_out)
//             .ok_or(PumpError::MathOverflow)?;

//         bonding_curve.virtual_token_reserves = bonding_curve
//             .virtual_token_reserves
//             .checked_add(token_amount)
//             .ok_or(PumpError::MathOverflow)?;

//         // Emit event
//         emit!(TradeEvent {
//             user: self.seller.key(),
//             mint: self.token_mint.key(),
//             sol_amount: sol_out_after_fee,
//             token_amount,
//             is_buy: false,
//             virtual_sol_reserves: bonding_curve.virtual_sol_reserves,
//             virtual_token_reserves: bonding_curve.virtual_token_reserves,
//             real_sol_reserves: bonding_curve.real_sol_reserves,
//         });

//         Ok(())
//     }
// }

// #[event]
// pub struct TradeEvent {
//     pub user: Pubkey,
//     pub mint: Pubkey,
//     pub sol_amount: u64,
//     pub token_amount: u64,
//     pub is_buy: bool,
//     pub virtual_sol_reserves: u64,
//     pub virtual_token_reserves: u64,
//     pub real_sol_reserves: u64,
// }