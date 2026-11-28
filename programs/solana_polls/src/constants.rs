use anchor_lang::prelude::*;

#[constant]
pub const POLL_SEED: &[u8] = b"poll";

#[constant]
pub const VOTE_SEED: &[u8] = b"vote";

pub const MAX_OPTIONS: usize = 4;
pub const MAX_QUESTION_LEN: usize = 80;
pub const MAX_LABEL_LEN: usize = 32;
