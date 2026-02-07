use anchor_lang::prelude::*;

use crate::{
    state::{Poll, MAX_NAME_LEN, MAX_OPTIONS},
    QuadraticVotingError,
};

#[derive(Accounts)]
#[instruction(name: String)]
pub struct InitializePoll<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    #[account(
        init,
        payer = authority,
        space = Poll::INIT_SPACE,
        seeds = [b"poll", authority.key().as_ref(), name.as_bytes()],
        bump
    )]
    pub poll: Account<'info, Poll>,
    pub system_program: Program<'info, System>,
}

pub fn initialize_poll_handler(
    ctx: Context<InitializePoll>,
    name: String,
    option_count: u8,
) -> Result<()> {
    require!(
        name.len() <= MAX_NAME_LEN,
        QuadraticVotingError::PollNameTooLong
    );
    require!(
        option_count > 0 && option_count as usize <= MAX_OPTIONS,
        QuadraticVotingError::InvalidOptionCount
    );

    let poll = &mut ctx.accounts.poll;
    poll.authority = ctx.accounts.authority.key();
    poll.name = name;
    poll.option_count = option_count;
    poll.votes = [0; MAX_OPTIONS];
    poll.bump = ctx.bumps.poll;

    Ok(())
}
