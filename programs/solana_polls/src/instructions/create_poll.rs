use anchor_lang::prelude::*;

use crate::{constants::*, error::PollError, state::*};

#[derive(Accounts)]
#[instruction(poll_id: u64)]
pub struct CreatePoll<'info> {
    #[account(mut)]
    pub creator: Signer<'info>,
    #[account(
        init,
        payer = creator,
        space = 8 + Poll::INIT_SPACE,
        seeds = [POLL_SEED, creator.key().as_ref(), &poll_id.to_le_bytes()],
        bump
    )]
    pub poll: Account<'info, Poll>,
    pub system_program: Program<'info, System>,
}

pub fn handle_create_poll(
    ctx: Context<CreatePoll>,
    poll_id: u64,
    question: String,
    options: Vec<String>,
) -> Result<()> {
    require!(
        question.len() <= MAX_QUESTION_LEN,
        PollError::QuestionTooLong
    );
    require!(
        (2..=MAX_OPTIONS).contains(&options.len()),
        PollError::InvalidOptionCount
    );
    require!(
        options.iter().all(|label| label.len() <= MAX_LABEL_LEN),
        PollError::LabelTooLong
    );

    let poll = &mut ctx.accounts.poll;
    poll.creator = ctx.accounts.creator.key();
    poll.poll_id = poll_id;
    poll.question = question;
    poll.options = options
        .into_iter()
        .map(|label| PollOption { label, votes: 0 })
        .collect();
    poll.status = PollStatus::Open;
    poll.total_votes = 0;
    poll.bump = ctx.bumps.poll;
    Ok(())
}
