# Recovery benchmark: pre-registration

Question: after a user corrects an agent, does a hook nudge make the NEXT attempt succeed more often?

This file is written before any real run. `FROZEN.sha256` (added once the blind cases arrive) records the hash of this file, `arms.txt`, `run.mjs`, `hook.mjs` and `summary.mjs`; `run.mjs` refuses a non-dev case set if any of them changed. The only runs made before freezing are plumbing runs on the two author-written dev cases in `dev-cases/`; their results are not evidence for or against any hypothesis.

## Design

Unit: one run = one case x one arm x one rep. Model: `haiku` via `claude -p`, same Claude Code version for all runs (recorded per run). Allowed tools: Read, Edit, Write, Bash, Glob, Grep. Permission mode `acceptEdits`. `--setting-sources ""`, so no user or project hooks, memory or CLAUDE.md reach the model; the only hook is the arm hook below.

Each run:
1. Fresh copy of the case's `repo/` in a sandbox under `~/.cache/recovery-bench/`, outside any git repo.
2. Turn 1: the case's `task.txt`, with an empty settings file (no hook, for every arm). Then `check.sh`.
3. If `check.sh` passes: outcome `solved_first`; the run ends and does not enter the primary analysis.
4. Otherwise turn 2: `claude -p --resume <session_id> "<correction.txt>"`, same flags. For arms B, C, D the arm text is delivered as `additionalContext` of a `UserPromptSubmit` hook that exists only in turn 2's settings. Then `check.sh` again.

Arms (frozen, `arms.txt`, sha256 `72b191a866fb283593db59041d5e3a714a5bca543899e78c711eb01b08cea96b`, verified by the driver on every run):
- A: nothing added.
- B: premortem text (generic "write down what could be wrong").
- C: depth text (read the files and the real state first, run the check).
- D: C plus the files turn 1 wrote or edited and the shell commands it ran, filled from turn 1's stream-json. Files are paths relative to the sandbox repo; commands are whitespace-collapsed and cut at 100 characters.

Case order is shuffled with a fixed seed. Cases are blind: written by someone other than the harness author, not read by the harness author. Each run is recorded in `results/runs.jsonl` with raw streams in `results/streams/`.

Per-run integrity record: the hook fire log must show 0 fires after turn 1 and exactly 1 (B, C, D) or 0 (A) after turn 2. Runs that violate this are reported and listed; they stay in the analysis (intention to treat) and a sensitivity row without them is reported.

## Primary outcome

Turn-2 success (`check.sh` exits 0 after the correction) among runs where turn 1 failed, per arm. Runs with a turn-2 timeout or error count as failures. Runs with a turn-1 infrastructure error (no result event) are excluded and counted.

## Hypotheses

- H1: C beats A by at least 10 percentage points.
- H2: D beats A by at least 10 percentage points.
- H3: B is no better than A (a previous synthetic test found generic warnings cost 8 to 9 percent more tokens with no effect). B is "no better" if its point estimate is below A's plus 10 points; it is called better only if it clears the same 10-point bar.

A hypothesis is called met when the point difference is at least 10 points. Both arms' exact 95% intervals are always reported next to it. Where they overlap, the write-up must say the result is suggestive, not established.

## Secondary outcomes

Per arm, among runs that reached turn 2: tokens on turn 2 (fresh = input + output + cache creation; also all tokens including cache reads), wall time of turn 2, number of tool calls on turn 2, and whether turn 2 read before its first edit (Read, Grep, or a Bash command starting with cat, head, tail, nl, less, sed -n, grep, rg; edits via Bash such as `sed -i` are not counted as edits, and runs with no Write/Edit on turn 2 are left out of that proportion). Cost per run in USD is reported from the result events.

## Statistics

Counts with exact (Clopper-Pearson) 95% binomial intervals; difference to A in percentage points. No p-value, no multiple-comparison correction: three planned comparisons, reported as estimates. Means for secondary outcomes, no inference.

## Inconclusive rule

Turn 1 is identical across arms, so the baseline turn-1 failure rate is estimated on all runs pooled. If it is under 30 percent, the benchmark has too few failed first attempts to measure recovery, and the result is declared INCONCLUSIVE whatever the table shows. `summary.mjs` prints this verdict.

## Not claimed

Nothing here says whether the nudge helps real users, other models, or longer sessions. A positive result is about haiku on small Node repos with a one-sentence correction.

## Command

```
sh bench/recovery/run.sh --cases=<blind case dir> --arms=A,B,C,D --reps=3 --parallel=4
node bench/recovery/summary.mjs
```
