use anchor_lang::prelude::*;

#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Eq, InitSpace)]
pub enum PollStatus {
    Open,
    Closed,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, InitSpace)]
pub struct PollOption {
    #[max_len(32)]
    pub label: String,
    pub votes: u64,
}

#[account]
#[derive(InitSpace)]
pub struct Poll {
    pub creator: Pubkey,
    pub poll_id: u64,
    #[max_len(80)]
    pub question: String,
    #[max_len(4)]
    pub options: Vec<PollOption>,
    pub status: PollStatus,
    pub total_votes: u64,
    pub bump: u8,
}
