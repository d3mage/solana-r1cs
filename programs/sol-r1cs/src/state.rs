use anchor_lang::prelude::*;

#[account]
pub struct Circuit {
    pub authority: Pubkey,
    pub rows: u16,
    pub cols: u16,
    pub l: Vec<u16>,
    pub r: Vec<u16>,
    pub o: Vec<u16>,
}

impl Circuit {
    pub fn space(rows: usize, cols: usize) -> usize {
        let n = rows * cols;
        8 + 32 + 2 + 2 + (4 + n * 2) + (4 + n * 2) + (4 + n * 2)
    }
}
