# When the user changes the brief

A client usually wants a PDF invoice. Today they ask for the invoice without a PDF and still want the totals checked. Instinct can now select just the check against the signed order. Ask for the usual packet again and the PDF method is available. The exception applies to one request.

Try a second example using the built-in demo. Tess has a preferred layout for client handoffs. Compare the advice the agent receives on these two requests.

```sh
cargo build --release --locked --offline --bin instinct
target/release/instinct demo "Tess here. Write my usual client update."
target/release/instinct demo "Tess here. Write my usual client update as a full paragraph and no You/Me shorthand."
```

## What changed in the engine

The CLI and resident MCP server share the same selection code. It checks whether a saved method prescribes an output the current request explicitly excludes. It also recognizes quoted passages in supported text operations. For example, counting the words in a quoted sign about choir rehearsal should leave the rehearsal lessons quiet. Both checks run locally. [Helix source](../../src/brief.hlx) · [Resident MCP test](../../tests/helix-db.test.mjs)

## What passed

Each score below counts requests where the engine returned exactly the expected set of lessons. The examples use fictional people and disposable banks. The public baseline was built from [90c340d](https://github.com/koscak-labs/instinct/commit/90c340da3112247f6461afc5176f507266739e93).

| Requests | Baseline | Updated engine | How to read the score |
|---|---:|---:|---|
| Client updates and invoices | 6/10 | 10/10 | Development cases. Six also check the public demo. The saved bank and exported feedback stayed identical. [Results](results.json) |
| Choir, pottery and book club | 6/12 | 8/12 on first use, then 12/12 | An evaluator froze the cases before testing. Four failures informed the final fix. [Original and post-fix results](holdout/README.md) |
| School play and camping list | 4/9 | 4/9 | Wording was withheld through the final change. Both versions returned the same lessons for every request. [Full results](holdout/confirmation/README.md) |

The independent test exposes the main weakness. “Leave the booking QR code off” still retrieves the QR-code lesson. Likewise, a request to pack “by bag rather than by person” still retrieves the old grouping method. The results support specific English instructions such as “no PDF” and “omit the route diagram.” How reliably this transfers to other wording remains open.

The existing [flat-file comparison](../flat-file/) produced identical per-query selections and packet sizes across both builds on 60 queries against 80 lessons. Its two feedback scenarios also produced identical results.

## What happened when agents used it

Across six recorded writing attempts per condition, the unaided agents met the requested format twice. A pasted lesson passed all six. Instinct passed five, with one timeout. Both Claude Code and Codex reused Tess's preferred format when she paraphrased her request, and both wrote the paragraph when she changed it. The public replay regrades those answers and checks the exact method fields sent to the agents. [Prompts, answers and timeout](agents/README.md)

## Reproduce the results

From the repository root, build the binary as above and run the checks with Python 3. They create temporary Helix DB banks and run offline. The last command prints every decision on the independent test, including the five misses.

```sh
python3 bench/changed-brief/verify.py target/release/instinct
python3 bench/changed-brief/agents/verify.py --binary target/release/instinct
python3 bench/changed-brief/holdout/run.py target/release/instinct --require-all
python3 bench/changed-brief/holdout/run.py target/release/instinct --fixture bench/changed-brief/holdout/confirmation/cases.json
```
