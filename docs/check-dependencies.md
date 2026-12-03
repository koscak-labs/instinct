# Explicit check dependencies

`instinct check dependencies --input FILE|-` evaluates 1–32 check requests in a directed acyclic dependency graph. It invokes the existing pure kernel; it executes no task, opens no bank, and never turns a predecessor's verdict into an undeclared fact.

Request schema: `instinct.check-dependencies/v1`, with `nodes` and optional current `scope`. Each node contains a unique short ASCII `id`, optional `depends_on` array, and `request` containing `check` plus optional `facts` and `conditions`. Node requests may not override the shared current scope.

All requests are validated before evaluation, including nodes behind a failed prerequisite. Duplicate IDs/dependencies, unknown references and cycles are errors. Definitions' scope restrictions must agree; the aggregate requires their intersection. Missing or mismatched current scope causes all nodes to abstain without evaluating their predicates.

Nodes are evaluated in topological order, with input order breaking ties among ready nodes. A node runs only when every named predecessor passed. A failed or abstaining predecessor causes a dependent node to abstain with `dependency_not_passed`. Independent nodes can still run. Overall verdict is fail if any evaluated node fails, otherwise pass only when every node passes, otherwise abstain. A predecessor PASS is not action authorization.

Results include node IDs, verdicts and reason codes, but not fact values or witnesses. Output reports `authorization: not_evaluated`, `evidence_origin: caller_reported` and `cached: false`. Changed facts are reevaluated on every invocation; no stale receipt or caller-supplied cache is trusted.

Limits: 1 MiB request, 32 nodes, at most 32 distinct dependencies per node, kernel limits per request, and 64 KiB output. At most 32 evaluations each use the kernel's 100,000-step budget. The outer JSON envelope can reach its depth limit before an individual kernel request; this command does not widen the core parser limits.

This increment implements bounded dependency sequencing, not M6's incremental cache. Persistent reuse remains disabled until its dependency identity, invalidation, economic benefit and independent equivalence gates are established. General graph isomorphism, automatic prerequisite inference and action execution are unsupported.
