---
name: instinct
description: Invoke FIRST, before replying to or acting on any request to fix, diagnose, draft, update, answer or decide something that may repeat earlier work (bug report, failing build, client complaint, export, review, formatting request, "we did this before"). It checks the experience bank for a lesson that fits. Also use when the user says "remember this", "don't do that again", "that's wrong" or "that worked"; after a correction is confirmed; after you find a method that works; at wrap-up of a session where a past lesson was applied, helped or misled; and when a changed brief may contradict an old lesson. Uses the `instinct` CLI or MCP tools.
license: Apache-2.0
metadata:
  author: Filip Koščák
  version: "0.3.0"
---

# Instinct

## The loop

1. Recall first, before listing files or editing: `instinct recall --q "<symptom and goal in the words of the question>" --k 3` (MCP `instinct_recall`). Include the requested output format and any exceptions in the query. If the bank returns nothing, proceed using the current brief.
2. Select the methods that apply to this request. Match each HOW to an action the user wants now. A quoted task may be text to edit. A changed brief may rule out a usual method. If none fit, use none. For the selected methods, check WHEN, RECONSIDER and VALIDITY. Apply a proven method directly. Try a candidate as a cheap first check.
3. Act, watch for the predicted signal, change course when it is missing.
4. Report the outcome once, in the turn you learn it: `instinct hit ID --note "what you saw"` if it paid off, `instinct miss ID --note "what went wrong"` if it misled. Overridden by the brief or inconclusive: record nothing. Reading a lesson earns no hit.
5. Bank after a confirmed fix, a found method, or "remember this" (below).
6. `instinct` not on PATH: tell the user in one line how to install it (`cargo install --locked instinct-cli`, or the Claude Code plugin), then continue without the bank. The bank needs no setup: it defaults to `~/.local/share/instinct/bank.hxdb`, and `INSTINCT_STORE` overrides it.

## Bank a lesson

```sh
instinct bank --title "Imperative changelog bullets" \
  --when "write the changelog entry for a release; draft release notes" \
  --found "past-tense bullets were rejected" \
  --how "write each bullet imperative (Add, Fix) under Keep a Changelog headings" \
  --evidence "user merged it; changelog lint passed" \
  --reconsider "repo has its own changelog style guide" \
  --tags "release notes;changelog bullets;CHANGELOG.md"
```

MCP: `instinct_bank` with the same fields; outcomes via `instinct_feedback` (`id`, `paid_off`).

**Write `when` in the words a future asker will use**: the task and symptom as someone would type it next time, not the fix and not this session's file names. Put 2 or more distinctive alternative phrasings in `--tags`, separated by semicolons. Recall matches words; a `when` in the fix's vocabulary will not be found by the question.

`evidence` is a real result (test, measurement, the user's confirmation), never a claim. `reconsider` is an observable condition that would make a different first move better. Never bank credentials, raw transcripts or unconfirmed guesses.

## When the same pattern might show up somewhere new

If a useful observation links people, objects or stages of a process, save its directed facts and measured outcome with `instinct_analogy` (`learn`). For a new problem, identify the facts actually present and name the relationship the user wants to test. Use `discover` to search the scoped bank across vocabularies. For an intervention, record what you changed, what you measured and which setup details you observed beforehand. Supply those roles and conditions as `grounding` when learning and when consulting the bank. Include all plausible endpoints if several are available. Give the user the proposed pair, a cheap test and one outcome that would refute it. Record what you observe. When outcomes split, `contrast` can suggest a measured difference to test on fresh cases. Run `instinct analogy demo` or read the [guide and example](references/analogy.md).

## Research search decisions

When a recalled method would discard a branch of a mathematical search, check the exact problem first. For supported Exoo cores and room swaps use `instinct_research_check` or `instinct research check`. Only `prune` excludes the entire submitted branch. For `keep_representative`, keep one complete assignment from each swap orbit, including singletons. An error or `explore` leaves the branch open. Record a hit only after observing how the method affected a task. [Research guide](references/research.md)

## Narrowing

A miss that reveals a boundary: `instinct review ID --state quarantined --reason WHY --source-ref REF`, then bank the narrower lesson under a new title. Machine scope, projects, standing defaults, retries and handoffs: [references/details.md](references/details.md). Storage and Helix internals: [references/architecture.md](references/architecture.md).
