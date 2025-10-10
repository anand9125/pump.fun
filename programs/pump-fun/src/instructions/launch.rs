use crate::{
    consts::TOKEN_DECIMAL,
    states::{BondingCurve, Config},
};
use anchor_lang::{prelude::*, solana_program::sysvar::SysvarId, system_program};
use anchor_spl::{
    associated_token::{self, AssociatedToken},
    metadata::{self, Metadata},
    token::{self, spl_token::instruction::AuthorityType, Mint, Token, TokenAccount},
};
use anchor_spl::metadata::mpl_token_metadata::types::DataV2;

#[derive(Accounts)]
pub struct Launch<'info> {
    #[account(mut)]
    pub creator: Signer<'info>,

    #[account(
        seeds = [Config::SEED_PREFIX.as_bytes()],
        bump,
    )]
    pub global_config:Account<'info, Config>,

    #[account(
        init,
        payer = creator,
        mint::decimals = TOKEN_DECIMAL,
        mint::authority = global_config.key(),
    )]
    pub token_mint: Account<'info, Mint>,

    #[account(
        init,
        payer = creator,
        space = 8 + BondingCurve::LEN,
        seeds = [BondingCurve::SEED_PREFIX.as_bytes(), &token_mint.key().to_bytes()],
        bump
    )]
    pub bonding_curve: Account<'info, BondingCurve>,

    #[account(
        init,
        payer = creator,
        associated_token::mint = token_mint,
        associated_token::authority = bonding_curve
    )]
    pub curve_token_account:Account<'info, TokenAccount>,
    /// CHECK: This account is unchecked because the Metaplex Metadata program
    #[account(mut)]
    pub token_metadata_account: UncheckedAccount<'info>,

    #[account(address = token::ID)]
    pub token_program: Program<'info, Token>,

    #[account(address = associated_token::ID)]
    pub associated_token_program: Program<'info, AssociatedToken>,

    #[account(address = metadata::ID)]
    pub metadata_program: Program<'info, Metadata>,

    #[account(address = system_program::ID)]
    pub system_program: Program<'info, System>,

    #[account(address = Rent::id())]
    pub rent: Sysvar<'info, Rent>,
}

impl<'info> Launch<'info> {
    pub fn process(
        &mut self,
        name: String,
        symbol: String,
        uri: String,
        bumps: &LaunchBumps,
    ) -> Result<()> {
        let bonding_curve = &mut self.bonding_curve;
        let global_config = &self.global_config;

        // Initialize bonding curve PDA
        bonding_curve.virtual_token_reserves = global_config.initial_virtual_token_reserves;
        bonding_curve.virtual_sol_reserves = global_config.initial_virtual_sol_reserves;
        bonding_curve.real_token_reserves = global_config.initial_real_token_reserves;
        bonding_curve.real_sol_reserves = 0;
        bonding_curve.token_total_supply = global_config.total_token_supply;
        bonding_curve.is_completed = false;
        bonding_curve.bump = bumps.bonding_curve;

        // Global config seeds for signing CPIs
        let global_config_seeds: &[&[&[u8]]] = &[&[Config::SEED_PREFIX.as_bytes(), &[bumps.global_config]]];

        // Mint tokens to curve
        token::mint_to(
            CpiContext::new_with_signer(
                self.token_program.to_account_info(),
                token::MintTo {
                    mint: self.token_mint.to_account_info(),
                    to: self.curve_token_account.to_account_info(),
                    authority: global_config.to_account_info(),
                },
                global_config_seeds,
            ),
            global_config.total_token_supply,
        )?;

        // Create token metadata
        metadata::create_metadata_accounts_v3(
            CpiContext::new_with_signer(
                self.metadata_program.to_account_info(),
                metadata::CreateMetadataAccountsV3 {
                    metadata: self.token_metadata_account.to_account_info(),
                    mint: self.token_mint.to_account_info(),
                    mint_authority: global_config.to_account_info(),
                    payer: self.creator.to_account_info(),
                    update_authority: global_config.to_account_info(),
                    system_program: self.system_program.to_account_info(),
                    rent: self.rent.to_account_info(),
                },
                global_config_seeds,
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
        )?;

        // Revoke mint authority
        token::set_authority(
            CpiContext::new_with_signer(
                self.token_program.to_account_info(),
                token::SetAuthority {
                    current_authority: global_config.to_account_info(),
                    account_or_mint: self.token_mint.to_account_info(),
                },
                global_config_seeds,
            ),
            AuthorityType::MintTokens,
            None,
        )?;

        Ok(())
    }
}
