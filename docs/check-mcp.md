# Pure checks over MCP

`instinct_check` exposes the same deterministic core as `instinct check` to agents. Existing tool schemas are unchanged; this is one additive tool.

Arguments are exactly:

```json
{
  "operation": "run",
  "request_json": "{\"check\":{\"schema\":\"instinct.check/v1\",\"id\":\"example\",\"revision\":1,\"inputs\":{\"a\":\"bool\"},\"claim\":{\"op\":\"eq\",\"left\":{\"fact\":\"a\"},\"right\":{\"fact\":\"a\"}}},\"facts\":{\"a\":true}}"
}
```

Operations: `validate`, `run`, `explain`, `receipt`, `replay`. `request_json` is a raw JSON string, not a file path. This preserves duplicate-key detection and exact numeric tokens through the legacy MCP parser. The adapter strictly validates the raw MCP envelope as well as the embedded check. Unknown/duplicate arguments and unsupported operations return `isError:true` with a structured check error.

The returned text is byte-identical to the corresponding CLI JSON result (apart from the CLI newline). Predicate fail/abstain is a valid result, not a transport failure. Malformed requests are tool errors. All result authority/evidence labels remain unchanged.

No observation, attachment, shell execution, bank mutation, environment-derived scope or network access is exposed by this tool. Existing `instinct_feedback` checked-hit mode remains a separate explicitly granted operation. Pure checks may run with a corrupt/unreadable bank because they never load it.

The outer transport allows escaped representation overhead bounded to six times the largest inner request plus a small envelope budget; the inner ordinary/replay size limits remain unchanged. No input limit is lifted for the predicate engine. The existing MCP reader still reads line-delimited JSON; this tool does not redesign the entire transport.

This enables an agent to test a proposed predicate. It does not discover the predicate, authenticate facts or authorize actions. The research induction branch remains separate and unmerged until its own integration/validation gate.
