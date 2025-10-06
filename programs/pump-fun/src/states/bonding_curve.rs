use anchor_lang::prelude::*;
#[account]
pub struct BondingCurve {
     pub virtual_token_reserve: u64,
     pub virtual_sol_reserve: u64,
     pub real_token_reserve: u64,
     pub real_sol_reserve: u64,
     pub total_token_supply: u64,
     pub is_completed:bool,
     pub token_mint: Pubkey,
     pub creator: Pubkey,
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
