# Teach another agent how to choose

A useful case records what you observed, which action worked, and where you checked the outcome. Several cases can teach a distinction that a single instruction loses. For instance, an old export can originate with the producer, the shared copy or the path the recipient actually opened. Checking the recipient first can save a needless rebuild.

Try a method with eight local file fixtures. This explicitly saves the method to your bank, scoped to the named project.

```sh
instinct bank --from builtin:verify-handoff --project handoff
instinct recall --project handoff --q "Verify an artifact handoff with the wrong revision"
instinct decide --project handoff --q "Verify an artifact handoff with the wrong revision" \
  --facts '{"recipient_matches":false,"destination_matches":true}'
```

In the last call the shared copy already has the requested revision. The matching examples point to the recipient’s selected version or read path. Check that against a fresh read before declaring success. [Fixture evidence](verify-handoff.json)

## Teaching from your own work

1. Pick a recurring decision and name its observable checks. A Boolean key has the same meaning across your examples. Costs are relative to one another. A quick local read might cost 1 and a manual inspection 5.
2. Record each observed case with its own stable `ref`, all declared facts, and the action that actually worked. Put it in the optional `cases` field of the ordinary bank request or use `instinct bank --cases -` with the usual lesson fields. You can also import a complete lesson using `instinct bank --from FILE --project NAME`. The built-in fixture above is a complete example of the format.
3. Use ordinary `instinct_recall` with a task query. After observing the suggested check, call again with the same query and a `facts` object. With a shell, `instinct decide --q ... --facts ...` returns the decision, matching references, and any conflicting references in `experiences[].case_advice`. Omit unknown values. A single supported action is a candidate to verify.
4. If the task now uses different language, pass the same observed keys under the same project. When text retrieval is empty, at least two recognized facts can find a single eligible casebook. If several books fit, add the intended decision to the query.
5. After an actual reuse, record one `hit` or `miss`. To teach an exception, include the full observed facts and the action that eventually worked. In MCP use `instinct_feedback` with the usual `id`, `paid_off`, `project`, and `outcome_id`, plus `case: {"facts":{...},"action":"..."}`. In the CLI use `--case JSON` or `--case -`. Use the same outcome ID on retries. A conflicting ref or verdict stops the write. With the same facts and different successful actions the book retains both accounts, so the next agent can see the ambiguity.

The engine ranks unanswered checks by how many pairs of distinct cases with different actions their answers would separate, divided by cost. Repeating an identical example under another reference adds provenance without adding voting weight. Case storage uses the local personal bank and normal project, machine, persona and harness eligibility. Incoming records are data. The agent performs and verifies any real-world action separately.

## Choose a teaching case

Ordinary recall works with the evidence you already have. When getting another verified outcome costs time, you can ask which case to check next. Use this experiment when two actions have been observed and it makes sense that at most two of the declared Boolean checks determine the outcome.

For example, find out when the recipient of a ZIP handoff gets the requested document. Save two fixture receipts, then use the lesson ID printed by the bank command:

```sh
instinct bank --from builtin:zip-handoff --project delivery
instinct guide experiment --project delivery --id LESSON_ID
```

- The response names its assumption. `next_case.facts` describes a case whose verified label will eliminate as many rival explanations as possible in the worst case. The vote counts show how many explanations predict each outcome. The selector treats each new outcome as costing one observation. When only certain cases are available, pass their full fact objects with `--pool JSON` or `--pool -`. An empty pool asks for the current result only.
- Read the actual outcome. Bank the same lesson with the new case and a stable evidence reference. If this was a real reuse, normal feedback with `--case` can attach it as well. Use `--after-ref REF` to compare the rule counts with and without that single receipt, holding the rest of the evidence fixed. Duplicate evidence gets zero credit. A contradiction can falsify the whole family.
- To ask about a new situation, supply the observed checks with `--facts JSON`. A prediction requires every surviving explanation to agree for every completion of the unknown facts. With one model left, `rule.checks` and `rule.outcomes` show its truth table. Test it on fresh cases. If the pool cannot distinguish the remaining explanations, the result has `next_case: null`.
- From any connected harness call `instinct_guide` with `mode: "experiment"`, `id`, the same scope, and optional `facts`, `pool` or `after_ref`. The call is read-only. Proposed cases and model votes add no hits to the lesson.

## Bring a checked research result into the bank

Save the JSON from a GNOSIS `check` run, then import it in the project where a future agent will need it. For example, with a saved water saturation pressure report:

```sh
instinct bank --from water-check.json --project water
instinct recall --project water --q "water saturation pressure"
```

A harness can send the same report as `instinct_bank` with `replay` and `project`. Instinct pairs the held-out observations by ID, recomputes the errors and checks the reported comparison. The lesson keeps the stronger alternative, source, units, sample size and limits. It starts with zero reuses. Use a fresh batch before applying the conclusion more widely.
