use crate::state::poll::MAX_OPTIONS;
use anchor_lang::prelude::*;

#[account]
pub struct Voter {
    pub owner: Pubkey,
    pub poll: Pubkey,
    pub remaining_credits: u64,
    pub spent_credits: u64,
    pub votes_per_option: [u8; MAX_OPTIONS],
    pub bump: u8,
}

impl Voter {
    pub const INIT_SPACE: usize = 8 + 32 + 32 + 8 + 8 + MAX_OPTIONS + 1;
}
