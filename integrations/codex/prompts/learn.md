---
description: Bank the fix that just worked in this conversation as an Instinct lesson, then show it
argument-hint: [HINT="which fix"]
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
3. Bank it with the `instinct_bank` MCP tool if the instinct MCP server is connected. Otherwise run `instinct bank --title ... --when ... --found ... --how ... --evidence ... --tags ...` (store: `$INSTINCT_STORE`, default `$HOME/.local/share/instinct/bank.hxdb`; export `INSTINCT_STORE` to that path if unset).
4. Read it back with `instinct_recall` (or `instinct recall --q "<the when text>"`) and show the saved lesson: id, when, how. If the when text does not find it, rewrite the when and bank again.
