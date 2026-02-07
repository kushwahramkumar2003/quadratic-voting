use anchor_lang::prelude::*;

pub const MAX_NAME_LEN: usize = 64;
pub const MAX_OPTIONS: usize = 16;

#[account]
pub struct Poll {
    pub authority: Pubkey,
    pub name: String,
    pub option_count: u8,
    pub votes: [u64; MAX_OPTIONS],
    pub bump: u8,
}

impl Poll {
    pub const INIT_SPACE: usize = 8 + 32 + 4 + MAX_NAME_LEN + 1 + (8 * MAX_OPTIONS) + 1;
}
