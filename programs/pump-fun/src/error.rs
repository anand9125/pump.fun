use anchor_lang::prelude::*;

#[error_code]
pub enum PumpFunError {
    #[msg("Not authorized address")]
    NotAuthorized,

}