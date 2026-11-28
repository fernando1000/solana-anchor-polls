# On-chain Polls on Solana (Anchor + Rust)

Polls that live on the Solana blockchain, with one vote per wallet. The creator sets a question and 2 to 4 options, every wallet can vote once, and the creator can end the poll, after which nobody can vote. Built with **Anchor 1.2.2** and **Rust**, tested with **LiteSVM**, deployed to **devnet**, and used from a small **React + Vite** front end with a **Codama**-generated client and **@solana/kit**.

![Demo: creating a poll, voting with the Phantom wallet, a second vote from the same wallet being refused, and ending the poll on devnet](docs/demo.gif)

**Full video tutorial on YouTube (23 min):** https://youtu.be/75PbEef2Kks

---

## What it does

| Instruction   | What happens on-chain |
|---------------|-----------------------|
| `create_poll` | Creates a poll account at a PDA derived from the creator's wallet and a poll ID, with the question and 2 to 4 options. The creator pays the rent deposit. |
| `vote`        | Adds one vote to the chosen option and creates a vote receipt for this wallet and this poll. The voter pays for the receipt. Fails if the poll is closed, if the option doesn't exist, or if this wallet already voted in this poll. |
| `end_poll`    | Closes the poll. Only the creator can do it, and only once. |

Program ID on devnet: `BFVe9xSxpPQM3SCDbqbxpZ64KYQEJhBUm6PDfDKz3XSC`

## How "one vote per wallet" works

There's no list of voters that grows inside the poll. Each vote creates its own small account, a **vote receipt**, at an address derived from the poll **and** the voter:

```rust
#[account(
    init,
    payer = voter,
    space = 8 + VoteReceipt::INIT_SPACE,
    seeds = [VOTE_SEED, poll.key().as_ref(), voter.key().as_ref()],
    bump
)]
pub receipt: Account<'info, VoteReceipt>,
```

- **The address is the rule:** the same wallet voting twice in the same poll leads to the same address, and `init` fails because the account is already in use. No loop, no lookup.
- **Composite seeds matter:** with only `[VOTE_SEED, voter]`, a wallet that voted in one poll couldn't vote in any other poll, because the address would already exist. Adding the poll to the seeds gives one receipt per (poll, voter) pair. The video shows this bug happening and the fix.
- **The poll** is a PDA from `["poll", creator, poll_id]`, so one wallet can create many polls.

The poll account keeps the options and their counts, with the space reserved up front:

```rust
#[account]
#[derive(InitSpace)]
pub struct Poll {
    pub creator: Pubkey,
    pub poll_id: u64,
    #[max_len(80)]
    pub question: String,
    #[max_len(4)]
    pub options: Vec<PollOption>, // each option: label (max 32 bytes) + votes
    pub status: PollStatus,       // enum: Open or Closed
    pub total_votes: u64,
    pub bump: u8,
}
```

## Validation and errors

- Custom `constraint`s on the accounts, each with its own error: the poll must be `Open` (`PollClosed`), and the option index must exist (`InvalidOption`). The option comes from the instruction argument, read with `#[instruction(option: u8)]`.
- `has_one = creator` on `end_poll`: only the wallet that created the poll can end it.
- `require!` in `create_poll`: question up to 80 bytes, 2 to 4 options, each label up to 32 bytes.
- Vote counts use `checked_add`, so an overflow fails instead of wrapping.

## Tests (LiteSVM, in Rust)

The tests run the compiled program inside a fast in-process Solana runtime, with two wallets, Alice and Bob:

- `one_vote_per_wallet_per_poll`: both vote, a second vote from Alice fails with "already in use", and Alice can still vote in a second poll
- `option_out_of_range_fails`
- `only_the_creator_can_end_a_poll`: Bob trying to end Alice's poll, which must fail
- `a_closed_poll_rejects_votes_and_a_second_end`
- `five_options_fail`

## Project structure

```
programs/solana_polls/
  src/
    lib.rs                    # program entry point and instructions
    constants.rs              # POLL_SEED, VOTE_SEED and size limits
    error.rs                  # custom errors
    state/poll.rs             # the Poll account, PollOption and PollStatus
    state/vote_receipt.rs     # one receipt per (poll, voter)
    instructions/             # create_poll, vote, end_poll
  tests/test_solana_polls.rs  # LiteSVM tests
app/                          # React + Vite front end
  src/generated/              # client generated from the IDL with Codama
  src/polls.ts                # RPC calls (getProgramAccounts filtered by discriminator) and transactions
  src/Polls.tsx               # the UI: new poll form, results bars, vote and end buttons
  src/wallet.tsx              # Wallet Standard connect button (Phantom and others)
```

## Running it

### Requirements

- Rust (the toolchain is pinned in `rust-toolchain.toml`)
- Solana CLI 3.x (Agave) and Anchor CLI 1.2.2 (via `avm`)
- Node.js 24 and npm
- A wallet such as Phantom, set to devnet

### Program

```bash
anchor build
anchor test          # runs the LiteSVM tests (cargo test)
```

To deploy your own copy, use your own program ID:

```bash
anchor keys sync         # writes your program keypair's address into lib.rs and Anchor.toml
anchor build --arch v2   # devnet doesn't run SBPF v3 yet
solana airdrop 2 --url devnet
anchor deploy            # the cluster is set to devnet in Anchor.toml
```

### Front end

```bash
cd app
npm install
npx codama run js    # regenerates the client from target/idl/solana_polls.json
npm run dev
```

Open the local URL, connect your wallet on devnet, and create a poll. The RPC endpoint defaults to `https://api.devnet.solana.com` and can be changed with `VITE_RPC_URL`.

---

Made by Fernando Santos · [YouTube tutorial](https://youtu.be/75PbEef2Kks) · [LinkedIn](https://www.linkedin.com/in/fernando-blockchain)
