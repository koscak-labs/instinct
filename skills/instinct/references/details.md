# Instinct details

Read this when the loop in SKILL.md is not enough.

## Scope and portability

- Pass the current project (`--project`, or `INSTINCT_PROJECT`) for project-specific work. Bank private or implementation-specific details in their project scope only.
- A path, device quirk or installed-tool workaround belongs to the machine where you verified it: bank with `--applicability-machine ALIAS` (MCP `applicability_machine`); recall with `--machine ALIAS` or `INSTINCT_MACHINE`. Leave general methods portable.
- One store per person or trust boundary. Before showing a sensitive example to a learning agent, replace identifying values with placeholders. Inspect saved evidence before sharing a lesson across tools.

## Accepted formats and defaults

- When a user accepts a specific format after correcting a draft, keep the smallest approved example and the change that made it work, scoped to that user and task.
- An explicit continuing default: `instinct default ID --project P --instruction "their words" --source-ref REF`; remove with `--clear`. For example, “for every client update, lead with the decision” sets a default. “Move the decision up in this draft” applies to this draft. The prompt hook puts a matching default first so the next agent can use it without asking again. A newer brief takes precedence. If the user withdraws the default and the replacement matters, ask for the missing detail. A hit grants no extra authority.

## Feedback hygiene

- Record each outcome once. On retries pass the same `--outcome-id` (MCP `outcome_id`).
- A wrong count is fixed with `instinct retract hit|miss ID`.
- `instinct instincts` lists lessons with at least two paid-off reuses. Its strength score summarizes past feedback; it is not the probability that today's answer is right.

## Another harness or no tools

Without persistence, use the lessons in the current conversation. To hand a lesson to another tool, give a short note: cue, first move, observed outcome, exception, and ask the receiving agent to check the new situation against it. A host that only runs subprocesses can call `instinct decide --q "..."` and read the `experiences` array.

When a user wants a correction to carry into a fresh session, open the receiving harness on the same bank and project. Give it a new example with different facts and ask it to recall the method. Check that the recall call ran, that it returned the intended lesson, and that the agent applied the current facts. If the call never reached Instinct, check the host’s tool permissions. If it returned no lesson, inspect the saved cue and scope. Count a hit only after checking the resulting work.

To check one known lesson from the receiver’s terminal, run `instinct probe --expect ID --q "new task" --project PROJECT --k 3` against its bank. Use the same scope and result count as the receiver. A match prints the rank and exits zero. A miss distinguishes an empty result from a different selected lesson. The probe records no delivery or feedback. To check the host connection too, run the fresh task through the agent and inspect its actual recall call.

## Idle review

`instinct dream --q USUAL --changed EXCEPTION` replays an ordinary case beside a changed brief. Compare the first move in each. It records no hits or misses; record feedback only after a real application.
