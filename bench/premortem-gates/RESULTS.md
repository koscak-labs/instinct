# Premortem gates: results

Aggregate counts only. The replay ran over 960 real Claude Code sessions on the author's machine, with the
labeled episodes of an earlier private miner (25 failing-command loops, 122 "claimed done" or "still broken"
streaks, of which 101 are in Claude Code transcripts). No transcript text is in this repo or in the replay output.
Thresholds were fixed in `PROTOCOL.md` (commit `3f7d487`) before the first run.

## First run, as run (frozen)

Code at the time: the gates as first built, before any fix below.

| Measure | Retry tripwire | Verify-before-done |
|---|---|---|
| Labeled episodes replayable (Claude Code) | 25 of 25 | 101 of 122 |
| **Fired inside the episode window (recall)** | **0 of 25 (0%)** | **1 of 101 (1.0%)** |
| Pre-registered threshold | at least 50% | at least 15% |
| Fired at or before the episode start (any earlier decision in that session) | 0 | 22 |
| Decision points in all 960 sessions | 0 | 28 (21 sessions) |
| Outside target-class windows, per 100 sessions | 0 | 2.81 |
| Outside any labeled window, per 100 sessions | 0 | 1.98 |
| Pre-registered ceiling | 5 | 5 |
| Loop minutes after the first warning | 0 of 342.1 | n/a |
| Pre-registered minimum | 1.0 h | n/a |
| **Verdict** | **missed** | **missed** (recall; false triggers were under the ceiling) |

Neither gate met its thresholds. The protocol predicted the at-or-before-start column would be near zero "by
construction". That prediction was wrong for the done gate (22): the column counts any earlier decision in the
same session, and these sessions are long.

## Why the retry gate found nothing

Checked with a separate script that does not use the gate code: of the 142 sessions that contain a failed Bash
command, 3 have one exact command failing twice, and none ran it a third time. The labeled loops are the same
command prefix (the first two words) repeated with different arguments, paths or variables, not the same command.
17 of the 25 loops have no exact repeat even after the labeler's own digit-folding. An exact-form tripwire cannot
fire on them, by design.

## After the first run (post-hoc: nothing below was pre-registered)

1. **Instrument fix, no change to any first-run number.** Transcripts repeat tool-use lines (9,306 repeated
   Bash tool-use lines across the failing sessions), so failures are now counted once per tool-use id. Re-running
   gave the same numbers as above.
2. **Variant, not shipped:** the same retry rule keyed on the first two words of the normalized command (the
   labeler's notion of a loop). `replay.mjs` prints it under `post_hoc`.

| Post-hoc: retry keyed on the command prefix | Count |
|---|---|
| Loops with a warning inside the window | 19 of 25 (76%) |
| Decision points in 960 sessions | 164 (47 sessions) |
| Outside target windows, per 100 sessions | 14.9 (ceiling 5: over) |
| Outside any labeled window, per 100 sessions | 11.15 |
| Loop minutes after the first warning | 143.6 of 342.1 (2.39 h), 100.3 of them behind a `timeout` wrapper |

So a prefix key would reach the loops, at about three times the false-trigger ceiling. The shipped gate keeps the
exact form the brief asked for.

## What these numbers do not show

- They are one person's sessions, and the labels come from a keyword miner, not from a human review.
- A warning's value is counted as "was in the window". Whether the agent would have changed course is not measured.
- Codex transcripts are not replayed (they carry no failure flag the gate can use): 21 of the 122 done-gate
  episodes are Codex and are excluded from the recall denominator.
- Why the done gate caught 1 of 101 is not established. It only sees final messages with a completion phrase, after a
  correction the strict detector recognizes, with no non-read-only command since the last edit. Untested
  explanations: most labeled claims followed a command that did run (the claim was wrong, not unverified), and the
  detector is stricter than the miner's keyword classes.

## Cost per hook call

`cost.mjs`, release build, synthetic payloads, 5,000-row ledger, a 1.5 MiB transcript with the correction near
its end, 400 calls each. The machine was heavily loaded (load average about 29), so these are upper bounds. Added
cost is the paired difference to the same command with the gate off.

| Call | Added, min | Added, median |
|---|---|---|
| `instinct track` (PostToolUseFailure, records one failure) | 2.8 ms | 7 ms (noisy: off-row median was 8.7 ms) |
| `instinct guard` with the retry check | 1.2 ms | 1.1 ms |
| `instinct stop`, message makes no claim | 0.3 ms | 0.1 ms |
| `instinct stop`, claim, reads the transcript tail | 2.1 ms | 2.4 ms |

An unloaded spot check with `hyperfine` gave `guard` +1.3 ms and `stop` with a claim +2.5 ms over `stop` without
one. Net: the PreToolUse check and the no-claim Stop path are under 2 ms; recording a failure and the claim path are
about 2 to 3 ms, so the "at most 2 ms" budget is met for two of the four calls and missed by about half a
millisecond for the other two on this machine. Process start is about 2 to 4 ms of each call and is not counted.

## Reproduce

```
cargo build --release --locked
node bench/premortem-gates/replay.mjs --bin target/release/instinct   # needs the private evidence dir
node bench/premortem-gates/cost.mjs --bin target/release/instinct --n 400
```
