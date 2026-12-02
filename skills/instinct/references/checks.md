# Checking a lesson's prediction

Use this only when the installed tool exposes `instinct_check`, or `instinct check --help` confirms the CLI. Older installations still support ordinary recall and feedback; don't invent a tool call or install anything implicitly.

A lesson may suggest what will happen. First name a predicate and the evidence needed to test it. If evidence is missing, leave the result unknown rather than filling it in from the prediction.

## Supplied-fact checks

Call `instinct_check` with `operation: "run"` and `request_json`: a string containing the JSON request. `validate`, `explain`, `receipt` and `replay` are also available. CLI equivalent: `instinct check run --input FILE|-`.

For example, check whether a reported inventory contains only permitted names:

```json
{
  "check": {
    "schema": "instinct.check/v1",
    "id": "allowed-artifacts",
    "revision": 1,
    "inputs": {"actual": "set<string>", "allowed": "set<string>"},
    "required_conditions": ["complete-inventory"],
    "claim": {"op": "subset", "left": {"fact": "actual"}, "right": {"fact": "allowed"}}
  },
  "facts": {"actual": ["release.bin", "scratch.env"], "allowed": ["release.bin"]},
  "conditions": {"complete-inventory": true}
}
```

This returns fail with the unexpected name. Removing `scratch.env` yields pass; withholding the completeness condition yields abstain. Assert completeness only when the actual evidence warrants it. The tool does not read a directory from these facts.

- **Pass:** the predicate holds for the supplied facts, not permission to act.
- **Fail:** a counterexample to that predicate; inspect its witness and revise the proposed action or hypothesis.
- **Abstain:** insufficient evidence or applicability; obtain the missing observation if authorized.
- **Error:** malformed request or exceeded limits; fix the request, never interpret it as a pass.

A predicate fail or abstain is a normal MCP result (`isError:false`). Malformed requests are tool errors. Receipts identify and replay supplied bytes; they neither authenticate facts nor earn successful-use credit.

## Actual staging observation and feedback

When explicitly authorized to inspect a trusted, quiescent Unix staging tree, the CLI supports `instinct check observe --root ABS --input policy.json`. Its artifact policy differs from the pure request above; see `docs/check-observation-wire.md` in the repository. Pure MCP `instinct_check` deliberately cannot observe directories or attach policies.

An explicitly attached artifact policy can support `instinct hit ID --check --root ABS --trusted-staging --outcome-id KEY --store BANK`. This is a separate mutation and requires a real lesson, matching scope and attachment. The corresponding MCP feedback path requires an owner-configured server root; a request cannot grant itself access. Unsupported platforms refuse checked hits without recording anything.

To explicitly withdraw a policy without deleting history, installations that support it provide `instinct check detach --lesson ID --store BANK`. This is a separate owner-requested mutation, not automatic cleanup: future checked hits refuse until explicit reattachment, while past observations and ordinary feedback remain. Older check readers fail closed on the revocation record; this command is not part of 0.3.5.

Do not record a hit merely because a supplied-fact check passed. Ordinary feedback describes an actual reuse outcome; check-verified feedback comes only from the authorized observation path. Keep failed predictions and unknown outcomes distinct.
