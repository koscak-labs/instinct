# Give the agent the current evidence after a correction

When a user corrects a decision, a host can look up one check that has paid off before. For example, an invoice draft can still show the face value after a credit. The current settlement record lets the agent answer what was actually paid.

On this branch, call `instinct premortem --q -` with the user's own message on stdin and the same scope flags used for recall. It prints one JSON object with the lesson ID, situation, earlier observation, check and any exception. It stays silent on an ordinary request, a weak or missing match, or a packet over 320 bytes. The existing threshold requires two reported hits and a smoothed payoff rate of at least 0.6. A user's reported hit is evidence of prior usefulness, not independent proof of a new fact.

A host that already has the authoritative records can use the lesson ID to select one of them. Bind IDs at setup, using a local bank's actual IDs. Supply only records authorized for this agent and task. Refresh the records from the source for each request. The adapter treats their names as keys and returns the text verbatim as data. It never opens a file named by the bank or executes a stored command.

```sh
python3 integrations/premortem/current_record.py --project billing < request.json
```

A request has this shape. Replace the illustrative ID with the ID from your bank.

```json
{
  "correction": "No, I asked for the settled invoice amount.",
  "bindings": {"in-example": "settlement"},
  "records": {"settlement": "30.00 settled. Further payment of 60.00 pending."}
}
```

A match returns `{"source":"settlement","text":"30.00 settled. Further payment of 60.00 pending."}`. Valid abstentions produce zero bytes. An absent binding, missing record or record over 240 UTF-8 bytes is a reason to continue the normal task without adding context. Errors return a nonzero exit code. Treat the sourced text as reference material. Verify the resulting action before awarding feedback.

The adapter is opt-in. The [paired experiments](../../bench/premortem/README.md) include all the outcomes, token counts, quiet controls and limits.
