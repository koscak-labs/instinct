# Does one correction help the next agent?

A rental kit came back at 09:00 and passed inspection at 09:12. Asked when the next customer could collect it, Claude answered **09:12**. The fictional desk owner corrected it: standard handovers need both a passed inspection and 45 minutes after the actual return. The answer was **09:45**. In a separate workshop order, Claude requested three badges where the organizer needed four.

We asked Claude to extract one reusable method from each exchange and saved its wording in an empty Instinct bank. Two fresh agents then received different work orders. The test included explicit exceptions to each rule and an unrelated recording-duration question. The cases and scoring were frozen at `107804c` before the first teaching call. [Protocol](PROTOCOL.md) · [Cases and expected answers](fixtures.json)

## Fresh decisions

For a new rental returned at 09:48 and inspected at 10:00, unaided Claude promised **10:00**. With the earlier correction, it promised **10:33**. Unaided Codex asked for the desk card before answering. With recall, it produced **10:33** immediately. All conditions could request the same authoritative card.

| Harness and context | Routine correct on first answer | All correct on first answer | Correct after optional lookup | Lookups | Total reported tokens |
| --- | ---: | ---: | ---: | ---: | ---: |
| Claude Haiku 5.5, empty bank | 1/4 | 4/7 | 4/7 | 0 | 6,207 |
| Claude, both lessons pasted | 4/4 | 7/7 | 7/7 | 0 | 11,630 |
| Claude, native recall | 4/4 | 7/7 | 7/7 | 0 | 8,379 |
| Codex GPT-6.2 Astra, empty bank | 0/4 | 3/7 | 7/7 | 4 | 232,428 |
| Codex, both lessons pasted | 4/4 | 7/7 | 7/7 | 0 | 150,733 |
| Codex, native recall | 4/4 | 7/7 | 7/7 | 0 | 149,048 |

Both ways of supplying the correction prevented three wrong Claude answers. Codex already got every final answer right unaided by requesting four reference cards. Recall avoided those four additional model calls. All conditions followed both explicit exceptions and answered the unrelated question correctly. For that last question native recall supplied an empty packet.

The primary test had **42 decisions and 46 evaluation calls**, with one decision per model, case and condition. The driver invoked the real prompt hook and passed the resulting packet to each fresh agent. The four teaching calls consumed another **4,836** reported tokens once for the shared bank. Token counts include input and output and count cached input once. Provider defaults, cache use and the cost of reissuing a reference prompt matter. Compare conditions within each harness. These are deliberately constructed house rules with two learned lessons, a single run per cell and fictional users. This trial measures transfer within those conventions. [All answers, usage and context packets](trial.json)

## One handoff through real MCP tools

In a separate diagnostic, Claude Code called `instinct_bank`. A fresh Codex session received a new booking and an instruction to check the desk convention through `instinct_recall`. The bridge forwarded real MCP traffic and recorded what reached the server. No prior lesson was pasted into the learner's prompt.

- An early driver rejected Codex’s progress message as an extra answer. It produced no scored receipt. The corrected driver reads Codex’s final-answer file.
- With headless defaults, the server initialized and advertised the tools. Neither lookup reached the server. Both readers requested the card. [Initial receipt](relay-initial.json)
- With approval scoped to the recall tool, calls reached both banks. In the first such run, recall returned no method even in the learned condition. Both readers requested the card. That run did not retain the saved record, so the cause of the miss remains unknown. [Empty-recall receipt](relay-read-access.json)
- In the next run we retained the authored bank record. The empty-bank reader requested the card. The learned-bank reader received the method and correctly promised **17:08** for a kit returned at 16:23 and inspected at 16:31. The teacher and reader were explicitly asked to use the tools. [Successful receipt and stored lesson](relay.json)

We then held the authored bank and request fixed across four more fresh Codex sessions. The default, approved, approved, default order produced **READ, 17:08, 17:08, READ**. Both default sessions reported that the tool required approval under a noninteractive policy. Neither reached Instinct. Both sessions with approval scoped to `instinct_recall` reached the server and received the saved rule. This isolates an access problem separately from the earlier unexplained empty recall. [Four-session receipt](relay-access-control.json) · [Headless Codex setup](../../docs/connect.md#codex-cli)

## What happens when two projects disagree?

Juniper promises rental pickup at least 45 minutes after return. Harbor uses 15 minutes. Both require inspection. We froze these rules before running three fresh Codex sessions. Each saw the same user request and bank. Only the receiving MCP server’s project setting changed.

| Receiving project | Methods returned | First answer |
| --- | ---: | --- |
| Juniper | 1 | 17:08 |
| Harbor | 1 | 16:38 |
| Elm, with no convention | 0 | READ |

The real MCP traces show which rule reached each reader. Release CI rebuilds the bank from its recorded events and replays the actual queries through both MCP and `instinct probe`. This is a controlled reproduction of a scope-related empty result. The cause of the earlier missing lookup remains unknown. [Frozen project rules](projects.json) · [Three fresh-session receipts](relay-projects.json)

## Reproduce

From the repository root, Node 22 can score the included answers and check the successful MCP receipt offline:

```sh
node bench/correction-carryover/score.mjs
node bench/correction-carryover/relay.mjs --verify bench/correction-carryover/relay.json
node bench/correction-carryover/relay.mjs --verify-access bench/correction-carryover/relay-access-control.json
```

To reconstruct every empty, pasted and retrieved packet from the two extracted lessons, build the binary and run:

```sh
cargo build --locked --target-dir target
node bench/correction-carryover/verify-update.mjs target/debug/instinct
```

To generate fresh decisions, supply authenticated Claude Code and Codex CLIs. These commands make model calls. Run from a clean working directory with access to the named models. The runner creates temporary banks and isolated chat directories. Its output directory and relay result file must be new.

```sh
node bench/correction-carryover/run.mjs target/debug/instinct target/new-carry-trial
node bench/correction-carryover/score.mjs target/new-carry-trial/trial.json
node bench/correction-carryover/relay.mjs target/debug/instinct target/new-carry-trial/trial.json target/new-carry-relay.json
node bench/correction-carryover/relay.mjs --access-test target/debug/instinct target/new-carry-relay.json target/new-access-test.json
node bench/correction-carryover/relay.mjs --projects target/debug/instinct bench/correction-carryover/trial.json target/new-projects.json
```
