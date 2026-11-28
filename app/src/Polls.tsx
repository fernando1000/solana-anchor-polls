import { useCallback, useEffect, useState } from "react";
import type { Address, Signature } from "@solana/kit";
import { useWalletAccountTransactionSendingSigner } from "@solana/react";
import type { UiWalletAccount } from "@wallet-standard/react";
import { PollStatus } from "./generated";
import { createPoll, endPoll, fetchVote, listPolls, vote } from "./polls";

type PollItem = Awaited<ReturnType<typeof listPolls>>[number] & { myVote: number | null };
type Failure = { where: string; message: string };

const MAX_OPTIONS = 4;

export function Polls({ account }: { account: UiWalletAccount }) {
  const signer = useWalletAccountTransactionSendingSigner(account, "solana:devnet");
  const me = account.address as Address;

  const [polls, setPolls] = useState<PollItem[] | null>(null);
  const [question, setQuestion] = useState("");
  const [options, setOptions] = useState(["", ""]);
  const [busy, setBusy] = useState(false);
  const [failure, setFailure] = useState<Failure | null>(null);

  const refresh = useCallback(async () => {
    const list = await listPolls();
    const items = await Promise.all(
      list.map(async (poll) => ({ ...poll, myVote: await fetchVote(poll.address, me) })),
    );
    items.sort((a, b) => Number(b.pollId - a.pollId));
    setPolls(items);
  }, [me]);

  useEffect(() => {
    refresh().catch((e) => setFailure({ where: "list", message: String(e) }));
  }, [refresh]);

  async function run(where: string, action: () => Promise<Signature>) {
    setBusy(true);
    setFailure(null);
    try {
      await action();
      await refresh();
      return true;
    } catch (e) {
      setFailure({ where, message: e instanceof Error ? e.message : String(e) });
      return false;
    } finally {
      setBusy(false);
    }
  }

  async function submit() {
    const labels = options.map((label) => label.trim()).filter(Boolean);
    if (await run("form", () => createPoll(signer, question.trim(), labels))) {
      setQuestion("");
      setOptions(["", ""]);
    }
  }

  const errorFor = (where: string) =>
    failure?.where === where && <p className="error">{failure.message}</p>;

  return (
    <>
      <form
        className="card new-poll"
        onSubmit={(e) => {
          e.preventDefault();
          submit();
        }}
      >
        <h2 className="label">New poll</h2>
        <input
          placeholder="Question"
          value={question}
          onChange={(e) => setQuestion(e.target.value)}
          disabled={busy}
        />
        {options.map((label, i) => (
          <input
            key={i}
            placeholder={`Option ${i + 1}`}
            value={label}
            onChange={(e) => setOptions(options.map((old, j) => (j === i ? e.target.value : old)))}
            disabled={busy}
          />
        ))}
        <div className="row">
          <button
            type="button"
            disabled={busy || options.length >= MAX_OPTIONS}
            onClick={() => setOptions([...options, ""])}
          >
            + Add option
          </button>
          <button className="primary" disabled={busy || !question.trim()}>
            Create poll
          </button>
        </div>
        {errorFor("form")}
      </form>

      {errorFor("list")}
      {polls === null && <p className="hint">Loading…</p>}
      {polls?.length === 0 && <p className="hint">No polls yet.</p>}

      {polls?.map((poll) => {
        const open = poll.status === PollStatus.Open;
        const total = Number(poll.totalVotes);
        return (
          <section className="card poll" key={poll.address}>
            <div className="poll-head">
              <h3>{poll.question}</h3>
              <span className={open ? "badge open" : "badge"}>{open ? "Open" : "Closed"}</span>
            </div>
            <ul className="options">
              {poll.options.map((option, i) => {
                const votes = Number(option.votes);
                const share = total ? (votes / total) * 100 : 0;
                return (
                  <li key={i}>
                    {votes > 0 && <div className="bar" style={{ width: `${share}%` }} />}
                    <span className="option-label">
                      {option.label}
                      {poll.myVote === i && <span className="mine">You voted</span>}
                    </span>
                    <span className="votes">{votes}</span>
                    {open && (
                      <button
                        disabled={busy}
                        onClick={() => run(poll.address, () => vote(signer, poll.address, i))}
                      >
                        Vote
                      </button>
                    )}
                  </li>
                );
              })}
            </ul>
            <div className="poll-foot">
              <span className="hint">
                {total} {total === 1 ? "vote" : "votes"}
              </span>
              {open && poll.creator === me && (
                <button
                  disabled={busy}
                  onClick={() => run(poll.address, () => endPoll(signer, poll.address))}
                >
                  End poll
                </button>
              )}
            </div>
            {errorFor(poll.address)}
          </section>
        );
      })}
    </>
  );
}
