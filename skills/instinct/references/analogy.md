# Carry a discovery into a different field

An assistant learns that a van delayed a soundcheck, which delayed the start of a concert. Later an editor asks if a missing photograph could delay a magazine. The assistant can retrieve the relationship between those events even though the two situations share no names. It can ask which photo holds up which issue and test that prediction against the production log.

```sh
cargo run --locked --offline --bin instinct -- analogy demo
```

The demo uses a temporary Helix DB. One stock photograph changes the outcome. [Inputs and expected decisions](analogy-demo.json)

## Teach and test

The CLI reads a JSON object with `instinct analogy OP --input FILE`, or from stdin with `--input -`. MCP agents call `instinct_analogy` with `{"op":"…","input":{…}}`. The caller supplies facts in triples of **subject, predicate, object**. An agent reading ordinary prose chooses those facts and the relationship the user cares about. That choice matters. For example, a route map establishes connections. Evaluating a claim about arriving by noon also takes departure and arrival times.

| Operation | Input | What the agent gets |
| --- | --- | --- |
| `learn` | `id`, `domain`, `context` triples, one `observed` triple and an `evidence` description | A saved source example. Use a witnessed outcome whose endpoints already appear in the facts. |
| `discover` | Target `domain`, stable `case` ID, `facts` triples and `outcome_relation` | A proposed triple drawn from a matching source, or an abstention. The caller supplies the target predicate and the engine infers the endpoints and searches for matching lessons. |
| `predict` | The discover fields plus a lesson `id` and `roles` object | A targeted comparison. Use `{}` to infer predicate correspondences, or supply source-to-target predicate pairs when their meanings are known. |
| `observe` | The returned lesson `id`, target `domain`, `case`, issued `claim`, boolean `confirmed` and concrete `evidence` | One recorded outcome. Missing evidence, a changed claim or an opposing verdict on retry cannot earn credit. Leave unresolved predictions open. |
| `contrast` | Lesson `id`, target `domain`, categorical `measurements` to compare and `holdouts` containing reserved case IDs | Conditions that distinguish the recorded successes from failures in the training cases. Each carries separate scores for reserved cases, including misses and abstentions. |

Your CLI, MCP server and later processes see the same local bank when configured with the same store, project and persona. Set `--store PATH` on the CLI or server. The CLI also accepts `--project` and `--persona`. For a machine-specific experiment in a shared bank, use `--machine-scope ALIAS` throughout its CLI lifecycle, or set `INSTINCT_ANALOGY_MACHINE` on the MCP server. An explicit alias has its own source lessons, predictions and outcomes. Omit it for portable lessons. Counts are local reports on distinct case IDs. The engine does not authenticate the evidence a caller describes.

## Can I act on this lesson?

Suppose an agent changes a source photograph and sees the contact sheet change. Save the direction of that experiment as `["source-photo","changes","contact-sheet"]` with its observed facts and evidence. Record the setup at the time of the edit.

```json
{"intervention":"source-photo","measurement":"contact-sheet","conditions":{"export":"live-linked"}}
```

Include that object under `grounding` on `learn`. For the next task, inspect which assets the agent can edit, which outputs can be checked, and whether the export uses a live link or a frozen copy. Put those details on `discover` or `predict` before testing the outcome.

```json
{"intervention":["cover-photo","logo"],"measurement":"printed-proof","conditions":{"export":"frozen-copy"}}
```

A hypothesis reports `endpoint_basis`. With `declared_roles`, both endpoints satisfied the target roles you supplied. With `structure_only`, the graph shape supplied the endpoints. Each candidate endpoint must appear in the facts. Arrays let the agent name every plausible editable asset or measurable output and let the matcher choose among them. An ID in an audit trail belongs in the facts if relevant. Include it among the interventions only if there is an actual operation on it. If the evidence leaves several different answers, the engine can abstain.

If updating a frozen copy fails to change the proof, record the issued claim and the observed file hashes with `observe`. Further requests about that same outcome under the same export setting are suspended. Another outcome, such as whether the export job ran, has its own evidence. A live-linked export can still be tested. The engine relies on the caller to identify the relevant setup dimensions and report their values from evidence available before the intervention. A previously unseen combination is another hypothesis. Omit a setting you cannot establish. An incomplete setup for a conditional lesson gives the agent a reason to abstain. Use consistent categorical labels. An added or renamed dimension, or an explicitly unknown reading, also leaves the setup unresolved.

Use `"refutation_scope":"global"` on a negative observation only when the evidence covers every setup for that lesson in the target domain. This broader finding also suspends grounded cases. Lessons recorded without conditions keep the original domain-wide feedback behavior.

## What makes a transfer possible?

Every source entity and predicate is treated as a variable. Repeated names keep their meaning throughout the mapping. Different source entities remain distinct. A match preserves direction, shared endpoints and repeated predicate names. Different embeddings may fit the target. Instinct will issue a hypothesis only if the possible matches it finishes agree on one new triple. A missing measurement or an open alternative can be the most valuable thing the agent reports.

The engine accepts any domain name. A source may have up to 12 connected premises with an outcome grounded in that graph. A target may have up to 96 facts. Discovery first screens out structurally impossible lessons. If more than 16 plausible sources remain, the agent can select a lesson explicitly with `predict`. Each source search stops at 100,000 attempted bindings. A limit, a disagreement, or an already-observed output gives the caller a reason to narrow the question. A structural match cannot establish causation, compute quantities or grant a mathematical exclusion. Use a domain experiment or the [exact research checkers](research.md) for those claims.

A counterexample on a lesson without recorded conditions suspends it in the target domain. Other domains keep their own evidence. When the rule is too broad, compare existing outcomes using measurements such as whether a backup was available. Reserve separate cases for testing before inspecting their outcomes. An absent measurement is unknown. A candidate condition can guide another experiment. [Transfer trial](../../../bench/analogy/) · [Experiment with held-out conditions](../../../bench/analogy-contrast/) · [Grounded interventions and fresh-agent results](../../../bench/analogy-grounding/)
