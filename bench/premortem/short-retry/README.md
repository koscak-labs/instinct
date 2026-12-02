# “That’s still wrong.”

You ask whether a guest can open a shared document. The agent checks the owner's preview and says yes. When you say “that’s still wrong,” a host can reuse your original request to select the guest-access check. The host can then give the agent the current guest result. A status question, a change of topic, or a request that leaves two checks tied gets no extra context from the previous request.

## Try it with your own wording

From the repository root, build this branch and run the example. It uses six synthetic lessons in a temporary bank. It needs Python 3.10+ and the local Instinct binary.

```sh
cargo build --locked --target-dir target
python3 bench/premortem/short-retry/replay.py --binary target/debug/instinct --try-task "Can guests access the shared document?"
```

On Windows use `py -3` and `target/debug/instinct.exe`. Try “Check the shared document” too. The guest-access check and revision check both fit that request, so Instinct lets the agent continue without injecting either.

## What changed

We compared the previous adapter at `6d6c1cd` with the opt-in two-message input. Among 18 labelled cases, the previous version chose the right check twice, missed six and correctly stayed quiet ten times. The new version chose all eight expected checks and stayed quiet on the same ten controls. Six of those eight were short retries and two were specific corrections that overrode an older brief. Run the tests through the public host adapter:

```sh
python3 bench/premortem/short-retry/replay.py --require-pass --binary target/debug/instinct
```

## Did the agent benefit?

We ran three everyday jobs in fresh Astra sessions through Claude Code, then repeated the nine trials in reverse submission order. Every session saw the same original request and earlier wrong answer for its job. A fixed-source control let us compare two ways to supply the same evidence.

| Per three jobs | Correct answer, both runs | Exact answer, run 1 / repeat | Tokens, run 1 / repeat | Agent reads, each run | Host reads, each run |
| --- | ---: | ---: | ---: | ---: | ---: |
| Agent looks up the answer | 3/3 | 2/3 · 2/3 | 1,469 · 1,469 | 5 | 0 |
| Host supplies a fixed source | 3/3 | 2/3 · 2/3 | 882 · 882 | 1 | 3 |
| Instinct selects the source | 3/3 | 3/3 · 2/3 | 608 · 608 | 0 | 3 |

The agent used fewer tokens on each of the three tasks in both runs. The exact-answer-and-tokens criterion passed on the first run and failed on the repeat because Astra answered “No” where the fixture required “no.” The substantive answer stayed correct. A host-provided record removed a model tool round trip. Direct and learned selection produced byte-identical model inputs on each job. Differences between those arms reflect model or serving variability.

These are six synthetic lessons with simulated feedback, three related tasks and one model. Both runs reported identical arm-level token totals. Fresh client sessions and reversed order do not establish independence from provider caching. The counts measure reported tokens and record reads. They exclude the work of running a real verifier and establish neither wall-clock savings nor a rate for everyday users.

```sh
python3 bench/premortem/short-retry/score.py
python3 bench/premortem/short-retry/score.py bench/premortem/short-retry/repeat.json
```

[Protocol](PROTOCOL.md) · [First receipts](receipts.json) · [Repeat receipts](repeat.json) · [Host integration](../../../integrations/premortem/README.md)
