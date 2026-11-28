use anchor_lang::prelude::*;

#[error_code]
pub enum PollError {
    #[msg("Question is too long")]
    QuestionTooLong,
    #[msg("Option label is too long")]
    LabelTooLong,
    #[msg("A poll needs between 2 and 4 options")]
    InvalidOptionCount,
    #[msg("Poll is closed")]
    PollClosed,
    #[msg("Invalid option")]
    InvalidOption,
}
