use anchor_lang::prelude::*;

declare_id!("D2A75rVHK8qn6tszisMxZFJxLM8DGVqe7xfvgzRmNA6j");

pub mod instructions;
pub mod state;

use instructions::*;

#[program]
pub mod quadratic_voting {
    use super::*;

    pub fn initialize_poll(
        ctx: Context<InitializePoll>,
        name: String,
        option_count: u8,
    ) -> Result<()> {
        initialize_poll::initialize_poll_handler(ctx, name, option_count)
    }

    pub fn register_voter(ctx: Context<RegisterVoter>, credits: u64) -> Result<()> {
        register_voter::register_voter_handler(ctx, credits)
    }

    pub fn cast_vote(ctx: Context<CastVote>, option_index: u8, votes_to_add: u8) -> Result<()> {
        cast_vote::cast_vote_handler(ctx, option_index, votes_to_add)
    }
}

#[error_code]
pub enum QuadraticVotingError {
    #[msg("Poll name is too long")]
    PollNameTooLong,
    #[msg("Option count must be greater than zero")]
    InvalidOptionCount,
    #[msg("Provided option index is out of bounds")]
    OptionOutOfBounds,
    #[msg("Vote count to add must be greater than zero")]
    InvalidVoteIncrement,
    #[msg("Not enough remaining credits")]
    InsufficientCredits,
    #[msg("Math overflow")]
    MathOverflow,
}
