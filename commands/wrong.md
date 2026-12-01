---
description: Record that the lesson Instinct recalled last was wrong or did not help, with a note
argument-hint: "<what was wrong>"
allowed-tools: mcp__instinct__instinct_feedback, Bash(instinct miss *)
---
Record a miss on the lesson Instinct recalled last in this conversation. Note from the user: $ARGUMENTS

1. Find the id of the most recent lesson Instinct returned here (an `in-xxxxxxx` id from a recall, the prompt hook, or `/instinct:recall`). If there is none, say so and stop. Do not guess an id.
2. Write a one-sentence note from the user's text and what actually happened (what the lesson said, what was true instead). If no text was given, derive it from the conversation.
3. Record it with the `instinct_feedback` MCP tool (outcome miss), or `instinct miss ID --note "..."` (store: `$INSTINCT_STORE`, default `$HOME/.local/share/instinct/bank.hxdb`; set `INSTINCT_STORE` to that path if unset).
4. Show the id, the note, and the new hit/miss counts (`instinct recall --q "<its when>"` prints them).
