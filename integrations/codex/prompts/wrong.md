---
description: Record that the lesson Instinct recalled last was wrong or did not help, with a note
argument-hint: NOTE="<what was wrong>"
---
Record a miss on the lesson Instinct recalled last in this conversation. Note from the user: $ARGUMENTS

1. Find the id (`in-xxxxxxx`) of the most recent lesson Instinct returned here. If there is none, say so and stop. Do not guess an id.
2. Write a one-sentence note from the user's text and what actually happened (what the lesson said, what was true instead).
3. Record it with the `instinct_feedback` MCP tool (outcome miss) if connected. Otherwise run `instinct miss ID --note "..."` (store: `$INSTINCT_STORE`, default `$HOME/.local/share/instinct/bank.hxdb`; export `INSTINCT_STORE` to that path if unset).
4. Show the id, the note, and the new hit/miss counts (`instinct recall --q "<its when>"` prints them).
