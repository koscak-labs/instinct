# Structured export boundary

`instinct check export-boundary --input FILE|-` evaluates a proposed export against explicitly supplied policy. It never sends data, discovers accounts, opens a bank, follows a destination, or verifies a caller's policy authority.

```json
{
  "schema": "instinct.export-boundary/v1",
  "policy": {
    "allowed_recipients": ["team-a"],
    "allowed_fields": ["total"],
    "allowed_destinations": ["internal"],
    "allowed_labels": ["aggregate"],
    "scope": {"project": "lab"}
  },
  "export": {
    "recipients": ["team-a"],
    "fields": ["total"],
    "destination": "internal",
    "labels": ["aggregate"]
  },
  "conditions": {"complete_inventory": true, "explicit_policy_authority": true},
  "scope": {"project": "lab"}
}
```

The adapter constructs ordinary subset and membership predicates for the existing kernel. Recipients, fields and labels must be subsets of their explicit allowlists; the destination string must be an allowed member. Strings are exact: no address normalization, alias lookup or case folding. Sets reject duplicates. Empty explicit sets differ from missing facts. Missing policy inventories or export fields cannot establish a PASS; the kernel may still establish FAIL from another known violation.

Both required conditions are caller assertions, not independently observed evidence. Missing/false conditions or a missing/mismatched required scope abstain. A successful result means only that supplied facts satisfy supplied predicates. `authorization` remains `not_evaluated` and `sent` is always false.

Unknown fields, executable directives, malformed JSON and wrong types are errors. Input uses the same 1 MiB cap, strict JSON parser, fact limits and evaluation fuel as other pure checks. Results omit actual identifiers, field values, scope values and witnesses to avoid echoing private recipients or labels. Scope is enforced during evaluation but the redacted result is not a reusable scoped receipt. Retain the original request privately when auditing a result; never treat this summary as authentication or evidence about actual network activity.

This is the structured data-export slice of M7, not a general DLP scanner, account authorization system or outbound network interceptor. Live data inventory, actual delivery and external policy authority remain outside its supported model.
