# Can an agent screen the proposed methods?

The native selector supplied 34 candidate methods across 18 fictional requests. Taking every proposal yielded the exact expected methods on 7 requests. Both models kept every wanted method and removed all 16 extra proposals when explicitly asked to select which ones applied.

| Recipient | Neutral selection | Action and conflict check | Paired improvement from the added instruction |
|---|---:|---:|---|
| Claude Code, Sonnet 5.5 | 18/18 | 18/18 | 0 wins, 0 losses, 18 ties |
| Codex, GPT-6.2 Astra | 18/18 | 18/18 | 0 wins, 0 losses, 18 ties |

Each condition used a fresh tool-free session at low reasoning effort. All four calls finished within the 75-second limit. Each model saw one batch of the same 18 individually framed requests per condition. Codex received the neutral condition first and Claude received the action check first. Request order and method aliases were randomized once and held constant. The models saw only the request, opaque IDs, and each proposed method’s trigger and action. The scorer matched their selections against the previously frozen expected sets after collection. Per model and condition, screening corrected 11 requests and preserved the other seven. [Frozen prompts](prompts.json) · [Blinded batch](batch.json) · [Per-case scores and elapsed times](results.json)

The expected methods were all present among these proposals, so screening alone could produce a perfect score here. A missing method would be impossible to recover under this protocol. The trial measures an explicit method-selection step on a single batch per condition. Automatic behavior in everyday sessions, completion of the underlying tasks, reliability on new cases, and the cost of individual request processing remain open.

## Offline replay

The [original 18-case fixture](../cases.json) includes the held-back labels. Its digest is recorded in [source.json](source.json). The first command checks the recorded responses against the frozen prompts and case labels. The second reconstructs the model-visible input and the scorer’s ID mapping in a new directory using a local compiled Instinct binary. It creates a separate temporary bank for each fictional setting.

```sh
python3 score.py ../cases.json
python3 prepare.py ../cases.json /path/to/instinct --out rebuilt
cmp batch.json rebuilt/batch.json
cmp decoder.json rebuilt/decoder.json
```

For a fresh model measurement, construct a prompt from the base text, a newline, the condition text, a newline, and the compact JSON serialization of the batch. The scorer shows the exact serialization and verifies each recorded prompt’s SHA-256. Keep the decoder, results and expected labels outside the model session. Accept only valid JSON with one complete set of proposed method IDs per request.
