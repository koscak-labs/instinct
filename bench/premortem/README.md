# Does a premortem prevent rework?

We ran 54 scored Claude Code sessions through a model router with GPT-6.2 Astra at low effort. Every arm got every answer right on its first attempt. The trials therefore give us a token comparison and no estimate of mistakes prevented.

| Six-task comparison | First-pass correct | Reported tokens | Record reads |
| --- | ---: | ---: | ---: |
| No warning | 6/6 | 3,233 | 14 |
| Generic verification reminder | 6/6 | 3,525 | 8 |
| Check from the bank | 6/6 | 3,479 | 12 |
| Fresh tasks, no attached record | 6/6 | 2,978 | 14 |
| Fresh tasks, attach by keyword | 6/6 | 3,217 | 11 |
| Fresh tasks, attach by scoped lesson | 6/6 | 2,696 | 8 |
| Reversed order, no attached record | 6/6 | 2,978 | 14 |
| Reversed order, attach by keyword | 6/6 | 3,217 | 11 |
| Reversed order, attach by scoped lesson | 6/6 | 3,142 | 14 |

**A reminder added cost.** The warning arm used 246 more tokens than plain. The matching check appeared on two of four intended cases and stayed quiet on both controls. On the two turns where it actually appeared, it used 1,703 tokens against 1,211 plain. On two dispatch corrections, adding the full request and follow-up question caused the shared recall engine to return no eligible experience. We kept both misses. We did not shorten the user's request to force a match.

**Selecting the current record saved 282 tokens in one block and cost 164 extra in the repeat.** The attached record was correct on all four intended turns and absent on both controls in both runs. The operator sometimes fetched even the very record already supplied. On the four matched turns the keyword and bank arms delivered identical text, so any difference there is run variability. Across the two blocks, summing the token counts gives 118 fewer than plain out of 5,956; the preregistered repeatability gate failed. This candidate stays opt-in.

Both experiments used tiny synthetic records, two simulated training hits per lesson, a single model, and exact-answer tasks. A held-out correction that agents actually repeat would measure the missing outcome. The next field comparison should count verified fixes and all retry tokens, preserve the current user task, and withhold the hint on a randomized share of eligible turns. First mistakes, real-world savings, and discovery rates are unmeasured.

## Reproduce the scores

From the repository root, these commands read the stored receipts offline.

```sh
python3 bench/premortem/score.py
python3 bench/premortem/score.py --evidence
python3 bench/premortem/score.py --evidence bench/premortem/evidence/repeat.json
```

Each receipt contains the answer, record reads and router-reported input, cache-read, cache-creation and output tokens for each attempt. Totals include all attempts. They do not measure cash cost, local CPU time or provider-side work hidden from the client. The repeat used new sessions on the same fixtures, not a second dataset.

To run new model trials, build the local binary and use a Claude Code installation with access to the named model. Pass a new output directory to each command. A routed Claude Code wrapper can be selected with `--cli`.

```sh
cargo build --locked
python3 bench/premortem/run.py --binary target/debug/instinct --out /tmp/instinct-warning-01
python3 bench/premortem/evidence/trial.py --binary target/debug/instinct --out /tmp/instinct-evidence-01
python3 bench/premortem/evidence/trial.py --binary target/debug/instinct --out /tmp/instinct-evidence-02 --reverse-order
```

The first warning block used the CLI packet at revision `4087311`; after peer review, the prototype added the full applicability cue. The two emitted packets grew from 267 to 312 bytes. Those larger warning packets have not been retested with a model. The attachments in the evidence block and repeat were byte-identical for each case. The first warning launch also exposed a native file-tool isolation issue. Its five completed arms were discarded before restarting with a case-only tool; the reported 54 sessions exclude that launch.

[Warning protocol](PROTOCOL.md) · [Evidence and repeat protocols](evidence/PROTOCOL.md) · [Optional host adapter](../../integrations/premortem/README.md)

A [follow-up on a repeated redirect mistake](verified-repair/README.md) measured tokens through a verified repair, including retries.

[Short retries with competing checks](short-retry/README.md) includes a runnable desktop example, three everyday agent tasks, and a reversed repeat.

[Large-bank lookup comparison](lookup-speed/README.md) measures the time spent choosing a check and compares complete returned packets across two binaries.
