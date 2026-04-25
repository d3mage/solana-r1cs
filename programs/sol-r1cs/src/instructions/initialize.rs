use crate::{error::ErrorCode, state::Circuit};
use anchor_lang::prelude::*;

#[derive(Accounts)]
#[instruction(rows: u16, cols: u16)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
          init,
          payer = authority,
          space = Circuit::space(rows as usize, cols as usize),
          seeds = [b"circuit", authority.key().as_ref()],
          bump
      )]
    pub circuit: Account<'info, Circuit>,

    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<Initialize>,
    rows: u16,
    cols: u16,
    l: Vec<u16>,
    r: Vec<u16>,
    o: Vec<u16>,
) -> Result<()> {
    let expected = rows as usize * cols as usize;

    require!(l.len() == expected, ErrorCode::InvalidMatrixSize);
    require!(r.len() == expected, ErrorCode::InvalidMatrixSize);
    require!(o.len() == expected, ErrorCode::InvalidMatrixSize);

    let circuit = &mut ctx.accounts.circuit;
    circuit.authority = ctx.accounts.authority.key();
    circuit.rows = rows;
    circuit.cols = cols;
    circuit.l = l;
    circuit.r = r;
    circuit.o = o;

    Ok(())
}
