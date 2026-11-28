use anchor_lang::prelude::*;

use crate::{constants::*, error::PollError, state::*};

#[derive(Accounts)]
#[instruction(option: u8)]
pub struct Vote<'info> {
    #[account(mut)]
    pub voter: Signer<'info>,
    #[account(
        mut,
        seeds = [POLL_SEED, poll.creator.as_ref(), &poll.poll_id.to_le_bytes()],
        bump = poll.bump,
        constraint = poll.status == PollStatus::Open @ PollError::PollClosed,
        constraint = (option as usize) < poll.options.len() @ PollError::InvalidOption
    )]
    pub poll: Account<'info, Poll>,
    #[account(
        init,
        payer = voter,
        space = 8 + VoteReceipt::INIT_SPACE,
        seeds = [VOTE_SEED, poll.key().as_ref(), voter.key().as_ref()],
        bump
    )]
    pub receipt: Account<'info, VoteReceipt>,
    pub system_program: Program<'info, System>,
}

pub fn handle_vote(ctx: Context<Vote>, option: u8) -> Result<()> {
    let poll = &mut ctx.accounts.poll;
    let chosen = &mut poll.options[option as usize];
    chosen.votes = chosen
        .votes
        .checked_add(1)
        .ok_or(ProgramError::ArithmeticOverflow)?;
    poll.total_votes = poll
        .total_votes
        .checked_add(1)
        .ok_or(ProgramError::ArithmeticOverflow)?;

    let receipt = &mut ctx.accounts.receipt;
    receipt.poll = poll.key();
    receipt.voter = ctx.accounts.voter.key();
    receipt.option = option;
    receipt.bump = ctx.bumps.receipt;
    Ok(())
}
