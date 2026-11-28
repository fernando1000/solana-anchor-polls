use {
    anchor_lang::{
        error::ErrorCode, prelude::Pubkey, solana_program::instruction::Instruction,
        system_program, AccountDeserialize, InstructionData, ToAccountMetas,
    },
    litesvm::{types::TransactionResult, LiteSVM},
    solana_keypair::Keypair,
    solana_message::{Message, VersionedMessage},
    solana_polls::{
        accounts, error::PollError, instruction, Poll, VoteReceipt, POLL_SEED, VOTE_SEED,
    },
    solana_signer::Signer,
    solana_transaction::versioned::VersionedTransaction,
};

const ONE_SOL: u64 = 1_000_000_000;

// A fresh runtime with our program loaded, and two funded wallets: Alice and Bob.
fn setup() -> (LiteSVM, Keypair, Keypair) {
    let mut svm = LiteSVM::new();
    let program = include_bytes!(concat!(
        env!("CARGO_TARGET_TMPDIR"),
        "/../deploy/solana_polls.so"
    ));
    svm.add_program(solana_polls::id(), program).unwrap();
    let alice = Keypair::new();
    let bob = Keypair::new();
    svm.airdrop(&alice.pubkey(), 10 * ONE_SOL).unwrap();
    svm.airdrop(&bob.pubkey(), 10 * ONE_SOL).unwrap();
    (svm, alice, bob)
}

// Same seeds as the program.
fn poll_pda(creator: &Pubkey, poll_id: u64) -> Pubkey {
    let seeds: &[&[u8]] = &[POLL_SEED, creator.as_ref(), &poll_id.to_le_bytes()];
    Pubkey::find_program_address(seeds, &solana_polls::id()).0
}

fn receipt_pda(poll: &Pubkey, voter: &Pubkey) -> Pubkey {
    let seeds: &[&[u8]] = &[VOTE_SEED, poll.as_ref(), voter.as_ref()];
    Pubkey::find_program_address(seeds, &solana_polls::id()).0
}

fn send(
    svm: &mut LiteSVM,
    signer: &Keypair,
    data: impl InstructionData,
    accounts: impl ToAccountMetas,
) -> TransactionResult {
    let ix = Instruction::new_with_bytes(
        solana_polls::id(),
        &data.data(),
        accounts.to_account_metas(None),
    );
    svm.expire_blockhash();
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[ix], Some(&signer.pubkey()), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[signer]).unwrap();
    svm.send_transaction(tx)
}

fn create_poll(
    svm: &mut LiteSVM,
    creator: &Keypair,
    poll_id: u64,
    question: &str,
    options: &[&str],
) -> TransactionResult {
    let accounts = accounts::CreatePoll {
        creator: creator.pubkey(),
        poll: poll_pda(&creator.pubkey(), poll_id),
        system_program: system_program::ID,
    };
    let data = instruction::CreatePoll {
        poll_id,
        question: question.to_string(),
        options: options.iter().map(|label| label.to_string()).collect(),
    };
    send(svm, creator, data, accounts)
}

fn vote(svm: &mut LiteSVM, voter: &Keypair, poll: &Pubkey, option: u8) -> TransactionResult {
    let accounts = accounts::Vote {
        voter: voter.pubkey(),
        poll: *poll,
        receipt: receipt_pda(poll, &voter.pubkey()),
        system_program: system_program::ID,
    };
    send(svm, voter, instruction::Vote { option }, accounts)
}

// `signer` may be the creator, or someone else trying to end the poll.
fn end_poll(svm: &mut LiteSVM, signer: &Keypair, poll: &Pubkey) -> TransactionResult {
    let accounts = accounts::EndPoll {
        creator: signer.pubkey(),
        poll: *poll,
    };
    send(svm, signer, instruction::EndPoll {}, accounts)
}

fn fetch<T: AccountDeserialize>(svm: &LiteSVM, address: &Pubkey) -> T {
    let account = svm.get_account(address).unwrap();
    T::try_deserialize(&mut account.data.as_slice()).unwrap()
}

fn assert_error(result: TransactionResult, error: impl Into<u32>) {
    let logs = result.unwrap_err().meta.logs.join("\n");
    let number = format!("Error Number: {}.", error.into());
    assert!(logs.contains(&number), "expected {number}\n{logs}");
}

fn assert_logs_contain(result: TransactionResult, text: &str) {
    let logs = result.unwrap_err().meta.logs.join("\n");
    assert!(logs.contains(text), "expected {text:?}\n{logs}");
}

#[test]
fn one_vote_per_wallet_per_poll() {
    let (mut svm, alice, bob) = setup();
    let options = ["Go", "Rust", "Zig"];
    create_poll(&mut svm, &alice, 1, "Best language?", &options).unwrap();
    let poll = poll_pda(&alice.pubkey(), 1);

    vote(&mut svm, &alice, &poll, 1).unwrap();
    vote(&mut svm, &bob, &poll, 1).unwrap();

    let state: Poll = fetch(&svm, &poll);
    assert_eq!(state.options[1].votes, 2);
    assert_eq!(state.total_votes, 2);
    let receipt: VoteReceipt = fetch(&svm, &receipt_pda(&poll, &alice.pubkey()));
    assert_eq!(receipt.poll, poll);
    assert_eq!(receipt.option, 1);

    let result = vote(&mut svm, &alice, &poll, 0);
    assert_logs_contain(result, "already in use");

    create_poll(&mut svm, &alice, 2, "Best editor?", &["VS Code", "Vim"]).unwrap();
    let second = poll_pda(&alice.pubkey(), 2);
    vote(&mut svm, &alice, &second, 0).unwrap();
}

#[test]
fn option_out_of_range_fails() {
    let (mut svm, alice, _) = setup();
    create_poll(&mut svm, &alice, 1, "Pick one", &["A", "B", "C"]).unwrap();
    let poll = poll_pda(&alice.pubkey(), 1);

    let result = vote(&mut svm, &alice, &poll, 3);

    assert_error(result, PollError::InvalidOption);
}

#[test]
fn only_the_creator_can_end_a_poll() {
    let (mut svm, alice, bob) = setup();
    create_poll(&mut svm, &alice, 1, "Pick one", &["A", "B"]).unwrap();
    let poll = poll_pda(&alice.pubkey(), 1);

    let result = end_poll(&mut svm, &bob, &poll);

    assert_error(result, ErrorCode::ConstraintHasOne);
}

#[test]
fn a_closed_poll_rejects_votes_and_a_second_end() {
    let (mut svm, alice, bob) = setup();
    create_poll(&mut svm, &alice, 1, "Pick one", &["A", "B"]).unwrap();
    let poll = poll_pda(&alice.pubkey(), 1);
    end_poll(&mut svm, &alice, &poll).unwrap();

    let result = vote(&mut svm, &bob, &poll, 0);
    assert_error(result, PollError::PollClosed);

    let result = end_poll(&mut svm, &alice, &poll);
    assert_error(result, PollError::PollClosed);
}

#[test]
fn five_options_fail() {
    let (mut svm, alice, _) = setup();

    let result = create_poll(&mut svm, &alice, 1, "Pick one", &["A", "B", "C", "D", "E"]);

    assert_error(result, PollError::InvalidOptionCount);
}
