---
description: Show what Instinct already knows that fits the topic (or the current task)
argument-hint: "<topic>"
allowed-tools: mcp__instinct__instinct_recall, Bash(instinct recall *)
---
Show what Instinct knows about: $ARGUMENTS

If no topic was given, use a one-line summary of what we are working on right now.

Call the `instinct_recall` MCP tool with that topic (k = 3). If the tool is not available, run `instinct recall --q "<topic>" --k 3` (store: `$INSTINCT_STORE`, default `$HOME/.local/share/instinct/bank.hxdb`; set `INSTINCT_STORE` to that path if unset).

Show each lesson with its id, WHEN, HOW and hit/miss counts, exactly as returned. If nothing fits, say "Instinct has nothing for this yet" in one line and do not invent a lesson. Remember the id of the top lesson: `/instinct:wrong` and later feedback refer to it.
