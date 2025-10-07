use anchor_lang::prelude::*;
use anchor_spl::token::Mint;

use crate::errors::PumpError;

#[account]
pub struct BondingCurve {
    pub virtual_token_reserves: u64,
    pub virtual_sol_reserves: u64,
    pub real_token_reserves: u64,
    pub real_sol_reserves: u64,
    pub token_total_supply: u64,
    pub is_completed: bool,
}

impl<'info> BondingCurve {
    pub const SEED_PREFIX: &'static str = "bonding-curve";
    pub const LEN: usize = 8 * 5 + 1;

}

// Virtual reserves (virtual_token_reserves, virtual_sol_reserves)
// → Needed for the bonding curve price formula (pre-seeded liquidity that shapes early price).
// Real reserves (real_token_reserves, real_sol_reserves)
// → Tracks actual token/SOL that entered the pool through buys/sells.
// Total supply (token_total_supply)
// → Lets you track % bought out of the curve.
// Completion flag (is_completed)
// → Marks when curve ends (migration to Raydium starts).
//→ token_mint=>So you know which token this curve is for.
