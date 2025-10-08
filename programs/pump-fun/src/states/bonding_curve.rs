use anchor_lang::prelude::*;


#[account]
pub struct BondingCurve {
    pub virtual_token_reserves: u64,
    pub virtual_sol_reserves: u64,
    pub real_token_reserves: u64,
    pub real_sol_reserves: u64,
    pub token_total_supply: u64,
    pub is_completed: bool,
    pub bump :u8,
}

impl<'info> BondingCurve {
    pub const SEED_PREFIX: &'static str = "bonding-curve";
    pub const LEN: usize = 8   // discriminator
            + 8   // virtual_token_reserves
            + 8   // virtual_sol_reserves
            + 8   // real_token_reserves
            + 8   // real_sol_reserves
            + 8   // token_total_supply
            + 1   // is_completed
            + 1   // bump
            + 5;  // padding/future proofing

    pub fn calculate_token_out(
        &self,
        sol_in: u64,
    )->u64{
      let rs = self.real_sol_reserves as u128;
      let rt = self.real_token_reserves as u128;
      let vs = self.virtual_sol_reserves as u128;
      let vt = self.virtual_token_reserves as u128;
      let ds = sol_in as u128; 

     // ΔT = (R_t + V_t) * ΔS / (R_s + V_s + ΔS)
     let numerator = (rt + vt) * ds;
     let denominator = (rs + vs + ds);
     let token_out =( numerator / denominator) as u64;
      return token_out;
    }
    pub fn calculate_sol_out(
        &self,
        token_in: u64,
    )->u64{
      let rs = self.real_sol_reserves as u128;
      let rt = self.real_token_reserves as u128;
      let vs = self.virtual_sol_reserves as u128;
      let vt = self.virtual_token_reserves as u128;
      let dt = token_in as u128; 
      // ΔS = (R_s + V_s) * ΔT / (R_t + V_t + ΔT)
      let numerator = (rs + vs) * dt;
      let denominator = (rt + vt + dt);
      let sol_out =( numerator / denominator) as u64;
      return sol_out;
    }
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
