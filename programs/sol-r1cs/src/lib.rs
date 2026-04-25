pub mod constants;
pub mod error;
pub mod field;
pub mod instructions;
pub mod r1cs;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use field::*;
pub use instructions::*;
pub use r1cs::*;
pub use state::*;

declare_id!("G6jvBa6f98AESVyMdpgwLm8cZQSYismh4NVf7AfjidFe");

#[program]
pub mod sol_r1cs {
    use super::*;

    pub fn initialize(
        ctx: Context<Initialize>,
        l: Vec<Vec<u16>>,
        r: Vec<Vec<u16>>,
        o: Vec<Vec<u16>>,
    ) -> Result<()> {
        initialize::handler(ctx, l, r, o)
    }
}
