pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;

declare_id!("BFVe9xSxpPQM3SCDbqbxpZ64KYQEJhBUm6PDfDKz3XSC");

#[program]
pub mod solana_polls {
    use super::*;

    pub fn create_poll(
        ctx: Context<CreatePoll>,
        poll_id: u64,
        question: String,
        options: Vec<String>,
    ) -> Result<()> {
        handle_create_poll(ctx, poll_id, question, options)
    }

    pub fn vote(ctx: Context<Vote>, option: u8) -> Result<()> {
        handle_vote(ctx, option)
    }

    pub fn end_poll(ctx: Context<EndPoll>) -> Result<()> {
        handle_end_poll(ctx)
    }
}
