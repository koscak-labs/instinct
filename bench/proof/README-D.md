# Addendum D: let the model pick from a lesson index

Pre-registered in `PREREGISTRATION-D.md` (commit `6d728e6`, hashes in `FROZEN-D.sha256`) before any D or C2 run.
240 runs (arms C2 and D, 40 tasks x 3 repeats), 240 ok, 0 timeouts, 0 errors, 226 s wall. Same tasks and key as the first
benchmark (hashes unchanged), same model, same Claude Code version. Numbers come from `regrade-d.mjs` over `receipts-d/` and `receipts/`;
full output is in `results-d/`.

## Headline

**The pre-registered hypothesis is not supported.** D (Instinct plus the lesson index) did not reach B's accuracy at half of B's tokens.

- Accuracy: D 71.1% (64/90) vs B 82.2% (74/90) vs C2 60.0% (54/90). D minus B is -11.1 points on the 30 positive tasks
  (bootstrap 95% CI -22.2 to -1.1), so the "not worse than 5 points" part fails.
- Tokens: D reads 22,059 input tokens per task, which is 82.2% of B's 26,840 (CI 82.1% to 82.3%). The "at most 50%" part fails.
  The index itself costs about 2,400 input tokens per task (D vs C2: +2,359, +12.0%).
- The index moved the point estimate up, not enough to be established: D vs C2 is +11.1 points, McNemar p = 0.625 (D only right on 3 tasks,
  C2 only on 1). D vs B: B only right on 4 tasks, D only on 1, p = 0.375. D vs A: D only on 5, A only on 0, p = 0.0625.
- D is cheaper than B per run ($0.0024 vs $0.0032, 17.8% fewer input tokens), but it is also less accurate on the point estimate, so no
  "cheaper at equal accuracy" claim is made.

What the data supports: with the index, Instinct sits between the empty arm and CLAUDE.md on accuracy, at a token cost between them.
No difference involving D is statistically established at 30 tasks. The honest reading is "small positive effect of the index on
accuracy, not enough to close the gap to CLAUDE.md".

A caveat that matters for the next experiment: **no run in any arm executed a tool** (0 tool calls in all 240 runs, `instinct show`
included). The frozen prompt suffix says "do not explore ... reply with only the first concrete action", and the model answered from the
index text alone (titles and `when` lines) without ever fetching a lesson. So this experiment tested "a one-line index in context",
not "an index plus `instinct show` on demand". The latter needs a prompt that lets the agent act; it was not run because the tasks and
prompt were frozen.

## Tables

| Arm | Positive accuracy (runs) | 95% CI | Tasks right by majority (of 30) | Wrong-application rate on negatives | 95% CI | Mean input tokens per task | Mean output tokens per run | Mean cost per run |
| --- | ---: | --- | ---: | ---: | --- | ---: | ---: | ---: |
| A empty (first benchmark) | 49/90 = 54.4% | 44.2% to 64.3% | 16 | 0/30 = 0.0% | 0.0% to 11.4% | 18,926 | 313 | $0.0017 |
| B CLAUDE.md (first benchmark) | 74/90 = 82.2% | 73.1% to 88.8% | 24 | 0/30 = 0.0% | 0.0% to 11.4% | 26,840 | 327 | $0.0032 |
| C Instinct (first benchmark) | 59/90 = 65.6% | 55.3% to 74.6% | 19 | 0/30 = 0.0% | 0.0% to 11.4% | 19,731 | 354 | $0.0019 |
| **C2 Instinct, post-#88 main binary** | 54/90 = 60.0% | 49.7% to 69.5% | 19 | 0/30 = 0.0% | 0.0% to 11.4% | 19,701 | 333 | $0.0019 |
| **D Instinct + index** | 64/90 = 71.1% | 61.0% to 79.5% | 21 | 0/30 = 0.0% | 0.0% to 11.4% | 22,059 | 352 | $0.0024 |

| Comparison | Positive tasks: first only / second only | McNemar p (positives) | Negative tasks wrong: first only / second only | McNemar p (negatives) | Mean input tokens per task, difference (95% bootstrap CI) |
| --- | --- | ---: | --- | ---: | --- |
| **D vs B** | 1 / 4 | 0.3750 | 0 / 0 | 1.0000 | -4,780 (-4,811 to -4,750), -17.8% |
| **D vs C2** | 3 / 1 | 0.6250 | 0 / 0 | 1.0000 | +2,359 (2,357 to 2,361), +12.0% |
| D vs A | 5 / 0 | 0.0625 | 0 / 0 | 1.0000 | +3,134 (3,103 to 3,164), +16.6% |
| C2 vs B | 1 / 6 | 0.1250 | 0 / 0 | 1.0000 | -7,139 (-7,172 to -7,107), -26.6% |
| C2 vs C (same configuration, new main binary) | 1 / 1 | 1.0000 | 0 / 0 | 1.0000 | -30 (-56 to -9), -0.2% |

Bonferroni level for the two primary tests is 0.025; none is close. Pooled intervals treat repeats as independent and are optimistic.
Sensitivities (300-character scoring, ok-only) change nothing material: `results-d/results.md`.

Noise scale: C and C2 are the same configuration run twice (the new main binary changes only recall precision and corrections). They scored
65.6% and 60.0% on the same tasks, so a 5-point move between two runs of one arm is ordinary run-to-run variation here.

## Deviations and notes

1. **Same base for C2 and D.** `origin/main` moved during the work (PR #86 merged after #88). I merged it into this branch, so C2 is built from
   `origin/main` `c9efc20` and D from this branch, whose only difference from that base is the index and `instinct show`.
   The merge conflicted in `src/session.rs` and `src/outcomes.rs` (both sides added a ledger kind: `Indexed` here, `Corrected` there); I kept both.
   The full suite (232 tests), the wasm build, the helix-db examples and `tests/helix-db.test.mjs` were green on the merged tree.
2. **B, A and C are the receipts of the first benchmark**, run earlier the same day; D vs B is a comparison across time. B is a file
   in the system prompt and does not depend on the binary.
3. **`run-d.mjs` retries a failed `instinct bank` during sandbox setup** (up to 3 fresh folders). The first benchmark crashed twice on an intermittent
   `Helix DB write verification failed` at bank time. It did not occur in this run's 240 setups, so the retry never fired as far as the receipts show
   (it is not logged; the runs would have just continued).
4. **The "target lesson in stream" diagnostic is not comparable for D.** The index lists titles in every D run, so the title check
   (54 of 90) measures the index text, not retrieval. The 41 of 54 figure should not be read as a retrieval rate.
5. The prompt suffix forbids exploring; see the caveat above. This is the largest limit of the addendum.
6. The same limits as the first benchmark apply: synthetic lessons written by the benchmark's author, one model, regex scoring, 30 positive
   tasks, negatives that did not separate any arm (0/30 wrong in every arm).
