import {
  appendTransactionMessageInstruction,
  compileTransaction,
  createSolanaRpc,
  createTransactionMessage,
  getBase58Decoder,
  getBase64EncodedWireTransaction,
  getBase64Encoder,
  pipe,
  setTransactionMessageFeePayerSigner,
  setTransactionMessageLifetimeUsingBlockhash,
  signAndSendTransactionMessageWithSigners,
  type Address,
  type Base58EncodedBytes,
  type Instruction,
  type Signature,
  type TransactionSendingSigner,
} from "@solana/kit";
import {
  fetchMaybeVoteReceipt,
  findReceiptPda,
  getCreatePollInstructionAsync,
  getEndPollInstruction,
  getPollDecoder,
  getVoteInstructionAsync,
  POLL_DISCRIMINATOR,
  SOLANA_POLLS_PROGRAM_ADDRESS,
} from "./generated";

export const RPC_URL = import.meta.env.VITE_RPC_URL ?? "https://api.devnet.solana.com";
export const rpc = createSolanaRpc(RPC_URL);

// Builds a transaction with one instruction and simulates it first: if the program
// would reject it, the wallet never opens. Then the wallet signs and sends it,
// and we wait until the network confirms it.
async function send(signer: TransactionSendingSigner, instruction: Instruction) {
  const { value: blockhash } = await rpc.getLatestBlockhash().send();
  const message = pipe(
    createTransactionMessage({ version: 0 }),
    (m) => setTransactionMessageFeePayerSigner(signer, m),
    (m) => setTransactionMessageLifetimeUsingBlockhash(blockhash, m),
    (m) => appendTransactionMessageInstruction(instruction, m),
  );
  const unsigned = getBase64EncodedWireTransaction(compileTransaction(message));
  const { value: simulation } = await rpc
    .simulateTransaction(unsigned, { encoding: "base64", sigVerify: false })
    .send();
  if (simulation.err) throw new Error(errorMessage(simulation.logs));
  const signature = getBase58Decoder().decode(
    await signAndSendTransactionMessageWithSigners(message),
  ) as Signature;
  for (let i = 0; i < 60; i++) {
    const { value } = await rpc.getSignatureStatuses([signature]).send();
    if (value[0]?.err) throw new Error(JSON.stringify(value[0].err));
    if (value[0]?.confirmationStatus === "confirmed") return signature;
    if (value[0]?.confirmationStatus === "finalized") return signature;
    await new Promise((resolve) => setTimeout(resolve, 500));
  }
  throw new Error(`Transaction not confirmed: ${signature}`);
}

// Every account of our program that starts with the Poll discriminator.
export async function listPolls() {
  const discriminator = getBase58Decoder().decode(POLL_DISCRIMINATOR) as Base58EncodedBytes;
  const accounts = await rpc
    .getProgramAccounts(SOLANA_POLLS_PROGRAM_ADDRESS, {
      encoding: "base64",
      filters: [{ memcmp: { offset: 0n, bytes: discriminator, encoding: "base58" } }],
    })
    .send();
  return accounts.map(({ pubkey, account }) => ({
    address: pubkey,
    ...getPollDecoder().decode(getBase64Encoder().encode(account.data[0])),
  }));
}

export async function createPoll(
  signer: TransactionSendingSigner,
  question: string,
  options: string[],
) {
  const pollId = BigInt(Date.now());
  const instruction = await getCreatePollInstructionAsync({
    creator: signer,
    pollId,
    question,
    options,
  });
  return send(signer, instruction);
}

export async function vote(signer: TransactionSendingSigner, poll: Address, option: number) {
  return send(signer, await getVoteInstructionAsync({ voter: signer, poll, option }));
}

// The receipt lives at the PDA of this poll and this voter: if it exists, the wallet voted.
export async function fetchVote(poll: Address, voter: Address) {
  const [receipt] = await findReceiptPda({ poll, voter });
  const account = await fetchMaybeVoteReceipt(rpc, receipt);
  return account.exists ? account.data.option : null;
}

export function endPoll(signer: TransactionSendingSigner, poll: Address) {
  return send(signer, getEndPollInstruction({ creator: signer, poll }));
}

// When our program rejects a transaction, Anchor logs "Error Message: Poll is closed."
function errorMessage(logs: readonly string[] | null) {
  // init fails with "already in use" when the vote receipt already exists
  if (logs?.some((log) => log.includes("already in use"))) {
    return "This wallet already voted in this poll";
  }
  const line = logs?.find((log) => log.includes("Error Message: "));
  return line ? line.split("Error Message: ")[1].replace(/\.$/, "") : "Transaction failed";
}
