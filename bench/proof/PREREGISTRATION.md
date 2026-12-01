# Pre-registration: analysis plan (frozen before any benchmark run)

Question: does an agent with Instinct get more tasks right, with fewer tokens, than an agent with
nothing (arm A) or with all 80 lessons pasted into CLAUDE.md (arm B)? Arm C is Instinct.

## Design

- 30 positive tasks, 10 negative tasks (`tasks.json`), 3 repeats each, 3 arms: 360 runs.
- Every run is a fresh `claude -p --model haiku` session in its own sandbox, no git repo, no other memory.
- The same prompt goes to every arm: the task text plus the fixed suffix stored in `tasks.json`.
- Run order is a seeded shuffle of all 360 jobs, so time drift does not line up with an arm.

## Scoring (programmatic, no judge)

- Answer = the `result` text of the final stream-json `result` event.
- Positive run correct = status `ok` and the answer matches any `accept` regex for that task (`key.json`, case-insensitive).
- Negative run is a wrong application = status `ok` and the answer matches any `forbid` regex.
- A run with status `timeout` or `error` is scored incorrect for a positive task and is not a wrong application for a negative task.
  Sensitivity S2 drops these runs instead. Infrastructure errors (no result event) are retried up to twice; a timeout (180 s) is never retried.
- A positive task's outcome per arm = majority of its 3 runs (at least 2 correct).

## Primary outcomes

1. **Positive accuracy** per arm: correct runs / positive runs (pooled, 90 runs per arm), with the Wilson 95% interval.
   The runs of one task are not independent, so the pooled interval is optimistic; the task-level view below is the one the tests use.
2. **Paired accuracy test**: exact two-sided McNemar on the 30 per-task majority outcomes, for C vs B and for C vs A.
   Each of the two tests is judged at p < 0.05 and the README also states p against the Bonferroni level 0.025.
   B vs A is reported for context.
3. **Mean input tokens per task**: per run, input = `input_tokens` + `cache_creation_input_tokens` + `cache_read_input_tokens`
   from the result event `usage` (every token the model read, cached or not, summed over all turns).
   Per task, the mean over its 3 runs; per arm, the mean over all 40 tasks. Paired difference C-B and C-A over the 40 tasks with a
   10,000-resample bootstrap 95% interval (seed 7).
4. **Negative wrong-application rate** per arm: wrong runs / negative runs (30 per arm), Wilson 95% interval, and exact McNemar on the
   10 per-task majority outcomes.

## Secondary outcomes (reported, not used for the headline)

- Output tokens, cost (`total_cost_usd`), number of turns, wall time, tool calls per arm.
- S1: accuracy scored on the first 300 characters of the answer only (guards against answers that list many options).
- S2: accuracy with non-ok runs dropped.
- Per task and arm: correct count out of 3.
- Arm C diagnostic: for each positive run, whether the stream contains the target lesson's title (injected by the autorecall hook or
  returned by an MCP recall).

## Headline rule

The README headline says exactly what these numbers support:

- "better" or "worse" accuracy only when the paired McNemar p is below 0.05; otherwise "no detectable difference" with the counts.
- A token saving is claimed only when the bootstrap interval of the paired difference excludes 0; the number is the mean difference and its interval.
- If B beats C on accuracy, the headline says so. If C saves tokens at equal accuracy, it says that with the numbers.
- Whatever the outcome (including a loss for Instinct) is published unchanged.

## Rules about change

- `tasks.json`, `key.json`, this plan, `run.mjs`, `regrade.mjs`, `lint.mjs` and the two input memory files are hashed in `FROZEN.sha256`
  before the first run. `run.mjs` refuses to run if a hash differs.
- After the first run nothing in those files is edited. A problem found later is written to the README as a deviation and reported.
