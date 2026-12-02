# Premortem gates: replay protocol (pre-registered)

Written and committed before the first replay run. Nothing below was tuned on the replay data.

## What is scored

Two advisory gates, both off by default, deterministic, no model calls (`src/gates.rs`):

1. **Retry tripwire** (`INSTINCT_RETRY=1`). A Bash command whose normalized form already failed twice in the
   session draws one warning line before its third attempt. Once per form per session. Never blocks.
2. **Verify-before-done** (`INSTINCT_DONE_GATE=1`). After a typed user correction, a final assistant message that
   claims completion, with no verifying tool call since the last change, is sent back once per correction.

## Evidence

A private replay of real Claude Code and Codex sessions, labeled by an earlier miner (`mine.mjs`, not in this
repo). The labels and the transcripts stay on the author's machine. This repo holds only this protocol, the replay
script and aggregate counts.

Labeled bad episodes used as targets:

- retry gate: episodes of type `loop` (the same failing command prefix 3+ times within 30 minutes), class
  "failing-command loop".
- done gate: streaks of class "claimed done, he tried it, it failed" or "still broken after a fix attempt".

## Decisions are made by the shipped code

`replay.mjs` does not re-implement the gates. It runs `instinct gates-trace`, a hidden command that applies the
same `normalize`, `claims_done`, `DoneGate` and `corrections::correction` code the hooks use to each transcript
and prints decision points as transcript line numbers. The script maps lines to timestamps, matches them to the
labeled episodes, and prints counts. Only Claude Code transcripts are replayed (Codex transcripts carry no tool
failure flag the retry gate can use); sessions are counted over the Claude Code files only.

Failure signal in the replay: a Bash tool result with `is_error: true` (the live hook reads `Exit code N` from the
PostToolUseFailure payload; the two are the same event). Unlike the labeler, no command prefix is exempted.

## Definitions (fixed now)

- Episode window: `[start, start + wall_s + 300 s]`.
- **Fired in episode** (primary recall): the gate has at least one decision point inside the window.
- **Fired at or before start** (literal reading, secondary): a decision point at or before `start`. By construction
  this is near zero for both gates (the retry gate needs two failures first; the done gate needs a correction
  first). It is reported so the structural limit is visible, not hidden.
- **False-trigger proxy:** decision points per 100 replayed Claude Code sessions that fall outside every labeled
  window of the gate's target class; also reported outside every labeled window of any class.
- **Retry gate, minutes after the warning point:** for each loop episode with a decision point inside its window,
  active minutes (event gaps over 600 s count as zero, the labeler's rule) from the first decision point to the
  window end; the share of those minutes where the warned command carried a `timeout` wrapper.

## Pre-registered thresholds

The gates are called "supported by the replay" only if all of these hold on the first run:

| Gate  | Recall (fired in episode) | False triggers | Other |
|-------|---------------------------|----------------|-------|
| Retry | at least 50% of loop episodes | at most 5 per 100 sessions | at least 1.0 h of loop time after the warning point |
| Done  | at least 15% of target streaks | at most 5 per 100 sessions | none |

Reasoning for the numbers: a 50% bar for the retry gate because a loop is defined by 3+ repeats of one prefix and
the gate keys on one exact form; 15% for the done gate because it only sees claims, and only claims with no run
after the last change. The false-trigger ceiling is what a user would tolerate from a one-line advisory.

Anything below a threshold is reported as missed. If the normalizer, claim phrases or the verification rule are
changed after the first run, every later number is labeled **post-hoc** in `RESULTS.md`; the first-run numbers stay
in the file unchanged.

## Cost budget

Each hook call at most 2 ms of added work on a typical ledger (`track` and `stop` on the paths that act, `guard`
with the retry check on top of its existing recall). Measured and reported in `RESULTS.md`.

## Rules the gates apply (also fixed now)

- Normalize: strip leading `cd X &&`, `VAR=val`, `sudo`/`env` (and their flags), `timeout [flags] [-s SIG] [-k D] N`
  in any combination; strip trailing `2>&1` and `| tail|head [-n] [-]N`; collapse whitespace.
- Completion claim: one of `done`, `fixed`, `works now`, `should work`, `ready`, `shipped`, `all set` as whole words
  in the last 600 characters, not within two words after `not`, `isn't`, `never`, `no`, `until`, `when`, `once`,
  `if`, `before`, `be`, `been`, `get`, `unless`, `won't` and the like, and not in a sentence ending in `?`.
- Verifying: a Bash command that is not read-only (`cat head tail ls grep rg find bfs wc file stat less jq echo pwd
  which`, `sed -n`, `git diff|status|log|show`), run after the last file edit (Edit, Write, NotebookEdit,
  MultiEdit) since the last correction. A later edit un-verifies.
- Correction: `corrections::correction` on typed user text (harness blocks stripped).
