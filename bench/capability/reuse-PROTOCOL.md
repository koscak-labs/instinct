# Pure-check reuse economics: development protocol

Freeze before running the benchmark. This is a local CPU microbenchmark, not a held-out agent trial or product-cache proposal.

## Question

For repeated identical supplied-fact requests, how much work is spent reparsing/rechecking versus exact-byte lookup and returning the saved result? What happens when every request changes?

## Arms

1. Direct hand-written finite-set subset predicate over already parsed sets. Reports a verdict only, so it is a lower-bound comparator, not equivalent to the full protocol.
2. The shipped strict kernel, including parse, typecheck, evaluation and serialized result construction.
3. A benchmark-only single-entry memo: compare complete input bytes, clone stored serialized output on a hit; on a miss run the same kernel and store input plus result. No hash collision, persistence, filesystem observation, authorization reuse or production integration.

## Cases and controls

Fixed sizes 8, 128 and 2048 set members; 200 calls per arm per sample, 7 samples. First do correctness checks: matching inventory passes, extra item fails, missing completeness abstains, changed scope abstains. Compare exact outputs between full kernel and memo on a mixed stream. Alternate two different valid requests for a 0%-hit workload, and repeat one request for a near-100%-hit workload (first call is charged as a miss). Exact input identity includes definition, scope, facts and conditions. Output cloning and input copying are charged. Claim no live-evidence freshness from byte equality.

Measure medians and ranges of ns/call using Instant, optimized Rust, black_box around inputs/results. Counterbalance kernel/memo order across samples. Report request bytes, output bytes, hit/miss counts and correctness comparisons. Do not select only the fastest sample. Keep construction of fixed fixture strings outside timing for all arms; parsed-set construction is likewise outside the direct lower-bound arm.

## Development correction after first run

The first run used the same set object on both sides of the direct predicate and did not counterbalance the alternating-input arms. Preserve that exploratory result separately. Before the second run, use two independently allocated equal sets and counterbalance both hot and miss-heavy kernel/memo order. Fixture sizes, sample counts, correctness expectations and promotion limits are unchanged. This is a disclosed development correction, not a held-out replication.

## Interpretation

A gain over repeatedly parsing the same request is not a gain over the best direct predicate. Both comparisons must be reported. Miss-heavy regressions and absolute time matter. No production cache is added based on this microbenchmark alone: a measured real caller reuse rate, bounded memory policy, invalidation tests and an end-to-end benefit would still be needed. No million-fold or general learning claim.
