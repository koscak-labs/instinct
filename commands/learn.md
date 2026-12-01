---
description: Bank the fix that just worked in this conversation as an Instinct lesson, then show it
argument-hint: "[optional hint about which fix]"
allowed-tools: mcp__instinct__instinct_bank, mcp__instinct__instinct_recall, Bash(instinct bank *), Bash(instinct recall *)
---
Bank the fix that just worked in this conversation as one Instinct lesson. Extra hint from the user, if any: $ARGUMENTS

1. Pick the single fix that was verified in this conversation (a command ran, a test passed, the error went away). If nothing was verified yet, say so and stop. Do not bank a guess.
2. Write the lesson:
   - title: short, names the problem.
   - when: the words a future question would use, as the user would type it when the problem shows up again (symptoms, error text, tool names), not a description of this session.
   - found: the cause, one sentence.
   - how: the exact fix or command.
   - evidence: what you observed that proves it worked.
   - tags: 1 to 3 lowercase words.
3. Bank it with the `instinct_bank` MCP tool. If that tool is not available, run `instinct bank --title ... --when ... --found ... --how ... --evidence ... --tags ...` (the store is `$INSTINCT_STORE`, default `$HOME/.local/share/instinct/bank.hxdb`; set `INSTINCT_STORE` to that path if unset).
4. Read it back with `instinct_recall` (or `instinct recall --q "<the when text>"`) and show the saved lesson to the user: id, when, how. Confirm the `when` finds it. If it does not, rewrite the `when` and bank again.
