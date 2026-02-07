use anchor_lang::prelude::*;

use crate::{
    state::{Poll, Voter},
    QuadraticVotingError,
};

#[derive(Accounts)]
pub struct CastVote<'info> {
    pub owner: Signer<'info>,
    #[account(mut)]
    pub poll: Account<'info, Poll>,
    #[account(
        mut,
        seeds = [b"voter", poll.key().as_ref(), owner.key().as_ref()],
        bump = voter.bump,
        has_one = owner,
        has_one = poll
    )]
    pub voter: Account<'info, Voter>,
}

pub fn cast_vote_handler(ctx: Context<CastVote>, option_index: u8, votes_to_add: u8) -> Result<()> {
    require!(
        option_index < ctx.accounts.poll.option_count,
        QuadraticVotingError::OptionOutOfBounds
    );
    require!(votes_to_add > 0, QuadraticVotingError::InvalidVoteIncrement);

    let voter = &mut ctx.accounts.voter;
    let poll = &mut ctx.accounts.poll;
    let idx = option_index as usize;

    let old_votes = voter.votes_per_option[idx] as u64;
    let additional_votes = votes_to_add as u64;
    let new_votes = old_votes
        .checked_add(additional_votes)
        .ok_or(QuadraticVotingError::MathOverflow)?;

    let old_cost = old_votes
        .checked_mul(old_votes)
        .ok_or(QuadraticVotingError::MathOverflow)?;
    let new_cost = new_votes
        .checked_mul(new_votes)
        .ok_or(QuadraticVotingError::MathOverflow)?;
    let incremental_cost = new_cost
        .checked_sub(old_cost)
        .ok_or(QuadraticVotingError::MathOverflow)?;

    require!(
        voter.remaining_credits >= incremental_cost,
        QuadraticVotingError::InsufficientCredits
    );

    voter.remaining_credits = voter
        .remaining_credits
        .checked_sub(incremental_cost)
        .ok_or(QuadraticVotingError::MathOverflow)?;
    voter.spent_credits = voter
        .spent_credits
        .checked_add(incremental_cost)
        .ok_or(QuadraticVotingError::MathOverflow)?;
    voter.votes_per_option[idx] = new_votes as u8;

    poll.votes[idx] = poll.votes[idx]
        .checked_add(additional_votes)
        .ok_or(QuadraticVotingError::MathOverflow)?;

    Ok(())
}
