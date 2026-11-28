use anchor_lang::prelude::*;

use crate::{constants::*, error::PollError, state::*};

#[derive(Accounts)]
pub struct EndPoll<'info> {
    pub creator: Signer<'info>,
    #[account(
        mut,
        has_one = creator,
        seeds = [POLL_SEED, poll.creator.as_ref(), &poll.poll_id.to_le_bytes()],
        bump = poll.bump,
        constraint = poll.status == PollStatus::Open @ PollError::PollClosed
    )]
    pub poll: Account<'info, Poll>,
}

pub fn handle_end_poll(ctx: Context<EndPoll>) -> Result<()> {
    ctx.accounts.poll.status = PollStatus::Closed;
    Ok(())
}
