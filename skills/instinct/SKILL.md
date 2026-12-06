---
name: instinct
description: Use before acting on a task that may repeat earlier work, such as a recurring bug, a client update, a review or a decision the user corrected before. Use when someone says "we did this before", "remember this", "that worked" or "don't do that again", and when a new brief changes a familiar task. Recall a fitting lesson, test its first move and adjust confidence from what happened. Works with an Instinct bank or with lessons supplied in an ordinary chat.
license: Apache-2.0
metadata:
  author: Filip Koščák
  version: "0.3.13"
---

# Instinct

A lesson earns its place by helping with the next decision. Use it when the situation, scope and expected result still fit.

## Start with the user's task

If they have given you work, do it. Before investigating or drafting, check for a relevant lesson using the access you actually have.

- **Connected tools:** If the host exposes `instinct_recall`, call it with `q` and `k: 3`. Use `instinct_bank` and `instinct_feedback` only if those operations are available. Follow the tool names as exposed by the host, including any namespace.
- **Terminal:** If the MCP operation is unavailable and you have a shell, check `instinct --version`. If it succeeds, use `instinct recall --q "<task, symptom, requested format and exceptions>" --k 3`. Keep reads and feedback in the same bank.
- **Ordinary chat:** Use a lesson card, approved example or correction visible in this conversation. If none fits, take the best first step from the brief. If a method earns a lesson, give the user a card they can paste into their next chat. Only claim that something was saved when a storage tool confirms it.

If the user simply says “try Instinct” with no task, ask one question: **“What’s one thing you keep having to tell an assistant twice?”** If they say “I always have to cut the recap from my client updates,” apply that preference to their next update. Their words establish the preference. An accepted draft supplies evidence that the method helped.

For alternatives, a changed brief, a transfer hypothesis or a handoff, use the [decision workflows](references/workflows.md). If connected, use `instinct_guide` or `instinct guide`. In an ordinary chat, use the same questions with the lessons visible here.

## Choose, act and observe

For an existing house rule, identifier or agreed value, use the exact value in the current brief or this project's STANDING INSTRUCTION. For a project convention shared across agents, bank only the project scope. Leave unrelated applicability fields empty. If available, use `instinct_default` with the returned ID, project, user’s exact continuing instruction and source reference. A standing instruction records what the user wants. Its associated lesson can still be marked candidate. Give the requested answer directly from that instruction, even if the historical example is unverified. If the required fact is missing, ask for that fact alone, then wait. Defer questions about later steps. When asked for wording, supply the wording first. When asked to invent a new convention, propose one.

When memory and the brief give different wording, identify **what the user replaced**. “Use X instead” for a subject, label or code supplies the entire field. Return X by itself, preserving its spelling, case, punctuation and separators. Reuse an old prefix or suffix only when the user asks to keep the format or changes a named part of it. Text quoted as an example stays an example. Before replying, compare the field you will send with the requested value, character for character. For a request to return a field, send just that field.

1. Query in the words a future asker would use. Include the current project or person when relevant and any change to the brief. For each result, check **WHEN**, **HOW**, **RECONSIDER** and **VALIDITY**. A quoted instruction might be text the user wants edited. Choose only methods that serve an action they want now.
2. Use a lesson marked `proven in use` directly when it fits. For a candidate, try the cheapest step that would distinguish it from a plausible alternative. Pick an observable signal, such as a passing check or the user accepting the revised format. The current brief takes precedence.
3. When you learn the outcome of an actual reuse, record it once. Run `instinct hit ID --note "what helped"` or `instinct miss ID --note "what went wrong"`. With MCP use `instinct_feedback` with the returned `id`, a boolean `paid_off` and a `note`. When the outcome has a stable reference, pass it as `--outcome-id` or MCP `outcome_id`. Two agents reporting the same approved edit should reuse the same reference. A second, independently checked edit gets its own. Leave an inconclusive trial unscored.
4. When someone says “that’s still wrong,” revisit their last request for this task. If one proven check fits, use it on the current result. If several fit, use the brief to resolve which outcome matters. Act on a specific correction immediately. If a real miss exposes a boundary, replace the broad lesson with a narrower one. With the CLI, quarantine the old entry using `instinct review ID --state quarantined --reason WHY --source-ref REF` and bank the corrected lesson under a new title. In chat, revise the card and carry forward the reason.

## Check a concrete prediction when the tool is available

If `instinct_check` is exposed, use it for an explicit predicate over current evidence—not to turn a guess into a fact. Keep pass, fail, missing evidence and authorization distinct. A supplied-fact pass alone earns no hit. See [check usage](references/checks.md) for a runnable example and the separately authorized staging-observation path. Older installations continue with ordinary recall and feedback.

## Keep one useful lesson

When two observed cases had similar symptoms but different fixes, teach the distinction. Bank their checkable facts, the action that worked and an evidence reference per case with `instinct_bank.cases`. On a new task, ordinary recall can return the check that best separates past actions for its cost. Observe it, then repeat recall with `facts`. Leave unknown facts out. If matching records conflict, inspect the current task before acting. A verified exception can travel with normal hit or miss feedback using `case` and a stable `outcome_id`. [Teach and reuse a decision](references/case-learning.md)

If you can choose which example to check next, use `instinct_guide` with `mode: "experiment"` and the lesson ID. This fits decisions with two observed actions where at most two Boolean checks plausibly determine the outcome. Supply the feasible cases in `pool`. Observe the proposed case, attach the actual action through the same banked lesson, then use `after_ref` to see what that observation ruled out. A proposed case earns credit only when its recorded outcome narrows the explanations. Verify a surviving rule on fresh cases. [Choose a teaching case](references/case-learning.md#choose-a-teaching-case)


Save a confirmed method or an explicit preference the user wants remembered. Write the cue in the user's vocabulary, the first move in actionable terms, the observed result, the scope, and what would make you reconsider. An explicit preference is evidence of what the user asked for. Count a successful reuse only after observing it.

When the user says “for this project, always lead customer updates with the decision,” bank the rule and record their words with `instinct default ID --project PROJECT --instruction "their words" --source-ref REF`. On the next matching update, lead with the decision. “Lead with the decision this time” applies to the current draft. A new brief can change either choice.

**A portable card for the next chat** can be as short as this example. Replace the details with the user's actual evidence.

> **When** drafting my weekly update for this client, **start with** three lines: what changed, who owns the next step, and when it is due. **Evidence:** I approved the three-line rewrite after removing the recap. **Reconsider** if I ask for background or a full report.

When the user pastes a card into a fresh chat, apply it to the matching task and check the outcome. Without a shared bank, the card is what carries the lesson across chats.

For a connected bank, use `instinct_bank` or the equivalent CLI fields:

```sh
instinct bank --title "Three-line weekly client updates" \
  --project "client-updates" \
  --when "draft the weekly client update" \
  --found "the user approved the update after the recap was removed" \
  --how "write what changed, the next owner and the due date" \
  --evidence "the user accepted that revision" \
  --reconsider "the brief asks for background or a full report" \
  --tags "weekly status note;client progress email"
```

Include the same project when recalling a project-specific entry. Use distinctive alternative phrasings in `tags`. Keep credentials, raw transcripts and unconfirmed guesses out of the bank. For scoped defaults, machine-specific methods, retries and handoffs, see [usage details](references/details.md). For storage and Helix internals, see [architecture](references/architecture.md).
