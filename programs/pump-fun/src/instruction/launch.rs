use std::fmt::Result;

use crate::{
    consts::TOKEN_DECIMAL,
    states::{BondingCurve, GlobalConfig},
};
use anchor_lang::{prelude::*, solana_program::sysvar::SysvarId, system_program::System};
use anchor_spl::{
    associated_token::{AssociatedToken},
    metadata::{self, mpl_token_metadata::types::DataV2, Metadata},
    token::{self, spl_token::instruction::AuthorityType, Mint, Token, TokenAccount},
};

#[derive(Accounts)]
pub struct Launch<'info> {
    #[account(mut)]
    pub creator: Signer<'info>,

    #[account(
        seeds = [GlobalConfig::SEED_PREFIX.as_bytes()],
        bump,
    )]
    pub global_config: Account<'info, GlobalConfig>,
    #[account(
        init,
        payer = creator,
        mint::decimals = TOKEN_DECIMAL,
        mint::authority = global_config,
    )]
    pub token_mint: Box<Account<'info, Mint>>,  //Creates a brand new Mint account (your token)
    #[account(
        init,
        payer = creator,
        space = 8 + GlobalConfig::LEN,
        seeds = [GlobalConfig::SEED_PREFIX.as_bytes(), token_mint.key().as_ref()],
        bump,
    )]
    pub bonding_curve: Box<Account<'info, BondingCurve>>,
    #[account(
        init_if_needed,
        payer = creator,
        associated_token::mint = token_mint,
        associated_token::authority = bonding_curve,
    )]
    pub curve_token_account: Box<Account<'info, TokenAccount>>,//Holds all tokens initially minted.
    #[account(mut)]
    pub token_metadata_account :UncheckedAccount<'info>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub token_program: Program<'info, Token>,
    pub metadata_program: Program<'info, Metadata>,
    pub system_program: Program<'info, System>,
    #[account(address = Rent::id())]  
    rent: Sysvar<'info, Rent>, 


}
impl<'info> Launch<'info> {
    pub fn process(&mut self,name:String,symbol:String,uri:String,bump_config:u8)->Result{
       let bonding_curve =  &mut self.bonding_curve;
       let global_config =  &mut self.global_config;
         
        //init bonding curve pda
        bonding_curve.virtual_sol_reserve = global_config.initial_virtual_sol_reserve;
        bonding_curve.virtual_token_reserve = global_config.initial_virtual_token_reserve;
        bonding_curve.virtual_token_reserve = global_config.initial_real_token_reserve;
        bonding_curve.total_token_supply = global_config.total_token_supply;
        bonding_curve.is_completed = false;

        let signer_seeds:&[&[&[u8]]]= &[&[GlobalConfig::SEED_PREFIX.as_bytes(),&[bump_config]]];

        token::mint_to(
            CpiContext::new_with_signer(
                self.token_program.to_account_info(),
                token::MintTo{
                    mint:self.token_mint.to_account_info(),
                    to:self.curve_token_account.to_account_info(),
                    authority:global_config.to_account_info(),
                },
                signer_seeds,
                ),
            global_config.total_token_supply,
        );
        metadata::create_metadata_accounts_v3(
            CpiContext::new_with_signer(
                self.metadata_program.to_account_info(),
                metadata::CreateMetadataAccountsV3{
                    metadata:self.token_metadata_account.to_account_info(),
                    mint:self.token_mint.to_account_info(),
                    mint_authority:global_config.to_account_info(),
                    payer:self.creator.to_account_info(),
                    update_authority:global_config.to_account_info(),
                    system_program:self.system_program.to_account_info(),
                    rent:self.rent.to_account_info(),
                },
                signer_seeds,
            ),
            DataV2 {
                name,
                symbol,
                uri,
                seller_fee_basis_points: 0,
                creators: None,
                collection: None,
                uses: None,
            },
            false,
            true,
            None,
        );
        //revoke mint authority
        token::set_authority(
            CpiContext::new_with_signer(
                self.token_program.to_account_info(),
                token::SetAuthority{
                    current_authority:global_config.to_account_info(),
                    account_or_mint:self.token_mint.to_account_info(),
                },
                signer_seeds,
            ),
            AuthorityType::MintTokens,
            None,
        );
        Ok(())
    }
}