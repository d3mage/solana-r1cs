use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("PrimeField modulus must be prime")]
    NonPrimeFieldModulus,
}
