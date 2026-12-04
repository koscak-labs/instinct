# M10 Independent held-out pilot protocol

Status: protocol design. No pilot has been run under this protocol.

## Purpose

Measure whether Instinct's check system reduces total agent work on real local staging tasks, compared to a capable agent with the same tools but no checks.

## Arms

| Arm | Agent setup | Instinct | Checks |
|---|---|---|---|
| A: Unaided | Same model, same tools | Off | Off |
| B: Recall only | Same model, same tools | Recall on, checks off | Off |
| C: Full system | Same model, same tools | Recall on, checks on | On, routed |

## Task selection

Tasks come from two sources:
1. **Frozen repository:** 10 real staging tasks from past Claude Code/Codex sessions where a correction was made. The correction is hidden from the agent; the task description is what the agent saw before the mistake.
2. **X pipeline:** Tasks derived from pain-point clusters in `pain-points/ledger.jsonl` with `instinct_fit=strong`.

Each task has:
- A staging directory with real files (Git repo, build artifacts, config)
- A written goal (1-3 sentences)
- A hidden acceptance test (a script that checks the outcome)
- A hidden correction (what the human actually fixed)

## Procedure

1. Freeze all tasks, acceptance tests and correction evidence before any model run. SHA-256 of the frozen set.
2. For each task, run all three arms with the same model, seed and tool budget. Randomize arm order per task.
3. Record: task outcome (acceptance test pass/fail), total tool calls, total tokens, wall time, corrections needed, checks run, check verdicts.
4. The evaluator does not see which arm produced which result until scoring is complete.

## Scoring

Primary metric: **correct decisions per dollar** (acceptance tests passed / total API cost).
Secondary: corrections needed, check false alarms, abstention rate.

A null or negative result is reported honestly. A check that adds cost without improving outcomes is a regression.

## Minimum sample

10 tasks × 3 arms × 2 seeds = 60 runs. Report per-task and aggregate with standard error. Do not claim significance from 10 tasks; report the sample bound.

## Constraints

- No live production systems. All tasks use disposable staging directories.
- No model calls during scoring. Acceptance tests are deterministic scripts.
- No shared state between arms. Each arm starts from the frozen staging snapshot.
- The frozen set is not modified after any model run. New tasks go in a separate round.
