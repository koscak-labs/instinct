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

---

# Addendum: verify-before-done v2 (pre-registered before any v2 code ran on the replay)

Written after the v1 results (`RESULTS.md`) and before the first v2 replay. Source of the idea: a separate private
labeling of the 41 claimed-done episodes where agents did run something, labeled by what the check missed
(a partial check, the wrong environment, the wrong artifact, a stale result), with the real target often named earlier
in the same session. Labels live in the private evidence dir (`verify-gap.jsonl`); only counts come into this repo.

## The gate

`INSTINCT_DONE_GATE=2` selects v2 instead of v1 (`1` stays v1; unset or anything else is off). Advisory, once per
claim, never when `stop_hook_active` is true, no model calls.

- **Targets** come from typed user messages in the session (same typed-text rules as v1: harness blocks stripped),
  newest first, at most 12 kept:
  - URLs and bare domains (a fixed list of top-level domains: com, ai, io, net, org, dev, app, sk, cz, co, me, sh, local);
  - IPv4 addresses and `host:port` with a numeric port;
  - file paths: tokens starting with `/`, `~/`, `./` or `../`, or containing `/` and ending in a file extension;
  - version and model strings: `v1`, `v1.2`, `1.2.3`, and `<family>-<digits>[-.<digits>]` for the families claude, opus,
    sonnet, haiku, gpt, gemini, llama, qwen, mujoco, grok, deepseek, mistral;
  - device and channel words, whole words, case-insensitive: phone, iphone, android, telegram, browser, "public link",
    live, prod, production. `staging` is deliberately not in the list (agents test there; the user is elsewhere).
  - plus the `how` of any project-bank lesson in scope that says "verify on" or "check on" (the words after the phrase
    up to the end of the sentence, at most 60 characters). The replay has no bank, so replayed numbers exclude this source.
- **Active turn:** the turn (since the last typed user message) contains an Edit, Write, NotebookEdit or MultiEdit
  call, or a Bash command that is not read-only.
- **Calls considered:** every tool call since the last edit in the turn (the whole turn when it has no edit tool).
- **Touched:** a target counts as touched when its normalized form (lowercase, scheme and `www.` and trailing `/`
  removed, leading `./` and `~/` removed) is a substring of a normalized call (the Bash command, or the tool name plus
  its file path, pattern, path or URL), or, for a file path whose last component has an extension, when that last
  component is. Words match as whole words.
- **Fires** on a final message with a completion claim (same phrases as v1), in an active turn, when targets exist and
  none is touched. Message: `You said it is done, but your checks did not touch what the user will use: <up to 3
  targets>. Check there and report what you saw.` The three shown are the newest targets.
- No targets: silent. Once per claim: the ledger key is the hash of the claim text.

## Replay scoring

- **Target episodes:** the 41 episodes labeled b, c, d or e (partial check, wrong environment, wrong artifact, stale).
  Matched to the session transcript by session id and start time. Episodes in Codex transcripts are excluded from the
  denominator and counted separately.
- **Fires at the episode's claim:** a v2 decision point in `(start - 1800 s, start]`, where `start` is the first
  correction of the episode (the claim comes just before it).
- **Headless exclusion:** sessions with an episode labeled `x` (scripted or headless prompts, 13 found) are removed from
  both the recall denominator and the false-trigger count.
- **False triggers:** v2 decision points per 100 replayed non-headless Claude Code sessions that fall outside every
  labeled episode window of any class in `episodes.jsonl`, `[start - 1800 s, start + wall_s + 300 s]`.
- **Also reported, not scored:** decision points per 100 sessions in total, and recall counted with a window that
  reaches the end of the episode.

## Bars (fixed now)

| Measure | Bar |
|---|---|
| Recall at the episode's claim | at least 30% of the 41 (b to e) episodes |
| False triggers outside labeled episodes | at most 5 per 100 sessions |
| Cost per call | at most 3 ms added, measured the way `cost.mjs` measures |

First run reported as-is. Any change to the target rules, phrases or windows afterward is labeled post-hoc, and the
first-run numbers stay in `RESULTS.md`.

---

# Addendum 2: verify-before-done v3, "learned targets only" (replay only; pre-registered before it ran)

Written after the v2 results and before any v3 code ran. Nothing is added to the product unless v3 passes.

## The rule

Typed-message targets are ignored. Targets come only from corrections:

- When a typed correction (`corrections::correction`) in project P names a target (same target kinds and the same
  extraction as v2), the target becomes **learned for P** from that moment on. Kept per project, newest 12.
- At a later claim in project P (completion phrase, in a turn that changed something, as in v2): fire when at least
  one target is learned for P at that moment and no tool call since the last edit touched any of them (the v2
  "touched" test). Message targets shown: the three newest learned.
- Learning is simulated **chronologically across all replayed sessions**, in timestamp order. A target is learned only at
  its correction, so a claim before that correction, in any session, cannot fire on it. This is the miss the rule learns
  from. The session of the first correction gets no earlier fire.
- **Project** is the miner's dominant-keyword topic of the session (the topic of each session in the private
  `verify-recur.jsonl` family, computed the same way for every non-headless Claude Code session). Sessions with no
  topic keyword (`other`) neither learn nor fire. The topic table is private and passed to the script as a file.

## Scoring (same definitions as v2)

Same 41 target episodes (b to e), same headless exclusion, same windows: recall is a decision point in
`(start - 1800 s, start]`; false triggers are decision points outside every labeled window of any class, per 100
non-headless sessions.

## Bars (fixed now)

| Measure | Bar |
|---|---|
| Recall at the claim | at least 20% of the 41 |
| False triggers outside labeled episodes | at most 3 per 100 sessions |
| Cost per call | at most 3 ms; measured only if it is built, which happens only if both quality bars pass |

**Secondary, not a bar:** time-weighted catch. Active minutes of the caught episodes (the labeler's `active_s`)
against the number of fires outside labeled windows ("extra fires"), and minutes per extra fire.

Run once, first run reported as-is. If it passes, it is wired behind `INSTINCT_DONE_GATE=3` on the bank (the
correction prompt creates a lesson tagged `verify-on`). If it misses, it is written up in `RESULTS.md` and nothing
ships; PR #116 stays a draft as the record.
