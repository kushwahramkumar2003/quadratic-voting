use anchor_lang::prelude::*;

use crate::state::{Poll, Voter, MAX_OPTIONS};

#[derive(Accounts)]
pub struct RegisterVoter<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    pub poll: Account<'info, Poll>,
    #[account(
        init,
        payer = owner,
        space = Voter::INIT_SPACE,
        seeds = [b"voter", poll.key().as_ref(), owner.key().as_ref()],
        bump
    )]
    pub voter: Account<'info, Voter>,
    pub system_program: Program<'info, System>,
}

pub fn register_voter_handler(ctx: Context<RegisterVoter>, credits: u64) -> Result<()> {
    let voter = &mut ctx.accounts.voter;
    voter.owner = ctx.accounts.owner.key();
    voter.poll = ctx.accounts.poll.key();
    voter.remaining_credits = credits;
    voter.spent_credits = 0;
    voter.votes_per_option = [0; MAX_OPTIONS];
    voter.bump = ctx.bumps.voter;

    Ok(())
}
