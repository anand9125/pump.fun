use anchor_lang::prelude::*;


#[account]
pub struct GlobalConfig {
    pub authority: Pubkey,
    pub fee_reciptent: Pubkey,
    pub curve_limit: u64,
    pub initial_virtual_token_reserve: u64,  
    pub initial_virtual_sol_reserve: u64,
    pub initial_real_token_reserve: u64,
    pub total_token_supply: u64,
    pub buy_fee_percent: u64,
    pub sell_fee_percent: u64,
    pub migration_fee_percent: u64,
}

impl GlobalConfig {
    pub const SEED_PREFIX: &'static str = "global_config";
    pub const LEN: usize = 32 + 32 + 8 + 8 * 4 + 8 * 3;
}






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
