---
description: Show what Instinct already knows that fits the topic
argument-hint: TOPIC="<topic>"
---
Show what Instinct knows about: $ARGUMENTS

If no topic was given, use a one-line summary of what we are working on right now.

Call the `instinct_recall` MCP tool with that topic (k = 3) if the instinct MCP server is connected. Otherwise run `instinct recall --q "<topic>" --k 3` (store: `$INSTINCT_STORE`, default `$HOME/.local/share/instinct/bank.hxdb`; export `INSTINCT_STORE` to that path if unset).

Show each lesson with its id, WHEN, HOW and hit/miss counts, exactly as returned. If nothing fits, say "Instinct has nothing for this yet" in one line and do not invent a lesson. Remember the id of the top lesson: `/prompts:wrong` refers to it.
