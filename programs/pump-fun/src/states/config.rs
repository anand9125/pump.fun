use anchor_lang::prelude::*;

#[account]
pub struct Config {
    pub authority: Pubkey,     
    pub fee_recipient: Pubkey, 
    pub curve_limit: u64,
    pub fee_basis_point: u16,

    pub initial_virtual_token_reserves: u64,
    pub initial_virtual_sol_reserves: u64,
    pub initial_real_token_reserves: u64,
    pub total_token_supply: u64,

    pub buy_fee_percent: f64,
    pub sell_fee_percent: f64,
    pub migration_fee_percent: f64,
    pub payment_mint: Pubkey,

    pub migration_threshold_sol: u64,
}

impl Config {
    pub const SEED_PREFIX: &'static str = "global-config";
     pub const LEN: usize = 8  // discriminator
        + 32  // authority
        + 32  // fee_recipient
        + 8   // curve_limit
        + 2   // fee_basis_point
        + 8   // initial_virtual_token_reserves
        + 8   // initial_virtual_sol_reserves
        + 8   // initial_real_token_reserves
        + 8   // total_token_supply
        + 8   // buy_fee_percent
        + 8   // sell_fee_percent
        + 8   // migration_fee_percent
        + 32  // payment_mint
        + 8   // migration_threshold_sol
        + 16; // padding / future fields
}





// Real reserves: actual on-chain balances in the curve’s accounts.
// Virtual reserves: invisible reserves that stabilize price and smooth volatility.
// | Field                                 | Purpose                                                                  |
// | ------------------------------------- | ------------------------------------------------------------------------ |
// | `authority: Pubkey`                   | Who is allowed to update this config (admin).                            |
// | `fee_recipient: Pubkey`               | Wallet where platform fees (buy/sell/migration) are sent.                |
// | `curve_limit: u64`                    | Maximum lamports (SOL) the bonding curve can collect before migration.   |
// | `initial_virtual_token_reserves: u64` | Virtual token reserve for the bonding curve (helps price start higher).  |
// | `initial_virtual_sol_reserves: u64`   | Virtual SOL reserve for the bonding curve (helps price start higher).    |
// | `initial_real_token_reserves: u64`    | Number of real tokens added to the curve initially (before buyers come). |
// | `total_token_supply: u64`             | Total supply of the token (like 1B).                                     |
// | `buy_fee_percent: f64`                | Platform fee % charged when someone buys tokens.                         |
// | `sell_fee_percent: f64`               | Platform fee % charged when someone sells tokens.                        |
// | `migration_fee_percent: f64`          | Fee % charged when migrating liquidity to Raydium pool.                  |
// **new field**: the mint the buyer pays with like we only wanr solana