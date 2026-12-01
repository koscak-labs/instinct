# When the user changes the brief

A client usually wants a PDF invoice. Today they ask for the invoice without a PDF and still want the totals checked. Instinct can now select just the check against the signed order. Ask for the usual packet again and the PDF method is available. The exception applies to one request.

Try a second example using the built-in demo. Tess has a preferred layout for client handoffs. Compare the advice the agent receives on these two requests.

```sh
cargo build --release --locked --offline --bin instinct
target/release/instinct demo "Tess here. Write my usual client update."
target/release/instinct demo "Tess here. Write my usual client update as a full paragraph and no You/Me shorthand."
```

## Latest hardening results

The engine now distinguishes a quoted instruction from work the user wants performed. For example, counting the words in “pressure drift” can leave a log-search method quiet. If the same request also asks to search archived logs for that phrase, the method is useful again. The native CLI, resident MCP server and browser playground share the selection code. A tool hook that supplies only a command or filename gives the selector less context than a harness that passes the current brief.

| Exact lesson sets | Before this round | First candidate | Final candidate |
|---|---:|---:|---:|
| Previous nine-case confirmation, now a regression suite | 4/9 | 9/9 | 9/9 |
| First new challenge | 10/21 | 11/21 unseen | 21/21 after tuning |
| Second new challenge, held back through tuning | 6/18 | 7/18 | 7/18 |

The two candidates selected identical lessons on every request in the eighteen-case confirmation. The final candidate found all eighteen applicable lesson instances and also returned sixteen irrelevant ones. For instance, a request for a continuous podcast summary still brought back a lesson about timestamped chapters. Each score is for method selection with fictional banks. The next agent still needs to check whether a retrieved method serves the current request. [Twenty-one cases and first exposure](holdout/robustness/) · [Final build on those cases](holdout/robustness/results-post-fix.json) · [Unseen confirmation with all eleven misses](holdout/robustness/confirmation/) · [Original nine cases rerun](holdout/confirmation/results-post-fix.json)

In a separate tool-free test, each of two host models received the same 18 requests and 34 proposed methods, with the answer key withheld. Claude Sonnet 5.5 and GPT-6.2 Astra each selected the expected set on all 18 when explicitly asked to choose. A more detailed instruction tied the short one. Each condition used one batch per model. The packaged skill and MCP server now ask the host to make that selection in its existing turn. [Inputs, actual selections and offline scorer](holdout/robustness/confirmation/hosts/)

In a separate writing trial, Claude used the installed native MCP server to recall the podcast methods. The control and Instinct drafts both got the facts and guest credit right and omitted the chapters. Both added a heading despite the single-paragraph requirement, scoring 3/4 each. An updated-skill replay carried the format exception into the real tool call and produced the same draft. [Actual drafts, MCP trace and scoring](field/)

CI requires every original, twelve-case, nine-case and tuned twenty-one-case regression to pass. On the eighteen-case confirmation it rejects each new wrong inclusion or omission, including on requests that already failed. The browser test checks the actual published WebAssembly file against the native CLI decisions. All tests run offline.

## Initial changed-brief implementation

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
