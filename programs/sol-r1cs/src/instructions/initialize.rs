use crate::{error::ErrorCode, state::Circuit};
use anchor_lang::prelude::*;

fn inferred_rows(matrix: &[Vec<u16>]) -> usize {
    matrix.len()
}

fn inferred_cols(matrix: &[Vec<u16>]) -> usize {
    matrix.first().map(Vec::len).unwrap_or(0)
}

fn derive_shape(
    l: &[Vec<u16>],
    r: &[Vec<u16>],
    o: &[Vec<u16>],
) -> Result<(u16, u16)> {
    let rows = inferred_rows(l);
    let cols = inferred_cols(l);

    require!(rows > 0, ErrorCode::InvalidMatrixSize);
    require!(cols > 0, ErrorCode::InvalidMatrixSize);
    require!(inferred_rows(r) == rows, ErrorCode::InvalidMatrixSize);
    require!(inferred_rows(o) == rows, ErrorCode::InvalidMatrixSize);
    require!(l.iter().all(|row| row.len() == cols), ErrorCode::InvalidMatrixSize);
    require!(r.iter().all(|row| row.len() == cols), ErrorCode::InvalidMatrixSize);
    require!(o.iter().all(|row| row.len() == cols), ErrorCode::InvalidMatrixSize);

    let rows = u16::try_from(rows).map_err(|_| error!(ErrorCode::InvalidMatrixSize))?;
    let cols = u16::try_from(cols).map_err(|_| error!(ErrorCode::InvalidMatrixSize))?;

    Ok((rows, cols))
}

#[derive(Accounts)]
#[instruction(l: Vec<Vec<u16>>, r: Vec<Vec<u16>>, o: Vec<Vec<u16>>)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
          init,
          payer = authority,
          space = Circuit::space(inferred_rows(&l), inferred_cols(&l)),
          seeds = [b"circuit", authority.key().as_ref()],
          bump
      )]
    pub circuit: Account<'info, Circuit>,

    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<Initialize>,
    l: Vec<Vec<u16>>,
    r: Vec<Vec<u16>>,
    o: Vec<Vec<u16>>,
) -> Result<()> {
    let (rows, cols) = derive_shape(&l, &r, &o)?;

    let circuit = &mut ctx.accounts.circuit;
    circuit.authority = ctx.accounts.authority.key();
    circuit.rows = rows;
    circuit.cols = cols;
    circuit.l = l.into_iter().flatten().collect();
    circuit.r = r.into_iter().flatten().collect();
    circuit.o = o.into_iter().flatten().collect();

    Ok(())
}
