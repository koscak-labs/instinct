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

### Collect a record only when it is needed

If the current record requires running a diagnostic, pass `--select-source` with just `correction` and `bindings` on stdin. The adapter returns an object such as `{"source":"settlement"}`, or zero bytes. Map that key to the host's own read-only function and call it once on a match. Keep the mapping scoped to the current user, project and task. A match selects what to inspect; the returned observation determines what happened.

For example, a host can look up the first response to a campaign link only after Instinct matches a previously useful redirect check. A routine request or an unknown lesson ID costs no diagnostic run. The [verified repair trial](../../bench/premortem/verified-repair/README.md) measures the additional diagnostic separately from the model's calls.

If a trusted verifier can also supply an expectation, call `--mismatch` with that source's record in the form `{"expected":"…","observed":"…"}`. Use the same input and conditions for both measurements. An authoritative contract or known-good fixture can supply the expected value. A model's guess cannot. The adapter returns the source and both strings when they differ and the full JSON fits in 480 UTF-8 bytes. A match or missing observation is silent. Silence carries no pass verdict. The independent verifier still decides whether the repair worked.

### When the user says “that’s still wrong”

A host may include `previous_task` beside `correction` in any adapter mode. Supply the last substantive user request from the same active task, under the same permissions. Omit the field when the reference is uncertain. A specific new correction takes precedence. Instinct doesn't read chat history.

The native CLI accepts the same two strings on stdin. For example, a host can send this to `instinct premortem --turn -`:

```json
{"previous_task":"What was the final delivery address for this shipment?","correction":"That’s still wrong."}
```

For short English retries such as “still wrong” and “that's still incorrect,” this lookup compares the words of the original request with each eligible lesson's situation. One situation must match at least two cues and include all cues matched by every competitor, plus at least one more when there is competition. If more than eight candidates fit, the previous task exceeds 2,048 UTF-8 bytes, or the winning check lacks sufficient prior success, the host receives zero bytes. Keep running the normal task on silence. A fresh record still comes from the host's authorized reader.

[Three everyday tasks and reproducible checks](../../bench/premortem/short-retry/README.md)
