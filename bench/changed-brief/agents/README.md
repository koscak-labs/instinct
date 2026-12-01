# Does an agent remember Tess’s preferred handoff?

Tess previously approved a one-line client update that assigns the next action to each person. She later asked for that format again, described it differently for a new job, and explicitly requested a full paragraph on another occasion. Each request went to a fresh session of Codex (GPT-6.2 Astra) and Claude Code (Sonnet 5.5).

| What the agent received | Repeat | Paraphrase with new actions | Changed brief |
|---|---|---|---|
| No lesson | 0/2 | 0/2 | 2/2 |
| Same pasted lesson every time | 2/2 | 2/2 | 2/2 |
| Lesson selected by Instinct | 1 pass, 1 timeout | 2/2 | 2/2 |

On the paraphrase, both agents with Instinct answered `You: choose a swatch / Me: pack the samples`. On the changed brief, Instinct returned an empty packet. Both agents then wrote the requested paragraph. Pasting the full lesson every time also produced the requested format on all six attempts. The Codex repeat with Instinct reached its 180-second ceiling twice, once in the primary trial and once on an identical diagnostic retry. The table counts only the primary attempt. [Requests, responses and retry](trial.json)

The experiment used one fictional client, one previously banked lesson and one primary response per model and condition for each request. The runner called `decide` on the situation and appended any returned method, observation and exception to the writing prompt. In the static condition it always appended those same three fields. Instinct supplied the lesson on two of the three requests. Every arm received the same situation and project details. The grade checks Tess’s exact preferred format or the requested paragraph’s opener, action ownership and sentence structure. The unaided messages often conveyed both actions while missing her preferred layout. This small trial measures reuse of one known preference. [Earlier discovery](../../first-use/discovery.txt)

The public candidate reproduced the three fields the agents saw in both ordinary requests and returned an empty list for the paragraph request. The earlier public binary retrieved the one-line method on all three. This comparison checks the selection in Instinct itself.

From the repository root, regrade every saved response using Python’s standard library. The second command also creates a disposable bank, inserts the original public lesson, and checks the model-facing fields from three new native decisions. Both commands run offline.

```sh
python3 bench/changed-brief/agents/verify.py
python3 bench/changed-brief/agents/verify.py --binary target/release/instinct
```
