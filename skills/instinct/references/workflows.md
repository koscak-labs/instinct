# Use Instinct on a decision

If someone says “try this with me,” pick the workflow closest to their question. Start with the task and any lesson the user has actually supplied. In a connected harness, `instinct_guide` accepts the same inputs as the CLI. On a phone or in an ordinary chat, use the questions in this table and the evidence visible in the conversation.

| When someone asks | Workflow | What to give them |
| --- | --- | --- |
| “Where do I start?” | `start` | One ranked first move, with its status as a candidate or a method that paid off before. |
| “What else could I try?” | `options` | Up to three different methods and the situation where each applies. |
| “How might this fail?” | `challenge` | The recorded exception for each matching method. If none exists, identify what would change your mind. |
| “Why that approach?” | `explain` | The earlier observation, its evidence and prior hit/miss counts. |
| “What if the brief changes?” | `rehearse` | Methods retained, dropped and introduced for the second brief. |
| “Could this work somewhere else?” | `transfer` | A source method, matching target lessons, and a prediction to test before treating the transfer as learned. |
| “Did I get the result I asked for?” | `verify` | An exact text comparison of the supplied expected and observed values. Missing observation stays open. |
| “That’s still wrong.” | `retry` | One applicable, previously successful check from the earlier task and current correction, when available. |
| “Can another agent take over?” | `handoff` | A short card with the task, method, prior evidence, exception and what the next agent still needs to check. |
| “What did we learn?” | `debrief` | A draft from the method tried, expectation, actual result and exception. Record feedback separately after judging whether the method helped. |

**Try a worked example** with `instinct guide review --example spreadsheet`. A contact export contains the expected postal code `00501`. Reopening it in the recipient's software shows `501`. The comparison detects the difference. The debrief captures how you found it, and the handoff tells the next agent to verify the delivered file again.

For an ordinary chat, try the same exchange in your own words. “I exported my contacts. I expected 00501 and the reopened file shows 501. What did we learn?” A useful card says “When exporting postal codes, reopen the delivered file using the recipient’s import settings. Here that exposed missing leading zeros. Check again if the destination only accepts numbers.”

To browse every walkthrough offline, run `instinct guidebook > instinct-guidebook.html` and open the file in a browser. On Windows PowerShell 5 use `instinct guidebook | Out-File -Encoding utf8 instinct-guidebook.html`. The file includes the fictional examples only. Use its copy buttons to take a result or an editable prompt to another chat.

## Use your own task

```sh
instinct guide prepare --q "Check whether a guest can open the shared document" --project studio
instinct guide rehearse --q "Draft the weekly client update" --changed "Write the full incident history for audit"
instinct guide transfer --q "Check a guest document link" --changed "Check a guest calendar invite" --test "Open the invite as a guest" --prediction "A guest can see the meeting time"
instinct guide verify --q "Reopen the contact export" --expected "00501" --observed "501"
instinct guide debrief --q "Export postal codes" --method "Reopen the delivered CSV" --expected "00501" --observed "501"
instinct guide retry --q "What is the confirmed workshop venue?" --correction "That's still wrong."
instinct guide run --steps options,challenge,handoff --q "Prepare the client update" --json
```

The recipes are `prepare` (start, options, challenge), `investigate` (explain, rehearse, transfer) and `review` (verify, debrief, handoff). A custom sequence accepts one to ten distinct workflows and returns their results in your order. Supply the inputs required by every step. The same scope applies throughout a sequence.

Use `instinct guide list` to see the ten example topics. Examples work in an empty installation and read their data from built-in fictional cases. Live queries use the current bank and scope. The guide returns its results to the caller. The host supplies observations, decides which checks to execute and chooses whether to save a lesson or share a handoff. A matching string alone says nothing about how the observation was obtained.

The MCP form of the custom example is `{"mode":"run","steps":"options,challenge,handoff","q":"Prepare the client update","project":"studio"}`. Add one of `project`, `persona`, `harness`, `harness_version` or `machine` to select the applicable scope. For CLI automation use `--json`. A single text argument may be read from stdin using `-`.
