# Pre-registration addendum D: let the model pick from a lesson index (frozen before any D or C2 run)

Background. The first benchmark (this folder, PR #90) found CLAUDE.md ahead of Instinct on accuracy
(82.2% vs 65.6% of positive runs; McNemar p = 0.125 on 30 tasks) with Instinct reading 26.5% fewer input
tokens. The autorecall hook surfaced the target lesson in only 33 of 90 positive runs. Hypothesis behind this
addendum: the gap is a retrieval gap, and giving the model a compact index of the lessons, so that the model
does the matching itself, closes it without pasting every lesson.

## The change under test

`INSTINCT_INDEX=1` (or `instinct prompt --index`): the first prompt of each session also carries one block,
a header line "Instinct lessons: if one fits, run `instinct show ID` for the method", then one line
`ID | title | when` per eligible lesson (in scope, not quiet), strongest first, cut to at most 6 KB. Later
prompts behave as before. `instinct show ID [ID...]` prints the full lessons as recall does. Off by default and
byte-identical when off. Implementation and tests: commit `6f1f31e` and its merge with `origin/main`.

## Hypothesis (pre-registered)

**D reaches B's accuracy (D not worse than B by more than 5 points) at no more than 50% of B's mean input tokens.**

- Accuracy part: the paired per-task difference D minus B over the 30 positive tasks (per-task accuracy = correct runs / 3),
  mean in percentage points, with a 10,000-resample bootstrap 95% interval over tasks (seed 7). Supported when the
  interval's lower end is above -5 points.
- Token part: mean input tokens per task of D divided by that of B (all 40 tasks; input tokens as defined in
  `PREREGISTRATION.md`). Supported when the ratio is at most 0.50. The bootstrap 95% interval of the ratio is reported.
- The hypothesis as a whole is supported only when both parts are.

## Arms (exactly)

All arms: `claude -p --model haiku`, `--setting-sources project`, the same flags, sandboxes, prompt suffix, tasks
(`tasks.json`) and key (`key.json`, hashes unchanged from `FROZEN.sha256`) as the first benchmark. 40 tasks x 3 repeats.

- **C2** (120 runs): arm C of the first benchmark, unchanged in configuration (80 lessons banked into a fresh bank, the
  plugin from the repo root, the autorecall plugin, the Instinct MCP server, permission for `instinct_recall`,
  `instinct_list`, `Bash(instinct recall:*)` and `Bash(instinct list:*)`), with the `instinct` binary built from
  `origin/main` at `c9efc20f4b260618f1b9d681681bc6cd83b48f25` (after PRs #88 and #86), so it is fair after #88.
- **D** (120 runs): C2 plus `INSTINCT_INDEX=1` in the environment of the `claude` process (so the hook inherits it) and
  permission for `Bash(instinct show:*)` in addition to the two recall permissions. Its `instinct` binary is built from this
  branch at the commit that precedes the commit adding this file: the same base as C2 plus the index and `show`.
- A, B and C of the first benchmark are not re-run. B (and A, C) in the comparisons are the receipts in `receipts/`, run
  earlier the same day with the same model alias and the same Claude Code version; the D vs B comparison is across time.

Differences from `run.mjs`, all in `run-d.mjs`: the arms and one binary per arm; a failed `instinct bank` during sandbox
setup is retried in a fresh folder up to 3 times (the first benchmark crashed twice on an intermittent bank write error);
sandboxes in `/tmp/claude-1000/q4-runs/sbx-d`; receipts in `receipts-d/`.

## Metrics and tests (same as the first benchmark)

- Positive accuracy per arm, pooled runs with the Wilson 95% interval, and tasks right by majority of 3.
- **Primary paired tests:** exact two-sided McNemar on the 30 per-task majority outcomes, **D vs B** and **D vs C2**.
  Judged at p < 0.05 each; the README also states the Bonferroni level 0.025.
- Negative wrong-application rate with Wilson interval and McNemar on the 10 negative tasks.
- Mean input tokens per task per arm and the paired difference with a bootstrap 95% interval (D vs B, D vs C2).
- Secondary, reported but not used for the headline: C2 vs C (does the new main change anything), D vs A, output tokens,
  cost, turns, wall time, the number of D runs that executed `instinct show`, whether the target lesson title appeared in the
  stream, the 300-character and ok-only sensitivities of `PREREGISTRATION.md`.
- Scoring, timeouts (180 s, never retried), infrastructure retries (twice), the 2 h limit and the headline rules are those of
  `PREREGISTRATION.md`. Every outcome is reported, including a loss.

## Rules about change

`tasks.json`, `key.json`, `lessons.tsv`, this file, `run-d.mjs` and `regrade-d.mjs` are hashed in `FROZEN-D.sha256` before
the first D or C2 run, and `run-d.mjs` refuses to run if any hash (including those of `FROZEN.sha256`) differs. After the first run
nothing in them is edited; problems are recorded as deviations.
