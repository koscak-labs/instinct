# Instinct details

Read this when the loop in SKILL.md is not enough.

## Scope and portability

- Pass the current project (`--project`, or `INSTINCT_PROJECT`) for project-specific work. Bank private or implementation-specific details in their project scope only.
- A path, device quirk or installed-tool workaround belongs to the machine where you verified it: bank with `--applicability-machine ALIAS` (MCP `applicability_machine`); recall with `--machine ALIAS` or `INSTINCT_MACHINE`. Leave general methods portable.
- One store per person or trust boundary. Before showing a sensitive example to a learning agent, replace identifying values with placeholders. Inspect saved evidence before sharing a lesson across tools.

## Accepted formats and defaults

- When a user accepts a specific format after correcting a draft, keep the smallest approved example and the change that made it work, scoped to that user and task.
- An explicit continuing default: `instinct default ID --project P --instruction "their words" --source-ref REF`; remove with `--clear`. A recalled `standing_instruction` lets you act on an ordinary repeat in that scope. A newer brief takes precedence. If the user withdraws the default and the replacement matters, ask for the missing detail. A hit grants no extra authority.

## Feedback hygiene

- Record each outcome once. On retries pass the same `--outcome-id` (MCP `outcome_id`).
- A wrong count is fixed with `instinct retract hit|miss ID`.
- `instinct instincts` lists lessons with at least two paid-off reuses. Its strength score summarizes past feedback; it is not the probability that today's answer is right.

## Another harness or no tools

Without persistence, use the lessons in the current conversation. To hand a lesson to another tool, give a short note: cue, first move, observed outcome, exception, and ask the receiving agent to check the new situation against it. A host that only runs subprocesses can call `instinct decide --q "..."` and read the `experiences` array.

## Idle review

`instinct dream --q USUAL --changed EXCEPTION` replays an ordinary case beside a changed brief. Compare the first move in each. It records no hits or misses; record feedback only after a real application.

For a host explicitly evaluating correction premortems, `instinct premortem --q -` accepts the user's correction on stdin. Treat empty output as a normal result and continue. A returned check carries its original situation and exception. Use the existing feedback command only after verifying the outcome. The [optional host adapter](../../../integrations/premortem/README.md) can select a caller-approved check before the host spends time running it. When a trusted reference exists, compare the same input on both versions and show the expected and observed results only if they differ. Recheck the repair before recording a hit. Leave routine prompts on the existing path.
