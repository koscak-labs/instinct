# Results: does a nudge after a correction make the next attempt succeed?

First blind run, 2 December 2026:
- **Setup:** 24 trap cases written by a separate agent that never saw the arms (set sha256 9c5d82b0, see BLIND-SET.txt). Four arms frozen before any case existed (arms.txt, sha256 72b191a8). Claude Haiku via `claude -p`, 3 repeats, 288 runs.
- **Analysis:** the protocol and analysis were fixed in PROTOCOL.md and FROZEN.sha256 before the run. Full table in results/SUMMARY.md, per-run numbers in results/runs.jsonl.

**Verdict: inconclusive by the pre-registered rule, with no sign that any nudge helps.**

- Only 68 of 288 runs (24%) failed on the first attempt. The protocol calls a result inconclusive below 30%, because Haiku solved most traps before any correction.
- Among the runs that failed first:

| Arm | Nudge on the correction | Recovered on the next attempt | 95% interval | vs A |
|---|---|---|---|---|
| A | none | 4 of 19 (21%) | 6 to 46% | |
| B | generic premortem ("what could still be wrong") | 0 of 18 (0%) | 0 to 19% | -21 points |
| C | "do not answer from memory, read the files first" | 0 of 14 (0%) | 0 to 23% | -21 points |
| D | the same, naming the files and commands from the last reply | 3 of 17 (18%) | 4 to 43% | -3 points |

- **Hypotheses:** "C and D beat A by 10 points" is not supported. "B is no better than A" held; B did worse.
- **Speed:** B and C also made the next attempt slower (80 s and 72 s against 50 s for A).
- **Integrity:** the hook fired exactly as designed in all 288 runs, and 1 turn-2 attempt timed out.

What this means for Instinct: a text nudge on a correction is not shipped. Together with a 54-session synthetic test elsewhere (no effect, 8 to 9% more tokens) and a replay of 1,558 real sessions, the evidence points away from wording and toward checks that look at what the agent actually verified.

Limits:
- one model (Haiku);
- synthetic traps;
- small counts after the turn-1 filter;
- a single correction message per case.

A harder case set, where more first attempts fail, is the next step before any stronger claim either way.
