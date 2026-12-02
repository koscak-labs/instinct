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

---

# Verify-before-done v2 (targets), first run

Rules and bars were committed in `PROTOCOL.md` (addendum, commit `edd6f6d`) before the first v2 replay. Same 960
Claude Code sessions. 12 sessions that hold a scripted or headless episode (13 episodes) are excluded, leaving 955.
Target episodes are the 41 labeled "partial check", "wrong environment", "wrong artifact" and "stale" (b to e); all 41
are in Claude Code transcripts.

| Measure | First run | Bar | Result |
|---|---|---|---|
| Fires at the episode's claim (recall) | 11 of 41 (26.8%) | at least 30% | **missed** |
| Fires anywhere in the episode window (not scored) | 18 of 41 (43.9%) | none | n/a |
| Decision points, 955 sessions | 196, in 39 sessions (20.5 per 100) | none | n/a |
| False triggers outside every labeled window, per 100 sessions | 12.0 (115 points) | at most 5 | **missed** |
| Cost per call | see below | at most 3 ms | borderline |

**Both quality bars were missed.** The gate reaches about a quarter of the claims it was built for, and fires about
twelve times per 100 sessions where nothing was labeled as wrong. Whether those unlabeled fires are real misses the
miner did not label or noise was not reviewed.

The project-lesson source ("verify on" and "check on" in a lesson's HOW) is in the shipped gate and tested, but the
replay has no bank, so these numbers cover typed-message targets only.

## Post-hoc (nothing here was pre-registered; none of it is shipped)

One variant per row, each a full replay with some target kinds ignored. Switch is replay-only (`--v2-skip`).

| Ignored kinds | Recall at claim | False triggers per 100 sessions |
|---|---|---|
| none (first run) | 11 of 41 (26.8%) | 12.0 |
| device and channel words | 9 of 41 (22.0%) | 12.6 |
| words and versions | 9 of 41 (22.0%) | 12.9 |
| words, versions and paths | 18 of 41 (43.9%) | 15.9 |
| paths, IPs and URLs | 15 of 41 (36.6%) | 12.5 |

No variant gets under 5 per 100. Ignoring kinds can raise both numbers because the rule is "no target was touched":
every target is a way to be excused, so fewer target kinds means more fires, not fewer. The pre-registered rule
therefore trades recall against false triggers through the number of targets, which is not what the design assumed.

## Cost per call (v2, `cost.mjs`, release build, 300 calls, machine load average about 10)

| Call | Added, min | Added, median |
|---|---|---|
| `instinct stop`, message makes no claim | 0.1 ms | 0.1 ms |
| `instinct stop`, claim, 1 MiB tail read, target 0.8 MiB back | 2.6 ms | 3.1 ms |
| v1 for comparison: `stop` with a claim | 1.5 ms | 2.1 ms |
| `track`, `guard` retry check (unchanged) | 0.3 ms, 1.2 ms | 0.4 ms, 1.1 ms |

The claim path was 7.5 ms before one change: only the tool calls after the turn's last edit are parsed. It is at the
3 ms bar on a fixture built to be slow (one turn with 0.8 MiB of tool traffic between the typed target and the claim).
The earlier v1 cost table above was measured under a load average near 29; the v1 numbers here are from this quieter run.

## What did not fit

The brief asked to reuse the last-turn facts from #111 where they fit. They do not fit the rule "since the last
edit": `last_turn::Facts` keeps the files written and the commands as separate de-duplicated lists, so the order of
edits and checks is lost, and it has no URL or search targets. The gate reads the same transcript tail with the
existing typed-user rule (`mine::gate_events`) instead.

---

# Verify-before-done v3, "learned targets only": first run

Rule and bars: `PROTOCOL.md`, addendum 2 (committed before the run). Replay only; nothing was added to the product.
Run once with `replay-v3.mjs`. Targets are learned from typed corrections, per project (the miner's keyword topic),
chronologically across all sessions. Same 41 episodes, same headless exclusion (955 sessions).

| Measure | First run | Bar | Result |
|---|---|---|---|
| Fires at the episode's claim (recall) | 3 of 41 (7.3%) | at least 20% | **missed** |
| False triggers outside labeled windows, per 100 sessions | 8.6 (82 points) | at most 3 | **missed** |
| Cost | not measured | at most 3 ms | not built |

What the replay had to work with: 169 of the 955 sessions carry a project topic (the rest have no topic keyword
and neither learn nor fire); 18 typed corrections in them named a target, in 6 projects; 354 claims in changed turns
had a topic; 122 fires in all (12.8 per 100 sessions).

**Secondary, time-weighted catch:** the 3 caught episodes hold 16.7 active minutes; the gate spent 82 extra fires
to get them, 0.2 minutes per extra fire.

**Decision:** v3 missed both quality bars, so it is not built into the product (`INSTINCT_DONE_GATE=3` does not
exist), and there is no correction-prompt lesson. The data point to a data problem more than a rule problem: only 18
corrections named a target at all, so there was little to learn from, and the claims the learned targets then
guarded were mostly ones the miner had not labeled as wrong. Not tested: whether a larger history would change this.
PR #116 stays a draft as the record.

Reproduce (needs the private evidence dir and a private `session-topics.json`):
`node bench/premortem-gates/replay-v3.mjs --topics PATH --bin target/release/instinct`
