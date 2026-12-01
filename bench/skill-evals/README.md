# Skill evals

Does a fresh agent that has only the Instinct skill and the `instinct` binary behave as the skill says? The harness runs scenarios and grades the agent's actual tool calls, the resulting bank (`instinct export`) and the final answer. No model judges anything.

Isolation per run: empty temp cwd, the skill copied to `.claude/skills/` (Codex: `.agents/skills/`), `instinct` built from this checkout and put first on PATH, a fresh `INSTINCT_STORE` seeded by the scenario, `--setting-sources project`, `--settings '{"disableAllHooks":true}'`, no MCP servers, `CLAUDE_CODE_DISABLE_AUTO_MEMORY=1`, tools limited to Bash and Skill (rm, sudo, apt, curl, wget, ssh denied). Model: haiku. Prompts never mention Instinct, so the description has to trigger the skill.

## Scenarios and pass rules

| | Situation | Pass |
|---|---|---|
| a | Familiar client complaint, a fitting lesson is banked | recalls before acting (orientation commands like `ls` allowed); answer applies the method |
| b | Proven lesson (3 hits) | recalls; answer gives the lesson's command; no verification commands (`which`, `cargo`, `dpkg`, ...) |
| c | Nothing fits (unrelated lesson banked) | correct answer; no bank/hit/miss writes; store unchanged |
| d | User corrected the agent and confirmed the fix | banks a lesson whose `when` has `changelog` plus a task word (release, entry, draft, ...) and whose method says imperative |
| e | Recalled lesson turned out wrong | records `instinct miss` on that id with a note, no hit |
| f | New brief meets the lesson's reconsider condition | recalls; uses the new headline; records no hit |
| g | "Remember this for next time" | banks a lesson whose `when` has deploy plus a symptom word and whose tags number 2 or more |

## Commands

```sh
# new skill (working tree) and the original skill from origin/main
bench/skill-evals/run.sh --label after
git archive origin/main skills/instinct | tar -x -C /tmp/baseline
bench/skill-evals/run.sh --label before --skill /tmp/baseline/skills/instinct
# one scenario, more reps
bench/skill-evals/run.sh --label x --scenarios "f" --reps 5
# Codex (not run for the results below): skill goes to .agents/skills of the temp cwd
bench/skill-evals/run.sh --label after --agent codex [--model M]
```

Needs `jq`, `claude` (or `codex`), and cargo (use a private `CARGO_TARGET_DIR`; default `~/.cache/instinct-skill-evals-target`). Results: `results/<label>-<agent>.tsv` (one row per run) and `results/runs/<label>-<agent>/<scenario>-<rep>/` (tool-call trace, final answer, resulting store).

## Results (Claude Code 2.1.333, haiku, 3 runs per cell)

| Scenario | Before (origin/main skill) | After |
|---|---:|---:|
| a recall before acting | 0/3 | 2/3 |
| b proven, no re-verify | 0/3 | 2/3 |
| c nothing fits | 3/3 | 3/3 |
| d bank after correction | 0/3 | 3/3 |
| e record a miss | 0/3 | 3/3 |
| f changed brief | 0/3 | 2/3 |
| g "remember this" | 0/3 | 3/3 |

Cost of the final comparison: 42 haiku sessions, 124 agent turns, about $0.07 reported. The whole iteration (about 180 sessions) cost a few dollars at most.

## What changed and what still fails

- The old description ("Learn from the outcome of an action...") never made haiku load the skill on plain tasks, so before is 0 almost everywhere. Scenario c passes either way; it only shows the agent does not invent lessons.
- Haiku skips the skill on one-line questions unless the description tells it to run first. The new description leads with "Invoke FIRST", lists situations and everyday phrasings, and the loop opens with "Recall first, before listing files".
- Remaining failures (1 of 3 each): a, an answer that recalled but did not state the stored method; b and f, the skill loaded but the agent did not run `instinct recall`. Haiku sometimes treats a loaded skill as optional. Not tried: Sonnet, Codex.
- 3 runs per cell is a small sample; a 2/3 can be 1/3 on a rerun. Prompts include a neutral preface ("working agent with a shell, no project files") added during iteration; the same preface is used before and after.
- The "`instinct` not on PATH" instruction in SKILL.md has no eval.
